import { defineConfig, devices } from "@playwright/test";

// The server (signaling binary serving /game static + /rtc ws on one origin, see
// scripts/start-server.sh and justfile's `e2e` recipe) is started OUTSIDE Playwright, not via
// `webServer:` here, so `just e2e` can trap/kill it around the whole run (including a failed
// `npm install`), and so this same config also works when pointed at a docker-composed server
// (e2e/server/compose.yaml, CI-only) by just changing SMASH_E2E_BASE_URL.
export default defineConfig({
  testDir: "./tests",
  timeout: 60_000,
  expect: { timeout: 10_000 },
  fullyParallel: false,
  // ONE worker: every page joins the relay's single 'default' room, so two tests running at once
  // cross-match each other's pages (fullyParallel:false alone only serializes within a file).
  workers: 1,
  forbidOnly: !!process.env.CI,
  retries: 0,
  reporter: [["list"]],
  use: {
    baseURL: process.env.SMASH_E2E_BASE_URL ?? "http://127.0.0.1:8787",
    trace: "retain-on-failure",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
});
