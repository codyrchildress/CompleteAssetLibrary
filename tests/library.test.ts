import test from "node:test";
import assert from "node:assert/strict";
import { demo, filter, initial, sorts, tagsFrom } from "../src/model";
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
        tag: "Armor",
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
