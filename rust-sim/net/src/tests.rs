// Split out of net/src/lib.rs; white-box (super::*) unit tests for encode/checksum/session.

use super::*;
use crate::replay::{replay, InputLog};

/// Deterministic pseudo-random input stream so the sim visits many states (move, jump, dash,
/// shield, attack, dodge) under rollback. Same seed -> same stream on both "peers".
fn gen_input(seed: &mut u64) -> NetInput {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let r = (*seed >> 33) as u32;
    NetInput {
        buttons: Buttons::from_bits_truncate((r & 0x7ff) as u16), // 11 button bits now
        stick_x: ((r >> 10) & 0xff) as i8,
        stick_y: ((r >> 18) & 0xff) as i8,
        c_x: ((r >> 14) & 0xff) as i8,
        c_y: ((r >> 22) & 0xff) as i8,
    }
}

/// Input-vector sizing: `Game::handle`'s `AdvanceFrame` folds `inputs.len()` (== ggrs's
/// `num_players`) straight through `Smash::advance` unchanged. Pin that it works for k=4 fighters
/// (the `smash_core::MAX_PLAYERS` cap), not just the historical 2p pair.
#[test]
fn advance_accepts_n_player_input_vector() {
    let state = SimState::spawn_n(4);
    assert_eq!(state.active, 4);
    let inputs = vec![NetInput::default(); 4];
    let next = Smash::advance(&state, &inputs, &Tune::default());
    assert_eq!(next.tick, state.tick + 1);
    assert_eq!(next.active, 4);
}

/// Same determinism gate as the 2p SyncTest below, but at the platform-fighter cap (k=4): proves
/// the rollback plumbing (`synctest_session_n`, `Game`, ggrs's own session) generalizes past the
/// historical pair, not just `smash_core::step` in isolation.
#[test]
fn synctest_runs_deterministic_for_4_players() {
    let mut sess = synctest_session_n(4, 2);
    let mut game = Game::from_state(SimState::spawn_n(4), Tune::default());
    let mut seeds = [
        0x1234_5678u64,
        0x9abc_def0u64,
        0x1111_2222u64,
        0x3333_4444u64,
    ];
    for frame in 0..300 {
        for (h, seed) in seeds.iter_mut().enumerate() {
            sess.add_local_input(h, gen_input(seed))
                .expect("local input");
        }
        let requests = sess
            .advance_frame()
            .unwrap_or_else(|e| panic!("desync at frame {frame}: {e:?}"));
        game.handle(requests);
    }
}

#[test]
fn synctest_runs_deterministic() {
    let mut sess = synctest_session(2);
    let mut game = Game::new(Tune::default());
    let mut s0 = 0x1234_5678u64;
    let mut s1 = 0x9abc_def0u64;

    // 1200 frames = 20s. Any non-determinism in step() trips MismatchedChecksum.
    for frame in 0..1200 {
        sess.add_local_input(0, gen_input(&mut s0))
            .expect("p0 input");
        sess.add_local_input(1, gen_input(&mut s1))
            .expect("p1 input");
        let requests = sess
            .advance_frame()
            .unwrap_or_else(|e| panic!("desync at frame {frame}: {e:?}"));
        game.handle(requests);
    }
}

/// Build a deterministic two-player input log (the "captured session" fixture).
fn fixture_log(frames: usize) -> InputLog {
    let mut log = InputLog::default();
    let mut s0 = 0xfeed_face_u64;
    let mut s1 = 0x0bad_c0de_u64;
    for _ in 0..frames {
        log.push(gen_input(&mut s0), gen_input(&mut s1));
    }
    log
}

#[test]
fn replay_is_deterministic_across_runs() {
    let t = Tune::default();
    let log = fixture_log(900);
    let a = replay(&log, &t);
    let b = replay(&log, &t);
    assert_eq!(
        a, b,
        "same log + tune must replay to the same checksum stream"
    );
    assert_eq!(a.len(), 900);
}

#[test]
fn fixture_survives_serialize_roundtrip_and_replays_identically() {
    let t = Tune::default();
    let log = fixture_log(600);
    // serialize the captured log to bytes and reload it (a fixture file would do the same).
    let bytes = log.to_bytes();
    let reloaded = InputLog::from_bytes(&bytes).expect("reload captured log");
    assert!(reloaded == log, "log survives a bincode round-trip"); // InputLog has no Debug
    assert_eq!(
        replay(&log, &t),
        replay(&reloaded, &t),
        "the reloaded fixture replays to the identical state stream",
    );
}

#[test]
fn pure_replay_matches_the_ggrs_handler() {
    // The rollback handler (Game::handle) and a straight pure replay must agree frame-for-frame,
    // so the SyncTest path and offline play can never diverge.
    let t = Tune::default();
    let log = fixture_log(500);
    let pure = replay(&log, &t);

    let mut sess = synctest_session(2);
    let mut game = Game::new(t);
    let mut handler = Vec::with_capacity(log.frames.len());
    for (frame, &(p0, p1)) in log.frames.iter().enumerate() {
        sess.add_local_input(0, p0).expect("p0 input");
        sess.add_local_input(1, p1).expect("p1 input");
        let requests = sess
            .advance_frame()
            .unwrap_or_else(|e| panic!("desync at frame {frame}: {e:?}"));
        game.handle(requests);
        handler.push(checksum(&game.state));
    }
    assert_eq!(
        pure, handler,
        "pure replay and the ggrs handler must produce identical states"
    );
}

#[test]
fn encode_decode_roundtrip() {
    let i = InputFrame {
        dir: 1.0,
        aim_y: -1.0,
        cx: -1.0,
        cy: 0.5,
        jump: true,
        jump_held: true,
        shorthop: false,
        shield_held: true,
        shield_pressed: false,
        down: true,
        down_pressed: false,
        attack: true,
        attack_held: true,
        grab: true,
        special: true,
    };
    let d = decode(encode(&i));
    assert_eq!(d.jump, i.jump);
    assert_eq!(d.attack, i.attack);
    assert_eq!(d.grab, i.grab);
    assert_eq!(d.special, i.special);
    assert_eq!(d.shield_held, i.shield_held);
    assert_eq!(d.down, i.down);
    assert!((d.dir - 1.0).abs() < 0.02);
    assert!((d.aim_y + 1.0).abs() < 0.02);
    assert!((d.cx + 1.0).abs() < 0.02);
    assert!((d.cy - 0.5).abs() < 0.02);
}

/// The reconnect resume ships a `SimState` snapshot as bincode; a mid-match state must survive
/// the round-trip byte-for-byte, or the two rebuilt sessions start from different states.
#[test]
fn simstate_bincode_roundtrip_resumes_identically() {
    // Run a stepped, non-spawn state so fighters, items, tick and rng are all populated.
    let t = Tune::default();
    let log = fixture_log(300);
    let mut s = SimState::spawn();
    for &(p0, p1) in &log.frames {
        s = step(&s, &[&decode(p0), &decode(p1)], &t);
    }
    let bytes = bincode::serialize(&s).expect("serialize SimState");
    let back: SimState = bincode::deserialize(&bytes).expect("deserialize SimState");
    assert!(s == back, "snapshot must round-trip exactly"); // SimState has no Debug
    assert_eq!(
        checksum(&s),
        checksum(&back),
        "checksum must match after resume decode"
    );
}

/// Wire-size report for the MAX_ITEMS 20 -> 128 cap raise. `Item` has no `Vec`/`String` fields, so
/// bincode's fixint encoding gives it a fixed per-instance byte cost regardless of contents -- the
/// "before" figure below is exact arithmetic (current size minus the added slots' cost), not a
/// revert-and-remeasure. Run `cargo test -p smash_net item_cap_raise_size_report -- --nocapture` to
/// see the printed numbers; the `assert_eq!` just pins that arithmetic so a future `Item` field can't
/// silently drift this report out of sync with the real encoding.
///
/// Current reading (2026-07-04, after `Item.hp: f32` for item-strikeable): 52 B/item (was 48 -- the
/// appended 4-byte `hp`), so 9810 B (MAX_ITEMS=20) -> 15426 B (MAX_ITEMS=128), = 52 x 108 = +5616 B.
#[test]
fn item_cap_raise_size_report() {
    use smash_core::{state_size_bytes, Item, MAX_ITEMS};

    let after = state_size_bytes(&SimState::spawn());
    let per_item = bincode::serialized_size(&Item::EMPTY).expect("Item always encodes");
    let added_slots = MAX_ITEMS as u64 - 20; // the pre-raise cap
    let before = after - per_item * added_slots;
    println!(
        "SimState bincode size: {before} B (MAX_ITEMS=20) -> {after} B (MAX_ITEMS={MAX_ITEMS}); \
         {per_item} B/item x {added_slots} more items = +{} B",
        per_item * added_slots
    );
    assert_eq!(after, before + per_item * added_slots);
}
