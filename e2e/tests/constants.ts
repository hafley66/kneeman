// Contract shared with the shell (rust-sim/shell), documented in plans/e2e-playwright.md. The
// shell's test hooks are being implemented concurrently: if the param names drift, this is the
// ONE file to edit; every spec imports from here instead of hardcoding strings.
//
//   ?autofind=1        boot param: shell calls find_match() itself instead of waiting for a click.
//   ?script=<b64 json> boot param: base64 JSON array of {start_tick, duration_ticks, frame}
//                      fed to a ScriptedDevice instead of live input. `frame` is an InputFrame
//                      by field name; omitted fields stay neutral (see shell/src/webtest.rs).
//   window.__smash     test-only global: { tick: number, checksum: string (64-char blake3 hex
//                      of bincode(SimState)), phase: string }, refreshed once per physics tick.
//   "rollback running" console line the shell logs once ggrs's Phase::Running begins.

export const AUTOFIND_PARAM = "autofind";
export const SCRIPT_PARAM = "script";
export const SMASH_GLOBAL = "__smash";
export const MATCH_START_LOG = "rollback running";

// The signaling binary nests the static export at /game (signaling/src/main.rs), same origin as
// /rtc: that is the whole point of the one-process topology (see plans/e2e-playwright.md, "Does
// axum's /game route serve static adequately").
export const GAME_PATH = "/game/";
