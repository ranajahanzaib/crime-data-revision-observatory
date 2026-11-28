import { test } from "@playwright/test";
import * as fs from "fs";
import * as path from "path";

test("Capture application screenshots", async ({ page }) => {
  const screenshotDir = path.resolve(__dirname, "../../../docs/screenshots");
  fs.mkdirSync(screenshotDir, { recursive: true });

  await page.setViewportSize({ width: 1440, height: 900 });

  const routes = [
    { url: "/", name: "01_overview_dashboard.png" },
    { url: "/revisions", name: "02_revision_explorer.png" },
    { url: "/classification-drift", name: "03_classification_drift.png" },
    { url: "/snapshots/compare", name: "04_snapshot_compare.png" },
    { url: "/methodology", name: "05_methodology.png" },
  ];

  for (const r of routes) {
    await page.goto(r.url, { waitUntil: "networkidle" });
    await page.waitForTimeout(1000);
    const dest = path.join(screenshotDir, r.name);
    await page.screenshot({ path: dest, fullPage: false });
    console.log(`Saved screenshot: ${dest}`);
  }
});
