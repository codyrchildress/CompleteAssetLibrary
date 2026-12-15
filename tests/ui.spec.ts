import { test, expect } from "@playwright/test";
test("browse, favorite, create a collection, add a link, edit and reload", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("/");
  const cards = page.locator("article");
  await expect(cards).toHaveCount(12);
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: ".tmp/demo.png" });
  await page.getByLabel("Search assets").fill("fantasy");
  await expect(cards).toHaveCount(5);
  await page.getByRole("button", { name: "Asset types" }).click();
  await page.locator(".menu button").getByText("Environment").click();
  await expect(cards).toHaveCount(1);
  await cards.first().getByTitle("Add to favorites").click();
  await page.getByTitle("List view").click();
  await page.locator(".asset").first().click();
  await page.getByRole("dialog").getByText("New collection").click();
  await page.getByLabel("Collection name").fill("Worldbuilding");
  await page.getByText("Create and add asset").click();
  await page.getByTitle("Close", { exact: true }).click();
  await page.getByText("Worldbuilding").click();
  await expect(cards).toHaveCount(1);
  await page.getByText("Add assets").click();
  await page.getByText("Add demo entry").click();
  await page.getByLabel("Asset name").fill("Pines");
  await page.getByRole("dialog").getByLabel("Source").fill("My own files");
  await page.getByLabel("Product link").fill("https://example.com");
  await page.getByText("Save asset").click();
  await page.getByRole("button", { name: "Edit", exact: true }).click();
  await page.getByLabel("Notes").fill("For the mountains");
  await page.getByText("Save asset").click();
  await expect(page.getByRole("dialog")).toContainText("For the mountains");
  await page.reload();
  await page.getByText("Worldbuilding").click();
  await expect(cards).toHaveCount(2);
  await page.getByTitle("Manage collection").click();
  await page.getByLabel("Collection name").fill("Woodland");
  await page.getByText("Save changes").click();
  await expect(page.getByRole("heading", { name: "Woodland" })).toBeVisible();
  await expect(cards).toHaveCount(2);
  await page.setViewportSize({ width: 900, height: 620 });
  await expect(page.getByText("Pines")).toBeVisible();
  expect(errors).toEqual([]);
});
test("search tags, combine them, and clear without losing the text search", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByLabel("Search assets").fill("fantasy");
  await page.getByRole("button", { name: "Tags", exact: true }).click();
  await page.getByLabel("Find tags").fill("fant");
  await page.getByRole("checkbox", { name: "Fantasy" }).check();
  await expect(page.locator("article")).toHaveCount(5);
  await page.getByRole("checkbox", { name: "Magic" }).check();
  await expect(page.locator("article")).toHaveCount(1);
  await expect(page.locator("article")).toContainText("Arcane Portals");
  await page.keyboard.press("Escape");
  await expect(page.getByLabel("Find tags")).toHaveCount(0);
  await expect(page.getByLabel("Search assets")).toHaveValue("fantasy");
  await page.getByLabel("Remove tag Magic").click();
  await expect(page.locator("article")).toHaveCount(5);
  await page.getByRole("button", { name: "Clear", exact: true }).click();
  await expect(page.locator("article")).toHaveCount(12);
});

test("review a mixed package and keep suggestions when editing notes", async ({
  page,
}) => {
  await page.goto("/");
  await page.evaluate(() =>
    localStorage.setItem(
      "demo-v1",
      JSON.stringify({
        assets: [
          {
            id: "example",
            name: "Enchanted box",
            source: "Unity Asset Store",
            kind: "Package",
            typeBasis: "Needs review",
            tags: ["Magic"],
            suggestedTags: ["Magic"],
            added: 1,
          },
        ],
        collections: [],
        roots: [],
        home: "",
      }),
    ),
  );
  await page.reload();
  await page.getByRole("button", { name: /Needs review/ }).click();
  await page.locator(".asset").click();
  await page
    .getByRole("combobox", { name: "Asset type" })
    .selectOption("Shader");
  await page.getByRole("button", { name: "Set type", exact: true }).click();
  await expect(page.locator("article")).toHaveCount(0);
  await expect(page.getByRole("dialog")).toContainText("Manual");
  await page.getByRole("button", { name: "Edit", exact: true }).click();
  await page.getByLabel("Notes").fill("Useful");
  await page.getByText("Save asset").click();
  await expect(page.getByTitle("Suggested from Unity metadata")).toBeVisible();
  await page.reload();
  await expect(page.locator("article")).toContainText("Shader");
  await expect(page.getByRole("button", { name: /Needs review/ })).toHaveCount(
    0,
  );
});
test("compact gallery cards show their full type", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("cardSize", "185"));
  await page.goto("/");
  const types = page.locator("article .meta > span:last-child");
  await expect(types).toHaveCount(12);
  await expect(page.locator("article .storeSuffix").first()).toBeHidden();
  expect(
    await types.evaluateAll((nodes) =>
      nodes.every((node) => node.scrollWidth <= node.clientWidth),
    ),
  ).toBe(true);
});
