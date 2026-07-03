//! Single-process game server: a WebRTC signaling relay + web-push endpoints + the static host for
//! the Godot web export. Built on axum so one binary replaces nginx + matchbox + the old hand-rolled
//! HTTP loop (see plans/single-process-server.md).
//!
//! Routes:
//!   GET  /rtc        WebSocket relay. Forms parties PER ROOM (wire protocol v2, see below) and
//!                    forwards text frames between party members, unread. The client (gdext shell)
//!                    speaks JSON:
//!                      server -> member : {"kind":"matched","handle":0..k-1,"count":k,"role":..}
//!                      member -> server : {"kind":"offer"|"answer"|"ice",..,"to":<handle>?}
//!                      server -> member : same, with "from":<sender handle> stamped in
//!                      server -> member : {"kind":"bye","handle":<who left>}
//!                    Deliberately dumb about payloads: it never parses the SDP/ICE, only the
//!                    envelope's "to"/"from"/"kind"; gameplay is direct P2P after.
//!   GET  /status     JSON snapshot: build, uptime, waiting/pending counts, every connected client.
//!   GET  /vapid      the browser's applicationServerKey (push), or null when push is off.
//!   POST /subscribe  store a browser PushSubscription for a room.
//!   POST /ev         netcode analytics sink (events.rs); the relay itself also writes into this
//!                    same log (party_pool/party_formed/party_routing_error, see events::emit_relay).
//!   /game/*          static Godot web export (ServeDir), with COOP/COEP + gzip + no-cache headers.
//!
//! Party formation policy, per room (see `formation_decision`):
//!   - room "default" (open matchmaking): pairs instantly at size 2 — exactly the old matchbox
//!     `?next=2` behavior, zero regression for quick match.
//!   - any other room code (invite links): a pool batches joiners. It forms the instant it reaches
//!     `smash_core::MAX_PLAYERS`, or `BATCH_WINDOW_MS` after it first reaches size 2 — whichever is
//!     first — forming with whoever is present (2 or 3). Joiners after formation start a fresh pool
//!     in the same room.
//! Once formed, handles are assigned 0..k-1 by join order; handle 0 is "host" (role kept for 2-player
//! back-compat), the rest "guest". Subsequent mesh routing: a message with "to":<handle> forwards to
//! exactly that member (server stamps "from":<sender>); without "to" in a 2-party room it forwards to
//! the other member (old-client back-compat); without "to" in a >2 party it's dropped and logged as
//! `party_routing_error` (see `route_decision`).

use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, Query, State};
use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;
use serde_json::Value;
use smash_core::MAX_PLAYERS;
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot, Mutex};
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;
use web_push::SubscriptionInfo;

mod config;
mod events;
mod push;
mod turn;
use config::{Config, TurnCfg};
use events::EventLog;
use push::PushState;

/// How long an invite-room pool waits, once it has 2 members, before forming with whoever showed up
/// (2 or 3) if it hasn't already filled to `MAX_PLAYERS`.
const BATCH_WINDOW_MS: u64 = 6000;

const BUILD_HASH: &str = env!("BUILD_HASH");
const BUILD_UNIX: &str = env!("BUILD_UNIX");

/// Lobby holds at most one waiting host PER ROOM, so a named `?room=code` lets two specific players
/// meet instead of pairing with whoever's first. Empty room normalizes to "default".
fn norm_room(r: &str) -> String {
    let r = r.trim();
    if r.is_empty() { "default".into() } else { r.to_string() }
}

/// A pool member waiting for its party to form: the sender that later becomes its mesh-routing
/// target, plus the oneshot the forming code fires once the party is decided.
struct PoolMember {
    id: u64,
    tx: mpsc::UnboundedSender<String>,
    notify: oneshot::Sender<PartyInfo>,
}

/// One room's currently-forming pool. Removed from the lobby the instant it forms (or superseded);
/// a joiner after that starts a fresh pool (new `gen`), per the wire protocol.
struct Pool {
    gen: u64,
    members: Vec<PoolMember>,
    started_two_at: Option<Instant>, // set the moment the pool first reaches size 2
}

/// What a member learns once its party forms: its own handle, the final party size, and the
/// handle-indexed senders for every member (the mesh routing target table).
#[derive(Clone)]
struct PartyInfo {
    handle: usize,
    count: usize,
    senders: Arc<Vec<mpsc::UnboundedSender<String>>>,
}

/// At most one currently-forming pool per room; keyed by (normalized) room code.
type Lobby = Mutex<HashMap<String, Pool>>;

/// Pure formation policy: given the pool's current size, how long (ms) it's been since the pool
/// first reached size 2 (`None` if it hasn't yet), and whether this is the "default" open-matchmaking
/// room, decide whether the pool should form now.
///   - "default": target size is 2 — pairs instantly, exactly today's behavior.
///   - any other room: target size is `MAX_PLAYERS` — forms immediately at cap, or `BATCH_WINDOW_MS`
///     after first reaching size 2, with whoever is present.
fn formation_decision(
    pool_size: usize,
    elapsed_since_two_ms: Option<u64>,
    is_default_room: bool,
) -> Option<FormReason> {
    let target = if is_default_room { 2 } else { MAX_PLAYERS };
    if pool_size >= target {
        return Some(FormReason::Full);
    }
    if pool_size >= 2 {
        if let Some(ms) = elapsed_since_two_ms {
            if ms >= BATCH_WINDOW_MS {
                return Some(FormReason::WindowElapsed);
            }
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormReason {
    Full,          // pool hit its target size for this room kind
    WindowElapsed, // batch window ran out with 2 or 3 present
}

/// Pure routing decision for one outgoing client message: given its optional `"to"` handle, the
/// sender's own handle, and the party size, decide where (if anywhere) the message goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RouteDecision {
    Forward(usize), // target handle; caller stamps "from" and forwards to senders[target]
    Broadcast,      // no "to" in a >2 party: fan out to every OTHER member
    Drop,           // protocol error: caller logs `party_routing_error`
}

fn route_decision(to: Option<usize>, self_handle: usize, count: usize) -> RouteDecision {
    match to {
        Some(target) if target < count => RouteDecision::Forward(target),
        Some(_) => RouteDecision::Drop, // handle out of range
        None if count == 2 => RouteDecision::Forward(1 - self_handle), // old-client back-compat
        // No "to" in a >2 party is the host's broadcast lane (room/resume/tune -- the client
        // deliberately leaves fan-out to the relay; kneeman/mesh.rs `host_broadcast`). Pairwise
        // frames (offer/answer/ice) always carry "to" at k>2, so they never land here.
        None => RouteDecision::Broadcast,
    }
}

/// One connected client, as the status endpoint sees it. `role`/`matched` fill in once paired.
#[derive(Clone)]
struct ClientInfo {
    who: String,    // peer socket address (loopback when behind a proxy)
    name: String,   // from ?name= (the player's localStorage name)
    color: String,  // from ?color= (their localStorage color, e.g. "#aabbcc")
    build: String,  // from ?hash= (their git build hash; compare to build_hash to spot mismatches)
    role: String,   // "" until matched, then "host"/"guest"
    matched: bool,
    since_unix: u64,
}

/// Process-wide server state, shared by every connection task + the status responder.
struct Server {
    started: Instant,
    started_unix: u64,
    next_id: AtomicU64,
    next_pool_gen: AtomicU64, // generation counter so a late batch-window timer can detect its pool was superseded
    clients: Mutex<BTreeMap<u64, ClientInfo>>,
    lobby: Lobby,
    push: PushState,
    events: EventLog,   // netcode event sink (POST /ev -> rotating JSON-lines file)
    server_id: String,  // stamped as `sip` on every event
    turn: Option<TurnCfg>, // Some => GET /turn mints coturn REST creds (see turn.rs)
}

type Shared = Arc<Server>;

/// Query params on the `/rtc` WebSocket URL (percent-decoded by serde_urlencoded). All optional.
#[derive(Deserialize, Default)]
struct Join {
    #[serde(default)]
    name: String,
    #[serde(default)]
    color: String,
    #[serde(default)]
    room: String,
    #[serde(default)]
    hash: String,
}

/// POST /subscribe body: a browser PushSubscription plus the room it wants pings for.
#[derive(Deserialize)]
struct SubscribeReq {
    #[serde(default)]
    room: String,
    subscription: SubscriptionInfo,
}

#[tokio::main]
async fn main() {
    let cfg = Config::from_env();
    let bind = cfg.bind_addr.clone();
    let game_dir = cfg.game_dir.clone();
    let tls = (!cfg.tls_domains.is_empty()).then(|| AcmeOpts {
        domains: cfg.tls_domains.clone(),
        contact: cfg.acme_contact.clone(),
        cache_dir: cfg.acme_cache_dir.clone(),
        production: cfg.acme_production,
    });
    let events = EventLog::spawn(cfg.ev_log_path.clone(), cfg.ev_log_cap_bytes);
    let server_id = cfg.server_id.clone();
    let turn = cfg.turn.clone();
    let server: Shared = Arc::new(Server {
        started: Instant::now(),
        started_unix: now_unix(),
        next_id: AtomicU64::new(1),
        next_pool_gen: AtomicU64::new(1),
        clients: Mutex::new(BTreeMap::new()),
        lobby: Mutex::new(HashMap::new()),
        push: PushState::new(cfg),
        events,
        server_id,
        turn,
    });

    // Static host for the Godot export: serve precompressed `.gz` when present (the 40MB engine wasm
    // is gzipped at export time), and stamp the cross-origin-isolation + revalidation headers that the
    // threaded wasm build needs. This is the nginx `godot.conf` block, in-process.
    let coop = HeaderName::from_static("cross-origin-opener-policy");
    let coep = HeaderName::from_static("cross-origin-embedder-policy");
    let game = ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::overriding(coop, HeaderValue::from_static("same-origin")))
        .layer(SetResponseHeaderLayer::overriding(coep, HeaderValue::from_static("require-corp")))
        .layer(SetResponseHeaderLayer::overriding(header::CACHE_CONTROL, HeaderValue::from_static("no-cache")))
        .service(
            ServeDir::new(&game_dir)
                .precompressed_gzip()
                .append_index_html_on_directories(true),
        );

    let app = Router::new()
        .route("/rtc", get(ws_upgrade))
        .route("/status", get(status))
        .route("/", get(status))
        .route("/vapid", get(vapid))
        .route("/subscribe", post(subscribe))
        .route("/ev", post(events::ev))
        .route("/turn", get(turn::turn))
        .nest_service("/game", game)
        // Browser reads /status etc. cross-origin; keep the old permissive CORS. Also answers the
        // OPTIONS preflight the hand-rolled server used to special-case.
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(server);

    let make = app.into_make_service_with_connect_info::<SocketAddr>();
    match tls {
        // Behind nginx (or local): plain HTTP on BIND_ADDR. The current, default mode.
        None => {
            let listener = TcpListener::bind(&bind).await.expect("bind server port");
            println!("smash server: http://{bind}  (game_dir={game_dir}) — build {BUILD_HASH}");
            axum::serve(listener, make).await.expect("serve");
        }
        // Flip mode: terminate TLS in-process on :443 via ACME, plus an :80 -> :443 redirect.
        Some(opts) => {
            println!("smash server: TLS :443 via ACME {:?} (game_dir={game_dir}) — build {BUILD_HASH}", opts.domains);
            tokio::spawn(redirect_http_to_https());
            serve_tls(make, opts).await;
        }
    }
}

/// ACME/TLS settings, present only when `TLS_DOMAINS` is set.
struct AcmeOpts {
    domains: Vec<String>,
    contact: String,
    cache_dir: String,
    production: bool,
}

/// Serve the app over HTTPS on :443, obtaining + renewing the Let's Encrypt cert in-process
/// (TLS-ALPN-01 on the same port). The `AcmeState` stream must be polled to drive the ACME order,
/// so it's spawned onto its own task; the acceptor shares the resolver it feeds.
async fn serve_tls(make: MakeSvc, opts: AcmeOpts) {
    use futures::StreamExt;
    use rustls_acme::{caches::DirCache, AcmeConfig};

    let mut state = AcmeConfig::new(opts.domains)
        .contact_push(format!("mailto:{}", opts.contact))
        .cache(DirCache::new(opts.cache_dir))
        .directory_lets_encrypt(opts.production)
        .state();
    let acceptor = state.axum_acceptor(state.default_rustls_config());
    tokio::spawn(async move {
        loop {
            match state.next().await {
                Some(Ok(ok)) => println!("acme: {ok:?}"),
                Some(Err(e)) => eprintln!("acme error: {e:?}"),
                None => break,
            }
        }
    });
    axum_server::bind(SocketAddr::from(([0, 0, 0, 0], 443)))
        .acceptor(acceptor)
        .serve(make)
        .await
        .expect("tls serve");
}

/// Minimal :80 listener that 308-redirects every request to its https:// equivalent.
async fn redirect_http_to_https() {
    use axum::extract::Host;
    use axum::http::Uri;
    use axum::response::Redirect;
    let app = Router::<()>::new().fallback(|Host(host): Host, uri: Uri| async move {
        let host = host.split(':').next().unwrap_or(&host).to_string();
        let pq = uri.path_and_query().map(|p| p.as_str()).unwrap_or("/");
        Redirect::permanent(&format!("https://{host}{pq}"))
    });
    if let Ok(l) = TcpListener::bind("0.0.0.0:80").await {
        let _ = axum::serve(l, app).await;
    }
}

/// The concrete make-service type shared by both serve paths (axum + axum-server).
type MakeSvc = axum::extract::connect_info::IntoMakeServiceWithConnectInfo<Router, SocketAddr>;

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// --- WebSocket relay -----------------------------------------------------------------------------

async fn ws_upgrade(
    ws: WebSocketUpgrade,
    State(server): State<Shared>,
    ConnectInfo(who): ConnectInfo<SocketAddr>,
    Query(j): Query<Join>,
) -> Response {
    ws.on_upgrade(move |sock| relay(sock, server, who.to_string(), j))
}

/// Register the client, run the pair-and-forward loop, then always deregister.
async fn relay(mut sock: WebSocket, server: Shared, who: String, j: Join) {
    let room = norm_room(&j.room);
    println!("connect {who} ({}) room '{room}' build '{}'", j.name, j.hash);
    let id = server.next_id.fetch_add(1, Ordering::Relaxed);
    server.clients.lock().await.insert(
        id,
        ClientInfo {
            who,
            name: j.name.clone(),
            color: j.color,
            build: j.hash,
            role: String::new(),
            matched: false,
            since_unix: now_unix(),
        },
    );
    relay_inner(&mut sock, &server, id, &j.name, &room).await;
    server.clients.lock().await.remove(&id);
}

async fn relay_inner(sock: &mut WebSocket, server: &Shared, id: u64, name: &str, room: &str) {
    // Messages destined FOR this peer (written by other party members' relay tasks, or by this
    // task's own routing before the party forms) arrive on this channel.
    let (to_me, mut from_party) = mpsc::unbounded_channel::<String>();

    let PartyInfo { handle, count, senders } = join_party(server, room, id, name, to_me).await;
    let role = if handle == 0 { "host" } else { "guest" }; // handle 0 keeps host duties; kept for 2p back-compat

    // Mark this client matched in the registry now that it has a party + role.
    if let Some(c) = server.clients.lock().await.get_mut(&id) {
        c.role = role.to_string();
        c.matched = true;
    }

    println!("matched {id} as {role} (handle {handle}/{count})");
    let matched = format!(r#"{{"kind":"matched","handle":{handle},"count":{count},"role":"{role}"}}"#);
    if sock.send(Message::Text(matched)).await.is_err() {
        broadcast_bye(&senders, handle);
        return;
    }

    // rxjs: merge( ws$.subscribe(party), party$.subscribe(ws) ) until either side completes.
    loop {
        tokio::select! {
            msg = sock.recv() => match msg {
                Some(Ok(Message::Text(t))) => route_and_forward(server, room, handle, count, &senders, t).await,
                Some(Ok(Message::Close(_))) | None => break,
                Some(Ok(_)) => {}          // ignore binary/ping/pong
                Some(Err(_)) => break,
            },
            out = from_party.recv() => match out {
                Some(t) => { if sock.send(Message::Text(t)).await.is_err() { break; } }
                None => break,
            },
        }
    }

    broadcast_bye(&senders, handle);
    println!("disconnect {id} ({role})");
}

/// Claim membership in this room's current pool (or start a new one), returning once the party
/// forms — inline if this join fills/completes it, or later via the batch-window timer.
async fn join_party(
    server: &Shared,
    room: &str,
    id: u64,
    name: &str,
    tx: mpsc::UnboundedSender<String>,
) -> PartyInfo {
    let (notify, notify_rx) = oneshot::channel();
    let is_default = room == "default";
    let mut form_inline: Option<Pool> = None;

    {
        let mut lobby = server.lobby.lock().await;
        let pool = lobby.entry(room.to_string()).or_insert_with(|| Pool {
            gen: server.next_pool_gen.fetch_add(1, Ordering::Relaxed),
            members: Vec::new(),
            started_two_at: None,
        });
        pool.members.push(PoolMember { id, tx, notify });
        let size = pool.members.len();
        events::emit_relay(server, "party_pool", serde_json::json!({"room": room, "size": size}));

        // Only the pool's first (parked) member pings push subscribers — matches the old "host is
        // waiting" ping exactly for the default room, and extends sensibly to invite pools.
        if size == 1 {
            let who_label = if name.is_empty() { "someone".to_string() } else { name.to_string() };
            server.push.notify(
                room.to_string(),
                "🥊 lobby waiting".to_string(),
                format!("{who_label} is waiting in '{room}' — tap to fight"),
            );
        }

        if size == 2 && pool.started_two_at.is_none() {
            pool.started_two_at = Some(Instant::now());
        }
        let elapsed = pool.started_two_at.map(|t| t.elapsed().as_millis() as u64);
        match formation_decision(size, elapsed, is_default) {
            Some(_reason) => form_inline = lobby.remove(room),
            None if size == 2 => {
                // Arm the batch-window timer for THIS pool generation; a later join that fills the
                // pool to MAX_PLAYERS forms it first and removes it, so the timer no-ops on wake.
                let server = server.clone();
                let room = room.to_string();
                let gen = pool.gen;
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(BATCH_WINDOW_MS)).await;
                    let taken = {
                        let mut lobby = server.lobby.lock().await;
                        match lobby.get(&room) {
                            Some(p) if p.gen == gen => lobby.remove(&room),
                            _ => None, // already formed (raced by a filling join) or superseded
                        }
                    };
                    if let Some(p) = taken {
                        form_party(&server, &room, p).await;
                    }
                });
            }
            None => {}
        }
    }

    if let Some(p) = form_inline {
        form_party(server, room, p).await;
    }

    notify_rx.await.expect("party formation always completes")
}

/// Assign handles by join order, build the routing table, log `party_formed`, and hand each member
/// its `PartyInfo`. Each member's own task sends the wire "matched" message on its own socket.
async fn form_party(server: &Shared, room: &str, pool: Pool) {
    let count = pool.members.len();
    let senders: Arc<Vec<_>> = Arc::new(pool.members.iter().map(|m| m.tx.clone()).collect());
    let ms = pool.started_two_at.map(|t| t.elapsed().as_millis() as u64).unwrap_or(0);
    let ids: Vec<u64> = pool.members.iter().map(|m| m.id).collect();
    let by_handle = assign_handles(&ids); // (handle, id) pairs, handle order == join order
    let handles: Vec<u64> = by_handle.iter().map(|(_, id)| *id).collect();
    events::emit_relay(
        server,
        "party_formed",
        serde_json::json!({"room": room, "size": count, "handles": handles, "ms": ms}),
    );
    for (handle, member) in pool.members.into_iter().enumerate() {
        let _ = member.notify.send(PartyInfo { handle, count, senders: senders.clone() });
    }
}

/// Pure: assign handles 0..k-1 to members by join order (the order they appear in `ids`).
fn assign_handles(ids: &[u64]) -> Vec<(usize, u64)> {
    ids.iter().copied().enumerate().collect()
}

/// Parse an outgoing client message for a `"to"` handle, apply the pure routing decision, stamp
/// `"from"` on a forward, and either send it on or log a `party_routing_error`.
async fn route_and_forward(
    server: &Shared,
    room: &str,
    handle: usize,
    count: usize,
    senders: &[mpsc::UnboundedSender<String>],
    text: String,
) {
    let mut val: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return, // not JSON; nothing sane to route (the client never sends this)
    };
    let to = val.get("to").and_then(Value::as_u64).map(|v| v as usize);
    match route_decision(to, handle, count) {
        RouteDecision::Forward(target) => {
            if let Value::Object(map) = &mut val {
                map.insert("from".into(), Value::from(handle));
            }
            if let Some(tx) = senders.get(target) {
                let _ = tx.send(val.to_string());
            }
        }
        RouteDecision::Broadcast => {
            if let Value::Object(map) = &mut val {
                map.insert("from".into(), Value::from(handle));
            }
            let text = val.to_string();
            for (i, tx) in senders.iter().enumerate() {
                if i != handle {
                    let _ = tx.send(text.clone());
                }
            }
        }
        RouteDecision::Drop => {
            events::emit_relay(
                server,
                "party_routing_error",
                serde_json::json!({"room": room, "from": handle, "count": count, "to": to}),
            );
        }
    }
}

/// Tell every OTHER party member that `handle` left.
fn broadcast_bye(senders: &[mpsc::UnboundedSender<String>], handle: usize) {
    for (i, tx) in senders.iter().enumerate() {
        if i != handle {
            let _ = tx.send(format!(r#"{{"kind":"bye","handle":{handle}}}"#));
        }
    }
}

// --- HTTP handlers -------------------------------------------------------------------------------

/// JSON status snapshot for the observability page.
async fn status(State(server): State<Shared>) -> Response {
    let clients = server.clients.lock().await;
    let pending = !server.lobby.lock().await.is_empty();
    let waiting = clients.values().filter(|c| !c.matched).count();
    let mut rows = String::new();
    for (i, c) in clients.values().enumerate() {
        if i > 0 {
            rows.push(',');
        }
        rows.push_str(&format!(
            r#"{{"who":{},"name":{},"color":{},"build":{},"role":{},"matched":{},"since":{}}}"#,
            json_str(&c.who),
            json_str(&c.name),
            json_str(&c.color),
            json_str(&c.build),
            json_str(&c.role),
            c.matched,
            c.since_unix,
        ));
    }
    let body = format!(
        r#"{{"build_hash":"{}","build_unix":{},"started_unix":{},"uptime_secs":{},"now_unix":{},"connected":{},"waiting":{},"pending_handshake":{},"clients":[{}]}}"#,
        BUILD_HASH,
        BUILD_UNIX,
        server.started_unix,
        server.started.elapsed().as_secs(),
        now_unix(),
        clients.len(),
        waiting,
        pending,
        rows,
    );
    drop(clients);
    ([(header::CONTENT_TYPE, "application/json")], body).into_response()
}

/// GET /vapid -> the client's applicationServerKey (base64url), or null when push is off.
async fn vapid(State(server): State<Shared>) -> Response {
    let body = match server.push.public_key() {
        Some(key) => format!(r#"{{"publicKey":"{key}"}}"#),
        None => r#"{"publicKey":null}"#.to_string(),
    };
    ([(header::CONTENT_TYPE, "application/json")], body).into_response()
}

/// POST /subscribe -> store a browser PushSubscription for a room. Body: {room, subscription}.
async fn subscribe(State(server): State<Shared>, body: Bytes) -> Response {
    match serde_json::from_slice::<SubscribeReq>(&body) {
        Ok(req) => {
            let room = norm_room(&req.room);
            server.push.subscribe(room.clone(), req.subscription).await;
            println!("[push] subscribed a device to room '{room}'");
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, format!("bad json: {e}")).into_response(),
    }
}

/// Minimal JSON string escaping for the few fields we echo (name/color/addr).
fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' | '\r' | '\t' => {}
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- formation policy: pure fn of (pool_size, elapsed_ms, is_default_room) --------------------

    #[test]
    fn default_room_pairs_instantly_at_two_no_window() {
        assert_eq!(formation_decision(1, None, true), None);
        assert_eq!(formation_decision(2, None, true), Some(FormReason::Full));
        // Even with zero elapsed time (no batch window for the default room).
        assert_eq!(formation_decision(2, Some(0), true), Some(FormReason::Full));
    }

    #[test]
    fn invite_room_waits_below_two() {
        assert_eq!(formation_decision(0, None, false), None);
        assert_eq!(formation_decision(1, None, false), None);
    }

    #[test]
    fn invite_room_forms_immediately_at_max_players_even_before_window() {
        assert_eq!(formation_decision(MAX_PLAYERS, Some(0), false), Some(FormReason::Full));
        assert_eq!(formation_decision(MAX_PLAYERS, None, false), Some(FormReason::Full));
    }

    #[test]
    fn invite_room_waits_out_the_batch_window_below_cap() {
        // Below MAX_PLAYERS, sitting at 2 or 3: no decision until the window elapses.
        assert_eq!(formation_decision(2, Some(0), false), None);
        assert_eq!(formation_decision(2, Some(BATCH_WINDOW_MS - 1), false), None);
        assert_eq!(formation_decision(3, Some(BATCH_WINDOW_MS - 1), false), None);
        // At/after the window: forms with whoever is present (2 or 3).
        assert_eq!(formation_decision(2, Some(BATCH_WINDOW_MS), false), Some(FormReason::WindowElapsed));
        assert_eq!(formation_decision(3, Some(BATCH_WINDOW_MS), false), Some(FormReason::WindowElapsed));
        assert_eq!(formation_decision(3, Some(BATCH_WINDOW_MS + 500), false), Some(FormReason::WindowElapsed));
    }

    // --- handle assignment: 0..k-1 by join order ----------------------------------------------------

    #[test]
    fn handles_assigned_by_join_order() {
        let ids = [10u64, 20, 30];
        assert_eq!(assign_handles(&ids), vec![(0, 10), (1, 20), (2, 30)]);
    }

    #[test]
    fn handles_assigned_for_two_player_party() {
        let ids = [7u64, 8];
        assert_eq!(assign_handles(&ids), vec![(0, 7), (1, 8)]);
    }

    // --- to/from routing decision ------------------------------------------------------------------

    #[test]
    fn routes_explicit_to_regardless_of_party_size() {
        assert_eq!(route_decision(Some(2), 0, 4), RouteDecision::Forward(2));
        assert_eq!(route_decision(Some(0), 3, 4), RouteDecision::Forward(0));
        assert_eq!(route_decision(Some(1), 0, 2), RouteDecision::Forward(1));
    }

    #[test]
    fn drops_to_handle_out_of_range() {
        assert_eq!(route_decision(Some(4), 0, 4), RouteDecision::Drop);
        assert_eq!(route_decision(Some(99), 1, 2), RouteDecision::Drop);
    }

    #[test]
    fn missing_to_falls_back_to_other_member_in_two_party_room() {
        // Old-client back-compat: no "to" in a 2-party room forwards to the other member.
        assert_eq!(route_decision(None, 0, 2), RouteDecision::Forward(1));
        assert_eq!(route_decision(None, 1, 2), RouteDecision::Forward(0));
    }

    #[test]
    fn missing_to_broadcasts_in_larger_party() {
        // The host's room/resume/tune frames carry no "to" (kneeman/mesh.rs host_broadcast) --
        // the relay owns fan-out. Dropping these deadlocked 4P formation: guests never got the
        // host's Tune, so begin_mesh_session's got_tune gate held every page at "matched" forever
        // (caught by e2e/tests/party.spec.ts on its first run).
        assert_eq!(route_decision(None, 0, 3), RouteDecision::Broadcast);
        assert_eq!(route_decision(None, 2, 4), RouteDecision::Broadcast);
    }
}
