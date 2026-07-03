import { expect, test } from "@playwright/test";
import { GAME_PATH, JOIN_PARAM, MAX_PLAYERS, SCRIPT_PARAM } from "./constants";
import { newestCommonTickAll, readChecksumMap, waitForMatchStart, waitForTick } from "./helpers";

// 4-player party formation + the k-way desync canary. All MAX_PLAYERS contexts join ONE private
// room via ?join= (the invite-link path, not the "default" quick-match pool), the relay forms the
// party the moment the pool hits the cap (formation_decision's Full arm -- no 6s window wait),
// the client mesh opens a channel per pair, and every page must reach "rollback running" AND
// report byte-identical SimState checksums at a common net-session tick.
//
// One test, not two: forming a 4-way mesh is the expensive part (6 pairwise WebRTC connections);
// the parity read afterwards is nearly free, and a parity failure with all pages running is
// exactly the diagnostic split we want visible in one trace.
test("a full party forms over one invite room and stays in sync", async ({ browser }) => {
  // Mesh formation waits on 6 pairwise ICE exchanges (vs quick-match's 1); scale the budget.
  test.setTimeout(120_000);
  const TICK_TARGET = 120;
  // Same scripted impulse on every page: each handle scripts only its OWN device, so all four
  // fighters dash right in lockstep -- inputs differ per slot on the wire, states must not.
  const script = [{ start_tick: 30, duration_ticks: 10, frame: { dir: 1.0 } }];
  const encoded = Buffer.from(JSON.stringify(script)).toString("base64");
  // Unique per run: a stale pool member from a crashed earlier run must not join this party.
  const room = `e2e-party-${Date.now().toString(36)}`;

  const contexts = await Promise.all(
    Array.from({ length: MAX_PLAYERS }, () => browser.newContext()),
  );
  try {
    const pages = await Promise.all(contexts.map((c) => c.newPage()));
    // Listeners BEFORE goto (console messages are not replayed), then land everyone in the room.
    const ready = pages.map((p) => waitForMatchStart(p, 90_000));
    const url =
      `${GAME_PATH}?${JOIN_PARAM}=${room}&${SCRIPT_PARAM}=${encodeURIComponent(encoded)}`;
    await Promise.all(pages.map((p) => p.goto(url)));

    // Party formed + every pair's channel open + ggrs running, on every page.
    await Promise.all(ready);

    // Drive past the impulse and its rollback-correction wake, then compare at the newest tick
    // recorded by ALL pages (individual ticks can be skipped per page during catch-up).
    await Promise.all(pages.map((p) => waitForTick(p, TICK_TARGET + 30)));
    const maps = await Promise.all(pages.map((p) => readChecksumMap(p)));
    const tick = newestCommonTickAll(maps, TICK_TARGET);
    expect(tick).not.toBeNull();
    for (const map of maps.slice(1)) {
      expect(map[tick!]).toBe(maps[0][tick!]);
    }
  } finally {
    await Promise.all(contexts.map((c) => c.close()));
  }
});
