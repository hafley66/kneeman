import { expect, test } from "@playwright/test";
import { AUTOFIND_PARAM, GAME_PATH, SCRIPT_PARAM } from "./constants";
import { newestCommonTick, readChecksumMap, waitForMatchStart, waitForTick } from "./helpers";

// The desync canary SyncTest (native-only) cannot provide: both pages get the SAME base64
// script, connect to each other over the real relay + WebRTC, and must report identical
// SimState checksums at the same net-session tick. `__smash.at` only records during phase
// "running" (shell/src/webtest.rs), so every compared tick is a live rollback-session state.
test("scripted ?script= replay produces identical checksums on both peers", async ({ browser }) => {
  const TICK_TARGET = 120;
  // Shell contract (shell/src/webtest.rs): {start_tick, duration_ticks, frame}; `frame` fields
  // match InputFrame by name, omitted fields stay neutral. A 10-tick rightward dash impulse.
  const script = [{ start_tick: 30, duration_ticks: 10, frame: { dir: 1.0 } }];
  const encoded = Buffer.from(JSON.stringify(script)).toString("base64");

  const ctxA = await browser.newContext();
  const ctxB = await browser.newContext();
  try {
    const pageA = await ctxA.newPage();
    const pageB = await ctxB.newPage();

    // autofind too: without a live rollback session, two offline pages replaying the same script
    // agree trivially and prove nothing about the wire. Listeners attach BEFORE goto.
    const readyA = waitForMatchStart(pageA);
    const readyB = waitForMatchStart(pageB);
    const url = `${GAME_PATH}?${AUTOFIND_PARAM}=1&${SCRIPT_PARAM}=${encodeURIComponent(encoded)}`;
    await Promise.all([pageA.goto(url), pageB.goto(url)]);

    // Match first: ticks (and the recorded map) only count once the rollback session is live.
    await Promise.all([readyA, readyB]);

    // Overshoot the target so both pages have recorded ticks past it (and any impulse-edge
    // rollback corrections have settled), then compare at the newest tick BOTH pages recorded:
    // an exact tick can be skipped on one page (rollback catch-up steps several sim ticks in one
    // physics frame), so intersecting the two maps is the reliable form.
    await Promise.all([waitForTick(pageA, TICK_TARGET + 30), waitForTick(pageB, TICK_TARGET + 30)]);

    const [mapA, mapB] = await Promise.all([readChecksumMap(pageA), readChecksumMap(pageB)]);
    const tick = newestCommonTick(mapA, mapB, TICK_TARGET);
    expect(tick).not.toBeNull(); // no overlap = hook absent or windows disjoint; both are failures
    expect(mapA[tick!]).toBe(mapB[tick!]);
  } finally {
    await ctxA.close();
    await ctxB.close();
  }
});
