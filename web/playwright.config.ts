import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "tests",
  testMatch: "*.spec.ts",
  outputDir: "../.cache/playwright-results",
  reporter: "line",
  use: { browserName: "chromium" },
});
