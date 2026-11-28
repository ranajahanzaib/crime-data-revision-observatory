import { chromium } from "@playwright/test";
import * as fs from "fs";
import * as path from "path";

async function capture() {
  const screenshotDir = path.resolve(__dirname, "../../docs/screenshots");
  fs.mkdirSync(screenshotDir, { recursive: true });

  const browser = await chromium.launch();
  const page = await browser.newPage({
    viewport: { width: 1440, height: 900 },
  });

  const routes = [
    { url: "http://localhost:4123/", name: "01_overview_dashboard.png" },
    {
      url: "http://localhost:4123/revisions",
      name: "02_revision_explorer.png",
    },
    {
      url: "http://localhost:4123/classification-drift",
      name: "03_classification_drift.png",
    },
    {
      url: "http://localhost:4123/snapshots/compare",
      name: "04_snapshot_compare.png",
    },
    { url: "http://localhost:4123/methodology", name: "05_methodology.png" },
  ];

  for (const r of routes) {
    console.log(`Capturing ${r.url} -> ${r.name}...`);
    await page.goto(r.url, { waitUntil: "networkidle" });
    await page.waitForTimeout(1000);
    const dest = path.join(screenshotDir, r.name);
    await page.screenshot({ path: dest, fullPage: false });
    console.log(`Saved screenshot: ${dest}`);
  }

  await browser.close();
  console.log("All screenshots captured successfully!");
}

capture().catch((err) => {
  console.error(err);
  process.exit(1);
});
