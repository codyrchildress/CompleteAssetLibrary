import test from "node:test";
import assert from "node:assert/strict";
import {
  demo,
  filter,
  initial,
  sorts,
  tagsFrom,
  tagOptions,
} from "../src/model";
const assets = demo().assets;
test("search combines fields across different sources", () => {
  assert.equal(
    filter(assets, { ...initial, search: "fantasy" }, sorts[0]).length,
    5,
  );
  assert.equal(
    filter(
      assets,
      { ...initial, search: "fantasy unity", kind: "Environment" },
      sorts[0],
    )[0].name,
    "Medieval Village",
  );
});
test("collections, favorites and tags intersect", () => {
  assert.deepEqual(
    filter(
      assets,
      {
        ...initial,
        page: "Favorites",
        collection: "Fantasy RPG",
        tags: ["Armor"],
      },
      sorts[0],
    ).map((a) => a.name),
    ["Crimson Knight"],
  );
});
test("sort and filter do not reorder originals", () => {
  assert.equal(
    filter(assets, initial, sorts[1])[0].name,
    "Alpine Lake Ambience",
  );
  assert.equal(assets[0].name, "Medieval Village");
  assert.deepEqual(tagsFrom("city, , city, new "), ["city", "new"]);
});
test("artwork sort keeps assets without covers discoverable", () => {
  const x = [{ ...assets[0], tile: undefined }, assets[1]];
  assert.deepEqual(
    filter(x, initial, "Covers first").map((a) => a.id),
    [assets[1].id, assets[0].id],
  );
});
test("account and hidden filters are independent of disk availability", () => {
  const items = [
    { ...assets[0], unityAccount: true, unityHidden: true },
    { ...assets[1], unityAccount: true, path: "disk" },
    assets[2],
  ];
  assert.equal(
    filter(items, { ...initial, page: "Unity account" }, sorts[0]).length,
    2,
  );
  assert.equal(
    filter(items, { ...initial, page: "Hidden in Unity" }, sorts[0]).length,
    1,
  );
  assert.equal(
    filter(
      items,
      { ...initial, page: "Unity account", status: "Catalog only" },
      sorts[0],
    ).length,
    1,
  );
});
test("combined tags use equivalent spellings and count each item once", () => {
  const items = [
    { ...assets[0], tags: ["Fantasy", "Lowpoly", "Low Poly"] },
    { ...assets[1], tags: ["sci-fi", "low_poly"] },
    { ...assets[2], tags: ["Fantasy"] },
  ];
  assert.deepEqual(tagOptions(items, []), [
    { label: "Fantasy", count: 2 },
    { label: "Low Poly", count: 2 },
    { label: "Sci-Fi", count: 1 },
  ]);
  assert.deepEqual(
    filter(items, { ...initial, tags: ["Fantasy", "Low Poly"] }, sorts[0]),
    [items[0]],
  );
  assert.deepEqual(
    filter(items, { ...initial, search: "SciFi low-poly" }, sorts[0]),
    [items[1]],
  );
  assert.deepEqual(tagOptions([], ["Fantasy"]), [
    { label: "Fantasy", count: 0 },
  ]);
});
test("only unresolved types are sent to review", () => {
  const items = ["Needs review", "Manual", "Imported type", undefined].map(
    (typeBasis, i) => ({ ...assets[i], kind: "Package", typeBasis }),
  );
  assert.deepEqual(
    filter(items, { ...initial, page: "Needs review" }, sorts[0]),
    [items[0]],
  );
});
test("no cover art respects store and manual covers", () => {
  const blank = { ...assets[0], tile: undefined, source: "Fab" };
  const results = filter(
    [
      blank,
      { ...blank, autoCover: "thumb.png" },
      { ...blank, cover: "manual.png" },
      { ...blank, source: "Unity Asset Store" },
      { ...blank, tile: 0 },
    ],
    { ...initial, status: "No cover art", source: "Fab" },
    sorts[0],
  );
  assert.deepEqual(results, [blank]);
});
test("Untagged uses visible tags and works across sources", () => {
  const items = [
    { ...assets[0], tags: undefined },
    { ...assets[1], tags: [], hiddenSuggestions: ["Magic"] },
    { ...assets[2], tags: ["Gameplay"] },
  ];
  const matches = filter(items, { ...initial, page: "Untagged" }, sorts[0]);
  assert.deepEqual(
    matches.map((a) => a.id).sort(),
    [items[0].id, items[1].id].sort(),
  );
  assert.deepEqual(
    filter(
      items,
      { ...initial, page: "Untagged", search: items[1].name },
      sorts[0],
    ),
    [items[1]],
  );
  assert.deepEqual(
    filter(items, { ...initial, tags: ["Magic"] }, sorts[0]),
    [],
  );
});
