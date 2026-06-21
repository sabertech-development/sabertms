import { defineConfig, devices } from '@playwright/test';

const parsedWebServerTimeout = Number(process.env.PLAYWRIGHT_WEB_SERVER_TIMEOUT_MS);
const webServerTimeout = Number.isFinite(parsedWebServerTimeout) && parsedWebServerTimeout > 0
  ? parsedWebServerTimeout
  : 300_000;
const baseURL = process.env.PLAYWRIGHT_BASE_URL ?? 'http://127.0.0.1:4173';
const usesLocalWebServer = /^https?:\/\/(127\.0\.0\.1|localhost)(:\d+)?/i.test(baseURL)
  && process.env.PLAYWRIGHT_SKIP_WEB_SERVER !== '1';

export default defineConfig({
  testDir: './e2e',
  timeout: 30_000,
  expect: {
    timeout: 10_000,
  },
  use: {
    baseURL,
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
  },
  webServer: usesLocalWebServer ? {
    command: 'powershell -NoProfile -Command "$env:NO_COLOR = \'true\'; Set-Location frontend; trunk serve --config Trunk.toml --address 127.0.0.1 --port 4173"',
    url: baseURL,
    reuseExistingServer: !process.env.CI,
    timeout: webServerTimeout,
  } : undefined,
  projects: [
    {
      name: 'chromium',
      use: { ...devices['Desktop Chrome'] },
    },
  ],
});
