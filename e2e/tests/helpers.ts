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

/** Reads the whole `window.__smash.at` map: tick -> 64-char blake3 hex of the bincode SimState AT
 * that tick (rolling ~600-tick window). Peers are only comparable at the SAME tick (`tick` is
 * serialized inside SimState), and an exact tick can be MISSING on a page: the hook publishes once
 * per physics frame, and rollback catch-up can advance several sim ticks in one frame, skipping
 * numbers. Callers intersect two maps and compare at a common tick instead of assuming one. */
export function readChecksumMap(page: Page): Promise<Record<string, string>> {
  return page.evaluate(
    (key) => (window as unknown as Record<string, { at?: Record<string, string> }>)[key]?.at ?? {},
    SMASH_GLOBAL,
  );
}

/** Newest tick at or above `minTick` recorded by BOTH maps, or null when the windows never
 * overlap (which itself is a failure: both pages were driven past minTick before reading). */
export function newestCommonTick(
  a: Record<string, string>,
  b: Record<string, string>,
  minTick: number,
): number | null {
  const common = Object.keys(a)
    .map(Number)
    .filter((t) => t >= minTick && b[t] !== undefined);
  return common.length ? Math.max(...common) : null;
}

/** k-way `newestCommonTick`: newest tick >= minTick present in EVERY map (party parity). */
export function newestCommonTickAll(maps: Record<string, string>[], minTick: number): number | null {
  if (maps.length === 0) return null;
  const common = Object.keys(maps[0])
    .map(Number)
    .filter((t) => t >= minTick && maps.every((m) => m[t] !== undefined));
  return common.length ? Math.max(...common) : null;
}
