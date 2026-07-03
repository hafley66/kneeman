#!/usr/bin/env bash
# Starts the smash-signaling binary as the single local-dev E2E origin: it serves the Godot web
# export (build/web/, GAME_DIR) at /game/ AND terminates the /rtc websocket, same process, same
# origin (signaling/src/main.rs nests both routes on one Router; see the static-serving answer in
# this task's report). One origin is mandatory: the shell derives its ws:// / wss:// dial URL from
# location.origin (rust-sim/shell/src/rtc.rs), so a split static-server + relay setup would 404 the
# ws upgrade cross-origin.
#
# Usage: start-server.sh <repo-root> <port> <pidfile> <ev-log-path>
# Backgrounds the binary, writes its pid to <pidfile>, and blocks until GET /status answers (or
# ~10s elapses, whichever first) so the caller never races a not-yet-listening port.
set -euo pipefail

ROOT="${1:?repo root required}"
PORT="${2:?port required}"
PIDFILE="${3:?pidfile path required}"
EVLOG="${4:?ev log path required}"

BIN="$ROOT/signaling/target/release/smash-signaling"
GAME_DIR="$ROOT/build/web"

if [ ! -x "$BIN" ]; then
  echo "e2e: missing $BIN -- build it first (the justfile's e2e recipe does this for you)" >&2
  exit 1
fi
if [ ! -d "$GAME_DIR" ]; then
  echo "e2e: missing $GAME_DIR -- run 'just godot-wasm' (then 'just godot-export') first" >&2
  exit 1
fi

mkdir -p "$(dirname "$EVLOG")"

BIND_ADDR="127.0.0.1:$PORT" \
GAME_DIR="$GAME_DIR" \
EV_LOG_PATH="$EVLOG" \
SERVER_ID="e2e-local" \
  "$BIN" &
echo $! > "$PIDFILE"

for _ in $(seq 1 50); do
  if curl -sf "http://127.0.0.1:$PORT/status" >/dev/null 2>&1; then
    exit 0
  fi
  sleep 0.2
done

echo "e2e: server did not answer GET /status on :$PORT within 10s" >&2
exit 1
