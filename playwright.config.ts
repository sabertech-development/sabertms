import { defineConfig, devices } from '@playwright/test';

const parsedWebServerTimeout = Number(process.env.PLAYWRIGHT_WEB_SERVER_TIMEOUT_MS);
const webServerTimeout = Number.isFinite(parsedWebServerTimeout) && parsedWebServerTimeout > 0
  ? parsedWebServerTimeout
  : 300_000;

export default defineConfig({
  testDir: './e2e',
  timeout: 30_000,
  expect: {
    timeout: 10_000,
  },
  use: {
    baseURL: 'http://127.0.0.1:4173',
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
  },
  webServer: {
    command: 'cd frontend && trunk serve --config Trunk.toml --address 127.0.0.1 --port 4173',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: !process.env.CI,
    timeout: webServerTimeout,
  },
  projects: [
    {
      name: 'chromium',
      use: { ...devices['Desktop Chrome'] },
    },
  ],
});
