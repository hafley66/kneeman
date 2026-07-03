import { test } from "@playwright/test";
import { AUTOFIND_PARAM, GAME_PATH } from "./constants";
import { waitForMatchStart } from "./helpers";

// Two independent browser CONTEXTS (not two pages in one context: separate storage/identity so the
// relay sees two distinct players), both dial the same origin's /game/?autofind=1. `autofind=1` is
// the test-only boot param (plans/e2e-playwright.md) that skips the canvas-drawn status-chip click
// and calls find_match() directly. Success is BOTH pages logging "rollback running" to console,
// which today (this repo, before the shell lands ?autofind + the __smash hook) means this test is
// expected to time out at find-match — see the recon note in plans/e2e-playwright.md and this
// agent's own report for how far the loop got without that hook.
test("two browser contexts both reach rollback running", async ({ browser }) => {
  const ctxA = await browser.newContext();
  const ctxB = await browser.newContext();
  try {
    const pageA = await ctxA.newPage();
    const pageB = await ctxB.newPage();

    // Attach the console listeners before navigating so no "rollback running" line is missed.
    const readyA = waitForMatchStart(pageA);
    const readyB = waitForMatchStart(pageB);

    const url = `${GAME_PATH}?${AUTOFIND_PARAM}=1`;
    await Promise.all([pageA.goto(url), pageB.goto(url)]);

    await Promise.all([readyA, readyB]);
  } finally {
    await ctxA.close();
    await ctxB.close();
  }
});
