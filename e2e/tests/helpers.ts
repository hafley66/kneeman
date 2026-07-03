import type { Page } from "@playwright/test";
import { MATCH_START_LOG, SMASH_GLOBAL } from "./constants";

/**
 * Resolve the first time `page` logs a console message containing `text`. Attach this BEFORE
 * navigating: console messages emitted before the listener is registered are not replayed.
 */
export function waitForConsoleText(page: Page, text: string, timeoutMs: number): Promise<void> {
  return new Promise((resolve, reject) => {
    const onMsg = (msg: { text(): string }) => {
      if (msg.text().includes(text)) {
        cleanup();
        resolve();
      }
    };
    const timer = setTimeout(() => {
      cleanup();
      reject(new Error(`timed out after ${timeoutMs}ms waiting for console text ${JSON.stringify(text)}`));
    }, timeoutMs);
    function cleanup() {
      clearTimeout(timer);
      page.off("console", onMsg);
    }
    page.on("console", onMsg);
  });
}

/** Waits for the "rollback running" line: the one console signal a match has started, per
 * plans/e2e-playwright.md's "Match-started assertion" section. Generous default timeout: two
 * real browsers finding each other over the relay + trading ICE is not instant. */
export function waitForMatchStart(page: Page, timeoutMs = 45_000): Promise<void> {
  return waitForConsoleText(page, MATCH_START_LOG, timeoutMs);
}

/** Waits for `window.__smash.tick >= n` (the scripted-input / checksum-parity contract). */
export function waitForTick(page: Page, n: number, timeoutMs = 60_000): Promise<void> {
  return page.waitForFunction(
    ({ key, n }) => {
      const s = (window as unknown as Record<string, { tick?: number }>)[key];
      return !!s && typeof s.tick === "number" && s.tick >= n;
    },
    { key: SMASH_GLOBAL, n },
    { timeout: timeoutMs },
  ) as unknown as Promise<void>;
}

/** Reads `window.__smash.checksum` (64-char blake3 hex of the bincode SimState) off a loaded
 * page, or null when the hook is absent -- callers must assert non-null BEFORE comparing, so two
 * hook-less pages can never "agree". */
export function readChecksum(page: Page): Promise<string | null> {
  return page.evaluate(
    (key) => (window as unknown as Record<string, { checksum?: string }>)[key]?.checksum ?? null,
    SMASH_GLOBAL,
  );
}
