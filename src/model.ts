export type Asset = {
  id: string;
  name: string;
  kind: string;
  source: string;
  added: number;
  star?: boolean;
  tags?: string[];
  suggestedTags?: string[];
  tagEvidence?: Record<string, string>;
  hiddenSuggestions?: string[];
  automaticTags?: string[];
  typeBasis?: string;
  collections?: string[];
  publisher?: string;
  url?: string;
  notes?: string;
  license?: string;
  engine?: string;
  path?: string;
  bytes?: number;
  format?: string;
  version?: string;
  productId?: string;
  fabId?: string;
  unityAccount?: boolean;
  unityHidden?: boolean;
  accountCover?: string;
  storeVersion?: string;
  purchaseDate?: string;
  missing?: boolean;
  manual?: boolean;
  category?: string;
  cover?: string;
  autoCover?: string;
  tile?: number;
};
export type Library = {
  assets: Asset[];
  collections: string[];
  roots: [string, boolean][];
  home: string;
};
export const empty: Library = {
  assets: [],
  collections: [],
  roots: [],
  home: "",
};
export const kinds = [
  "3D Model",
  "Environment",
  "Character",
  "Animation",
  "Audio",
  "Image",
  "Material",
  "VFX",
  "Shader",
  "Template",
  "UI",
  "Package",
  "Tool",
  "Video",
  "Font",
  "Other",
];
export const sources = [
  "Unity Asset Store",
  "Fab",
  "KitBash3D",
  "Sketchfab",
  "CGTrader",
  "Humble Bundle",
  "Local files",
];
export const unique = (strings: string[]) =>
  Array.from(new Set(strings.filter(Boolean)));
export const tagsFrom = (s: string) =>
  unique(s.split(",").map((t) => t.trim()));
export const sizes = (n: number) =>
  n < 1024
    ? n + " B"
    : n < 1048576
      ? (n / 1024).toFixed(1) + " KB"
      : n < 1073741824
        ? (n / 1048576).toFixed(1) + " MB"
        : (n / 1073741824).toFixed(2) + " GB";
export const sorts = [
  "Recently added",
  "Name A–Z",
  "Name Z–A",
  "Largest first",
  "Covers first",
];
export const initial = {
  page: "All assets",
  source: "",
  collection: "",
  kind: "",
  tags: [] as string[],
  status: "",
  search: "",
};
export type Filters = typeof initial;
// Preserve the stored label while treating e.g. Lowpoly and Low Poly as one filter.
export function tagKey(tag: string) {
  const lower = tag.toLowerCase();
  return lower.replace(/[\s_-]+/g, "") || lower;
}
export function tagOptions(items: Asset[], selected: string[]) {
  const options = new Map<string, { label: string; count: number }>();
  for (const label of selected) options.set(tagKey(label), { label, count: 0 });
  for (const a of items) {
    const counted = new Set<string>();
    for (const tag of a.tags || []) {
      const key = tagKey(tag);
      if (counted.has(key)) continue;
      counted.add(key);
      const option = options.get(key);
      if (option) option.count++;
      else
        options.set(key, {
          label:
            key === "lowpoly" ? "Low Poly" : key === "scifi" ? "Sci-Fi" : tag,
          count: 1,
        });
    }
  }
  return [...options.values()].sort((a, b) => a.label.localeCompare(b.label));
}
export function filter(items: Asset[], f: Filters, sort: string) {
  const words = f.search.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const selected = f.tags.map(tagKey);
  const results = items.filter((a) => {
    if (f.page === "Needs review" && a.typeBasis !== "Needs review")
      return false;
    if (f.page === "Untagged" && a.tags?.length) return false;
    if (f.page === "Favorites" && !a.star) return false;
    if (f.page === "Unity account" && !a.unityAccount) return false;
    if (f.page === "Hidden in Unity" && !a.unityHidden) return false;
    if (f.page === "Recently added" && a.added < Date.now() - 30 * 86400000)
      return false;
    if (f.collection && !a.collections?.includes(f.collection)) return false;
    if (
      (f.source && a.source !== f.source) ||
      (f.kind && f.kind !== a.kind) ||
      !selected.every((key) => a.tags?.some((tag) => tagKey(tag) === key))
    )
      return false;
    if (f.status === "No cover art") {
      if (a.cover || a.autoCover || a.tile !== undefined) return false;
    } else if (f.status && f.status !== availability(a)) return false;
    if (!words.length) return true;
    const fields = [
      a.name,
      a.source,
      a.kind,
      a.publisher,
      a.category,
      a.format,
      a.engine,
      a.license,
      a.notes,
      a.path,
      a.productId,
      a.fabId,
      a.purchaseDate,
      a.storeVersion,
      ...(a.tags || []),
      ...(a.collections || []),
    ]
      .join(" ")
      .toLowerCase();
    return words.every(
      (word) =>
        fields.includes(word) ||
        a.tags?.some((t) => tagKey(t).includes(tagKey(word))),
    );
  });
  const hasArt = (a: Asset) =>
    Number(Boolean(a.cover || a.autoCover || a.tile !== undefined));
  return results.sort((a, b) =>
    sort === sorts[4]
      ? hasArt(b) - hasArt(a) || b.added - a.added
      : sort === sorts[1]
        ? a.name.localeCompare(b.name)
        : sort === sorts[2]
          ? b.name.localeCompare(a.name)
          : sort === sorts[3]
            ? (b.bytes || 0) - (a.bytes || 0)
            : b.added - a.added,
  );
}
export const availability = (a: Asset) =>
  a.missing ? "Missing" : a.path ? "On disk" : "Catalog only";
export function demo(): Library {
  const items = [
    ["Medieval Village", "Environment", 0, "Fantasy, Medieval, Modular"],
    ["Crimson Knight", "Character", 1, "Fantasy, Armor, Medieval"],
    ["Ancient Redwood Forest", "Environment", 2, "Nature, Forest, Realistic"],
    ["Neon District", "Environment", 2, "Sci-Fi, City, Cyberpunk"],
    ["Treasure Chest", "3D Model", 3, "Fantasy, Stylized, Props"],
    ["Alpine Lake Ambience", "Audio", 5, "Nature, Ambience, Water"],
    ["Arcane Portals", "VFX", 0, "Fantasy, Magic"],
    ["Sci-Fi Cargo Crates", "3D Model", 4, "Sci-Fi, Props"],
    ["Alpine Peaks", "Environment", 1, "Nature, Mountains"],
    ["Mossy Stone Wall", "Material", 0, "Medieval, Stone"],
    ["Fox Companion", "Character", 3, "Stylized, Fantasy"],
    ["Orbital Hangar", "Environment", 6, "Sci-Fi, Space"],
  ] as const;
  const collections = ["Fantasy RPG", "Sci-Fi World", "Nature Studies"];
  return {
    ...empty,
    collections,
    assets: items.map(([name, kind, s, t], i) => ({
      id: "sample" + i,
      tile: i,
      name,
      kind,
      source: sources[s],
      tags: tagsFrom(t),
      star: [1, 4, 6].includes(i),
      added: Date.now() - i * 3600000,
      collections: collections.filter((_, j) =>
        t.includes(["Fantasy", "Sci-Fi", "Nature"][j]),
      ),
    })),
  };
}
