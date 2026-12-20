import { test, expect } from "@playwright/test";

test("review, hide and restore suggestions without saving derived fields", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const asset = {
      id: "fab:fixture",
      fabId: "fixture",
      name: "Arcane Forest",
      source: "Fab",
      kind: "Environment",
      added: 1,
    };
    const evidence = { Magic: "Title · arcane", Forest: "Title · forest" };
    const automaticTags = Object.keys(evidence);
    let hiddenSuggestions: string[] = [];
    let custom: string[] | undefined;
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        invoke: async (
          _command: string,
          { action, p }: { action: string; p: any },
        ) => {
          if (action === "load") {
            const visible = automaticTags.filter(
              (t) => !hiddenSuggestions.includes(t),
            );
            const tags = custom
              ? {
                  tags: custom,
                  suggestedTags: [],
                  tagEvidence: {},
                  automaticTags,
                }
              : {
                  tags: visible,
                  suggestedTags: visible,
                  tagEvidence: evidence,
                  hiddenSuggestions,
                };
            return structuredClone({
              home: "",
              roots: [],
              collections: [],
              assets: [{ ...asset, ...tags }],
            });
          }
          if (action === "save" && p.id === asset.id) {
            const keys = Object.keys(p.data).sort().join(",");
            if (keys === "hiddenSuggestions")
              hiddenSuggestions = p.data.hiddenSuggestions;
            else if (keys === "tags" && Array.isArray(p.data.tags))
              custom = p.data.tags;
            else if (
              keys === "hiddenSuggestions,tags" &&
              p.data.tags === null &&
              p.data.hiddenSuggestions === null
            ) {
              custom = undefined;
              hiddenSuggestions = [];
            } else throw Error("Unexpected change " + keys);
            return null;
          }
          throw Error("Unexpected request " + action);
        },
      },
    });
  });
  await page.goto("/");
  const details = page.getByRole("dialog");
  const button = (name: string) =>
    details.getByRole("button", { name, exact: true });
  const chips = details.locator("button.tag");
  await page.locator(".asset").click();
  await expect(details.getByTitle("Title · arcane")).toBeVisible();
  await details.locator("summary").click();
  await expect(details.getByText("Title · forest")).toBeVisible();
  await button("Hide Magic").click();
  await expect(chips).toHaveText(["Forest"]);
  await button("Hide Forest").click();
  await expect(chips).toHaveCount(0);
  await expect(details.locator("summary")).toContainText("2 hidden");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: /Untagged/ }).click();
  await page.locator(".asset").click();
  await details.locator("summary").click();
  await button("Restore Forest").click();
  await expect(chips).toHaveText(["Forest"]);
  await expect(page.locator("article")).toHaveCount(0);
  await button("Edit").click();
  await details.getByLabel("Tags").fill("My pack");
  await expect(details.getByText(/pauses automatic tags/)).toBeVisible();
  await button("Save asset").click();
  await expect(chips).toHaveText(["My pack"]);
  await details.locator("summary").click();
  await expect(details.locator(".tagReasons .tag")).toHaveText([
    "Magic",
    "Forest",
  ]);
  await button("Use automatic tags").click();
  await expect(chips).toHaveText(["Magic", "Forest"]);
  await chips.first().click();
  await expect(page.locator(".activeTags")).toContainText("Magic");
  await expect(page.locator("article")).toHaveCount(1);
});
