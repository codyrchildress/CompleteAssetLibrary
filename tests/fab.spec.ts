import { test, expect } from "@playwright/test";

test("preview, cancel, select a subset and browse Fab with Unity", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const items = [
      {
        id: "fab:fixture1",
        name: "Forest Village",
        kind: "Environment",
        publisher: "Oak Studio",
        existing: false,
      },
      {
        id: "fab:fixture2",
        name: "Forest Sounds",
        kind: "Audio",
        publisher: "River Studio",
        existing: true,
      },
    ];
    const library = {
      home: "",
      collections: [],
      roots: [],
      assets: [
        {
          id: "unity:1",
          name: "Fantasy GUI",
          kind: "UI",
          source: "Unity Asset Store",
          unityAccount: true,
          added: 1,
          tags: ["Fantasy"],
        },
        {
          ...items[1],
          source: "Fab",
          fabId: "fixture2",
          added: 2,
          tags: ["Forest"],
        },
      ],
    };
    let canceled = false;
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        invoke: async (
          _command: string,
          { action, p }: { action: string; p: any },
        ) => {
          if (action === "load") return structuredClone(library);
          if (action === "fabPreview")
            return {
              token: canceled ? 2 : 1,
              items,
              pages: 2,
              duplicates: 1,
              skipped: 0,
            };
          if (action === "fabCancel") {
            canceled = p.token === 1;
            return null;
          }
          if (action === "fabImport") {
            if (
              !canceled ||
              p.token !== 2 ||
              p.ids.length !== 1 ||
              p.ids[0] !== items[0].id
            )
              throw Error("Unexpected selection");
            library.assets.push({
              ...items[0],
              fabId: "fixture1",
              source: "Fab",
              added: 3,
              tags: ["Fantasy", "Forest"],
            });
            return { count: 1, added: 1, covers: 0 };
          }
          throw Error("Unexpected action " + action);
        },
      },
    });
  });
  await page.goto("/");
  const dialog = page.getByRole("dialog");
  const cards = page.locator("article");
  const open = async () => {
    await page.getByRole("button", { name: "Add assets" }).first().click();
    await dialog.getByText("Fab library", { exact: true }).click();
    await dialog.getByText("Preview pages").click();
    await expect(dialog).toContainText("2 unique products");
  };
  await expect(cards).toHaveCount(2);
  await open();
  await expect(dialog).toContainText("Merged 1 repeated link.");
  await dialog.getByText("Cancel").click();
  await expect(cards).toHaveCount(2);
  await open();
  await page.screenshot({ path: ".tmp/fab-preview.png" });
  await dialog.getByText("Clear shown").click();
  await expect(
    dialog.getByRole("button", { name: /Import selected/ }),
  ).toBeDisabled();
  await dialog.getByLabel("Search Fab preview").fill("Oak");
  await dialog.getByText("Select shown").click();
  await dialog.getByLabel("Search Fab preview").clear();
  await expect(
    dialog.getByRole("checkbox", { name: "Forest Sounds" }),
  ).not.toBeChecked();
  await dialog.getByText("Import selected (1)").click();
  await expect(dialog).toContainText("Fab import complete");
  await dialog.getByText("View Fab").click();
  await expect(cards).toHaveCount(2);
  await expect(
    page.getByRole("heading", { name: "Fab", exact: true }),
  ).toBeVisible();
  await page.getByRole("button", { name: "All assets 3" }).click();
  await page.getByLabel("Search assets").fill("fantasy");
  await expect(cards).toHaveCount(2);
  await expect(page.getByText("Fantasy GUI")).toBeVisible();
  await expect(page.getByText("Forest Village")).toBeVisible();
  await page.getByLabel("Search assets").fill("fixture1");
  await expect(cards).toHaveCount(1);
});
