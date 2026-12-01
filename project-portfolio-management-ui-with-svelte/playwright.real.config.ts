import { defineConfig, devices } from "@playwright/test";

// RE-26: the browser against the real service. No stubs and no web server of its own: CI's `ui-real` job starts
// the compose `demo` stack (the service with login on, a migrated Postgres 18, the UI) and this config only points
// a browser at it. Run: PPM_REAL_URL=http://localhost:3000 pnpm exec playwright test -c playwright.real.config.ts
export default defineConfig({
  testDir: "tests/real",
  timeout: 60_000,
  retries: 0,
  workers: 1,
  use: {
    baseURL: process.env.PPM_REAL_URL ?? "http://localhost:3000",
    trace: "retain-on-failure",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
});
