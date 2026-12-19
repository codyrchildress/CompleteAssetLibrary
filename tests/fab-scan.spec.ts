import { test, expect, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";

const script = readFileSync("src-tauri/src/fab_scan.js", "utf8");
const id = (n: number) =>
  "a0000000-0000-4000-8000-" + String(n).padStart(12, "0");
const tile = (n: number) =>
  '<li><div><a href="/listings/' +
  id(n) +
  '?ref=discard">Village ' +
  n +
  '</a></div><a href="/sellers/oak">Oak</a></li>';
const step = async (page: Page) => page.evaluate(script) as Promise<any>;
const fab = "https://www.fab.com";
async function fixture(page: Page, html: string) {
  await page.route("**/*", (route) => {
    const url = new URL(route.request().url());
    if (url.origin === fab || url.origin === "https://www.epicgames.com")
      return route.fulfill({
        contentType: "text/html",
        body: "<!doctype html><main>" + html + "</main>",
      });
    if (url.origin === "https://media.fab.com")
      return route.fulfill({
        contentType: "image/svg+xml",
        headers: { "Access-Control-Allow-Origin": "*" },
        body: '<svg width="8" height="8" xmlns="http://www.w3.org/2000/svg"><rect width="8" height="8" fill="blue"/></svg>',
      });
    return route.abort();
  });
  await page.goto(fab + "/library");
}

test("only My Library yields listings, deduplicated with optional public covers", async ({
  page,
}) => {
  await fixture(
    page,
    '<div role="status">1,012 products</div><aside>' +
      tile(4) +
      '</aside><section aria-label="Recommended">' +
      tile(5) +
      "</section><ul>" +
      tile(1).replace(
        "</li>",
        '<img src="https://media.fab.com/cover.svg"></li>',
      ) +
      tile(1) +
      "</ul>" +
      '<a href="https://bogus.example/listings/' +
      id(6) +
      '">Wrong site</a>',
  );
  const first = await step(page);
  expect(first.rows).toEqual([
    { id: id(1), name: "Village 1", publisher: "Oak" },
  ]);
  expect(first.total).toBe(1012);
  await expect
    .poll(async () => (await step(page)).covers[0]?.jpeg)
    .toMatch(/^\/9j\//);
  expect((await step(page)).rows).toEqual([]);
  for (const url of [
    fab + "/discover",
    fab + "/signin",
    "https://www.epicgames.com/id/login",
  ]) {
    await page.goto(url);
    expect(await step(page)).toBeNull();
  }
});

test("scrolls a nested grid and captures products before recycled tiles disappear", async ({
  page,
}) => {
  await fixture(
    page,
    '<div id="grid" style="height:250px;overflow-y:auto"><ul style="height:600px">' +
      tile(1) +
      "</ul></div><button>Load more</button>",
  );
  await page.evaluate((newTile) => {
    document.getElementById("grid")!.onscroll = () => {
      document.querySelector("ul")!.innerHTML = newTile;
    };
    document.querySelector("button")!.onclick = () => {
      document
        .querySelector("ul")!
        .insertAdjacentHTML(
          "beforeend",
          newTile
            .replaceAll("000000000002", "000000000003")
            .replace("Village 2", "Village 3"),
        );
      document.querySelector("button")!.remove();
    };
  }, tile(2));
  const one = await step(page);
  expect(one.rows[0].id).toBe(id(1));
  expect(one.position).toBeGreaterThan(0);
  await expect(page.getByText("Village 2")).toBeVisible();
  const two = await step(page);
  expect(two.rows[0].id).toBe(id(2));
  await expect.poll(async () => (await step(page)).bottom).toBe(true);
  await expect(page.getByText("Village 3")).toBeVisible();
  expect((await step(page)).rows.map((r: any) => r.id)).toEqual([id(3)]);
});

test("advances pagination only when all listing cards have been captured", async ({
  page,
}) => {
  await fixture(
    page,
    "<style>ul{display:grid;grid-template-columns:repeat(8,1fr)}</style><ul>" +
      Array.from({ length: 104 }, (_, i) => tile(i + 1)).join("") +
      '</ul><aside><button>Next page</button></aside><nav aria-label="Pagination"><button>Next</button></nav>',
  );
  await page.evaluate((next) => {
    document
      .querySelector("aside button")!
      .addEventListener("click", () => document.body.replaceChildren());
    document.querySelector("nav button")!.addEventListener("click", () => {
      document.querySelector("ul")!.innerHTML = next;
    });
  }, tile(105));
  const first = await step(page);
  expect(first.rows).toHaveLength(100);
  expect(first.bottom).toBe(false);
  expect((await step(page)).rows).toHaveLength(4);
  await expect(page.getByText("Village 105")).toBeVisible();
  expect((await step(page)).rows[0].id).toBe(id(105));
});

test("automatic scan can be canceled and flags a short preview without importing", async ({
  page,
}) => {
  await page.addInitScript(() => {
    let token = 0,
      polls = 0;
    const actions: string[] = [];
    const allowFinish = new Promise<void>((resolve) =>
      Object.assign(window, { finishPreview: resolve }),
    );
    Object.assign(window, {
      isTauri: true,
      actions,
      __TAURI_INTERNALS__: {
        invoke: async (
          _: string,
          { action, p }: { action: string; p: any },
        ) => {
          actions.push(action);
          if (action === "load")
            return { home: "", collections: [], roots: [], assets: [] };
          if (action === "fabLiveStart")
            return {
              token: ++token,
              stage: "waiting",
              count: 0,
              covers: 0,
              total: null,
            };
          if (token !== p.token) throw Error("Wrong token");
          if (action === "fabLiveCancel" || action === "fabCancel") return null;
          if (action === "fabLivePoll") {
            const scan = { token, count: 1, covers: 0, total: 3 };
            if (token === 1 || polls++ === 0)
              return { ...scan, stage: "scanning" };
            await allowFinish;
            return {
              preview: {
                token,
                scan: { ...scan, stage: "end" },
                pages: 0,
                duplicates: 0,
                skipped: 0,
                items: [
                  {
                    id: "fab:sample",
                    name: "Mountain",
                    kind: "Environment",
                    publisher: "Oak",
                    existing: false,
                  },
                ],
              },
            };
          }
          throw Error(action);
        },
      },
    });
  });
  await page.goto("/");
  const dialog = page.getByRole("dialog");
  await page.getByRole("button", { name: "Add assets" }).first().click();
  await dialog.getByText("Fab library", { exact: true }).click();
  const start = dialog.getByText("Scan Fab library", { exact: true });
  await page.screenshot({ path: ".tmp/fab-start.png" });
  await start.click();
  await expect(dialog.getByText("Review now")).toBeDisabled();
  await dialog.getByText("Cancel scan").click();
  await start.click();
  await expect(dialog).toContainText("1 product found");
  await page.evaluate(() => (window as any).finishPreview());
  await expect(dialog.getByRole("alert")).toContainText(
    "Fab reported 3 products",
  );
  await expect(dialog).toContainText("2 missing from this scan");
  await expect(dialog).not.toContainText("0 saved");
  await expect(dialog.getByText("Import selected (1)")).toBeEnabled();
  await dialog.getByText("Cancel", { exact: true }).click();
  const actions = await page.evaluate(() => (window as any).actions);
  expect(actions).toContain("fabLiveCancel");
  expect(actions).toContain("fabCancel");
  expect(actions).not.toContain("fabImport");
});
test("reads both library routes and the status outside main, then recovers lazy art", async ({
  page,
}) => {
  await fixture(
    page,
    "<ul>" +
      tile(1).replace("/listings/", "/library/assets/") +
      tile(2) +
      tile(2).replace("/listings/", "/library/assets/") +
      "</ul></main><div role='status'>1,209 results available</div><main>",
  );
  const first = await step(page);
  expect(first.rows).toHaveLength(2);
  expect(first.rows[0]).toMatchObject({
    id: id(1),
    libraryAsset: true,
    name: "Village 1",
    publisher: "Oak",
  });
  expect(first.total).toBe(1209);
  await page
    .locator("li")
    .first()
    .evaluate((el) =>
      el.insertAdjacentHTML(
        "beforeend",
        '<img data-src="https://media.fab.com/lazy.svg">',
      ),
    );
  await step(page);
  await expect.poll(async () => (await step(page)).covers[0]?.id).toBe(id(1));
});
test("uses exact top-level product counts for a rounded total and ignores foreign assets", async ({
  page,
}) => {
  await fixture(
    page,
    '<div role="tree"><div role="treeitem">All products 1.2K</div><div role="treeitem">3D<span>848</span></div><div role="treeitem">Other 361</div></div><div role="status">12 results available</div><ul>' +
      tile(1) +
      tile(2).replace("/listings/", "https://fake.invalid/library/assets/") +
      "</ul>",
  );
  const first = await step(page);
  expect(first.total).toBe(1209);
  expect(first.rows).toHaveLength(1);
});
