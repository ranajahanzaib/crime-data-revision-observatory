import { test } from "@playwright/test";
import * as fs from "fs";
import * as path from "path";

const viewports = [
  { name: "1440x900", width: 1440, height: 900 },
  { name: "1920x1080", width: 1920, height: 1080 },
  { name: "1280x800", width: 1280, height: 800 },
  { name: "390x844_mobile", width: 390, height: 844 },
];

for (const vp of viewports) {
  test(`Capture responsive screenshots for viewport ${vp.name}`, async ({
    page,
  }) => {
    const screenshotDir = path.resolve(
      __dirname,
      "../../../docs/screenshots",
      vp.name,
    );
    fs.mkdirSync(screenshotDir, { recursive: true });

    await page.setViewportSize({ width: vp.width, height: vp.height });

    const routes = [
      { url: "/", name: "01_overview.png" },
      { url: "/revisions", name: "02_revisions.png" },
      { url: "/classification-drift", name: "03_drift.png" },
      { url: "/snapshots/compare", name: "04_compare.png" },
    ];

    for (const r of routes) {
      await page.goto(r.url, { waitUntil: "networkidle" });
      await page.waitForTimeout(600);
      const dest = path.join(screenshotDir, r.name);
      await page.screenshot({ path: dest, fullPage: false });
      console.log(`Saved ${vp.name} screenshot: ${dest}`);
    }
  });
}
