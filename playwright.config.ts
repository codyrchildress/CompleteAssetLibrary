import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "tests",
  testMatch: "*.spec.ts",
  outputDir: ".tmp/test-results",
  use: {
    channel: "msedge",
    baseURL: "http://127.0.0.1:1420",
    viewport: { width: 1440, height: 940 },
  },
  webServer: {
    command: "npm run dev -- --host 127.0.0.1",
    url: "http://127.0.0.1:1420",
    reuseExistingServer: false,
  },
});
