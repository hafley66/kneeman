import { expect, test } from "@playwright/test";
import { AUTOFIND_PARAM, GAME_PATH, SCRIPT_PARAM } from "./constants";
import { readChecksum, waitForTick } from "./helpers";

// Skipped until the shell's `?script=` boot param + `window.__smash` hook ship (see
// plans/e2e-playwright.md, "Scripted inputs in tick-space"). Written against the documented
// contract now so un-skipping is a one-line change once the hook lands, not a rewrite.
//
// Script shape: a list of (start_tick, duration_ticks, InputFrame). Both pages get the SAME
// base64-encoded script, so once both have executed it they must have identical checksums at
// the same tick if (and only if) the sim is deterministic across the wire, i.e. this IS the
// desync canary SyncTest (native-only) cannot provide.
test.skip("scripted ?script= replay produces identical checksums on both peers", async ({ browser }) => {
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
    // agree trivially and prove nothing about the wire.
    const url = `${GAME_PATH}?${AUTOFIND_PARAM}=1&${SCRIPT_PARAM}=${encodeURIComponent(encoded)}`;
    await Promise.all([pageA.goto(url), pageB.goto(url)]);

    await Promise.all([waitForTick(pageA, TICK_TARGET), waitForTick(pageB, TICK_TARGET)]);

    const [checksumA, checksumB] = await Promise.all([readChecksum(pageA), readChecksum(pageB)]);
    expect(checksumA).not.toBeNull(); // null = hook absent; two nulls must not "agree"
    expect(checksumB).not.toBeNull();
    expect(checksumA).toBe(checksumB);
  } finally {
    await ctxA.close();
    await ctxB.close();
  }
});
