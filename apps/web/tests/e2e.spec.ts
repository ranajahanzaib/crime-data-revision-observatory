import { expect, test } from "@playwright/test";

test.describe("Crime Data Revision Observatory E2E", () => {
  test("Overview dashboard loads and displays mission title and metrics", async ({
    page,
  }) => {
    await page.goto("/");
    await expect(page).toHaveTitle(/Crime Data Revision Observatory/i);
    await expect(page.getByText("Revision Observatory").first()).toBeVisible();
    await expect(page.getByText("Demonstration Mode").first()).toBeVisible();
    await expect(
      page.getByText("Current Observed Records").first(),
    ).toBeVisible();
    await expect(
      page.getByText("Observed Revision Events").first(),
    ).toBeVisible();
  });

  test("Sidebar navigation navigates across primary pages", async ({
    page,
  }) => {
    await page.goto("/");

    // Navigate to Revisions Explorer
    await page.click('aside a[href="/revisions"]');
    await expect(page).toHaveURL(/.*\/revisions/);
    await expect(
      page.getByRole("heading", { name: "Revision Explorer" }),
    ).toBeVisible();

    // Navigate to Records
    await page.click('aside a[href="/records"]');
    await expect(page).toHaveURL(/.*\/records/);
    await expect(
      page.getByRole("heading", { name: "Record Explorer" }),
    ).toBeVisible();

    // Navigate to Classification Drift
    await page.click('aside a[href="/classification-drift"]');
    await expect(page).toHaveURL(/.*\/classification-drift/);
    await expect(
      page.getByRole("heading", { name: "Classification Drift" }),
    ).toBeVisible();

    // Navigate to Methodology
    await page.click('aside a[href="/methodology"]');
    await expect(page).toHaveURL(/.*\/methodology/);
    await expect(
      page.getByRole("heading", {
        name: "Scientific & Methodological Framework",
      }),
    ).toBeVisible();
  });

  test("Snapshot comparison page displays selection and waterfall structure", async ({
    page,
  }) => {
    await page.goto("/snapshots/compare");
    await expect(
      page.getByRole("heading", { name: "Compare Snapshots" }),
    ).toBeVisible();
    await expect(
      page.getByRole("heading", {
        name: "Waterfall Decomposition of Dataset Evolution",
      }),
    ).toBeVisible();
    await expect(page.getByText("REFERENCE SNAPSHOT A").first()).toBeVisible();
  });
});
