import { defineConfig, devices } from "@playwright/test";

// Smoke tests run against the Vite dev server. The backend is stubbed
// per-test via `page.route`, so no running Rust service is required.
// The main preview server's port. Another project's server may already hold 4173 on a shared machine, and
// reusing it would test the wrong app: run with PW_PORT=4183 (or any free port) to avoid that.
const PORT = Number(process.env.PW_PORT ?? 4173);
const DEMO_PORT = PORT + 1;
// The app is built first, unless PW_PREBUILT says that the last build is this code's already, as in CI's `ui` job (TA-3). One build
// serves every configuration: the settings below are read when the server starts.
const BUILD = process.env.PW_PREBUILT ? "" : "npm run build && ";

export default defineConfig({
  testDir: "tests/e2e",
  timeout: 30_000,
  fullyParallel: true,
  use: {
    baseURL: `http://localhost:${PORT}`,
    trace: "on-first-retry",
  },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"] },
      testIgnore: [/mobile\.spec\.ts/, /every-locale\.spec\.ts/],
    },
    // T-28k (repo tasks.md EV-1): a phone-width audit across every
    // route — 390x844 per the task's own spec (roughly an iPhone 12
    // mini). A separate project rather than a per-test viewport
    // override, so `pnpm test:e2e --project=mobile` runs it in
    // isolation, matching the acceptance text's "runs the mobile
    // project in CI".
    {
      name: "mobile",
      testMatch: /mobile\.spec\.ts/,
      use: {
        ...devices["Desktop Chrome"],
        viewport: { width: 390, height: 844 },
      },
    },
    // WW-1.1: every page route in every locale is about 900 page loads. Run alongside the other specs it slowed the
    // preview server enough that axe audits in CI ran on pages not yet drawn (no title, main or h1), so it runs
    // after the other two projects, on its own. CI runs it on a runner of its own (TA-1): `--project=every-locale
    // --no-deps` there, and the rest with PW_SKIP_EVERY_LOCALE set, so a project added here is still run.
    ...(process.env.PW_SKIP_EVERY_LOCALE
      ? []
      : [
          {
            name: "every-locale",
            testMatch: /every-locale\.spec\.ts/,
            use: { ...devices["Desktop Chrome"] },
            dependencies: ["chromium", "mobile"],
          },
        ]),
  ],
  // Test the production build via `vite preview`: it serves static,
  // correctly-typed ES modules, avoiding the `vite dev` cold-start
  // dependency-optimization race that flakes module loading.
  webServer: [
    {
      command: `${BUILD}npm run preview -- --port ${PORT} --strictPort`,
      url: `http://localhost:${PORT}`,
      reuseExistingServer: !process.env.CI,
      timeout: 120_000,
      // Direct OpenID Connect sign-in (HD-12) is switched on for the browser suite and pointed
      // at the mock Entra-compatible provider and mock API below.
      env: {
        PUBLIC_OIDC_DIRECT_ENABLED: "true",
        PUBLIC_OIDC_DIRECT_PROVIDER: "Microsoft Entra ID",
        OIDC_ISSUER:
          "http://localhost:4180/11111111-2222-3333-4444-555555555555/v2.0",
        OIDC_CLIENT_ID: "mock-client-id",
        OIDC_TENANT_ID: "11111111-2222-3333-4444-555555555555",
        OIDC_END_SESSION: "true",
        PROJECT_PORTFOLIO_MANAGEMENT_API_URL: "http://localhost:4181",
        // No authentication service: nothing may listen on this port, so a magic-link session meets an outage (AU-177),
        // and a service that happens to run on this machine is never asked.
        AUTH_API_URL: "http://localhost:9",
      },
    },
    {
      // Demonstration mode (port 4174): the same build with PPM_DEMO_MODE=true.
      command: "node tests/e2e/support/demo-server.mjs",
      url: `http://localhost:${DEMO_PORT}`,
      env: { PW_PORT: String(PORT) },
      reuseExistingServer: !process.env.CI,
      timeout: 240_000,
    },
    {
      // A minimal Microsoft Entra ID-compatible OIDC provider (4180) and an API that only
      // accepts tokens it issued (4181).
      command: "node tests/e2e/support/entra-mock.mjs",
      env: {
        MOCK_REDIRECT_URI: `http://localhost:${PORT}/signin/oidc/callback`,
      },
      url: "http://localhost:4180/__health",
      reuseExistingServer: !process.env.CI,
      timeout: 30_000,
    },
  ],
});
