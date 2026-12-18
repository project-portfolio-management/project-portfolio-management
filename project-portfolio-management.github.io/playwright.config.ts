import { defineConfig, devices } from "@playwright/test";

// The built site, served by `vite preview` (the prerendered files, as GitHub Pages would serve them). Another
// project on a shared machine may hold 4173: run with PW_PORT=4189 (or any free port).
const PORT = Number(process.env.PW_PORT ?? 4173);
// The site is built first, unless PW_PREBUILT says that the last build is this code's already, as in CI (TA-3).
const BUILD = process.env.PW_PREBUILT ? "" : "pnpm run build && ";

export default defineConfig({
  testDir: "tests/e2e",
  timeout: 30_000,
  fullyParallel: true,
  use: { baseURL: `http://localhost:${PORT}`, trace: "on-first-retry" },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: `${BUILD}pnpm run preview --port ${PORT} --strictPort`,
    url: `http://localhost:${PORT}`,
    reuseExistingServer: !process.env.CI,
    timeout: 120_000,
  },
});
