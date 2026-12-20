import { useState } from "react";
import { ImagePlus, Plus, X } from "lucide-react";
import { type Asset, kinds, sources, unique, tagsFrom } from "./model";
import { Preview } from "./components";
export function Editor({
  a,
  home,
  save,
  pick,
  cancel,
  allSources,
  collections,
}: {
  a: Asset;
  home: string;
  save: (item: Asset) => void;
  pick: () => Promise<string | null>;
  cancel: () => void;
  allSources: string[];
  collections: string[];
}) {
  const [item, set] = useState(a),
    [tags, tag] = useState(a.tags?.join(", ") || "");
  const update = (key: keyof Asset, value: unknown) =>
    set({ ...item, [key]: value });
  const input = (key: keyof Asset, label: string, placeholder = "") => (
    <label>
      {label}
      <input
        placeholder={placeholder}
        required={key === "name" || key === "source"}
        pattern={
          key === "url"
            ? "https?://.+"
            : key === "name" || key === "source"
              ? ".*\\S.*"
              : undefined
        }
        type={key === "url" ? "url" : "text"}
        list={key === "source" ? "sources" : undefined}
        value={String(item[key] || "")}
        onChange={(e) => update(key, e.target.value)}
      />
    </label>
  );
  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        save({
          ...item,
          name: item.name.trim(),
          source: item.source.trim(),
          tags: tags === (a.tags?.join(", ") || "") ? a.tags : tagsFrom(tags),
        });
      }}
    >
      <div className="coverEdit">
        <div className="thumb">
          <Preview key={item.cover} a={item} home={home} />
        </div>
        <button
          type="button"
          className="control"
          onClick={async () => {
            const v = await pick();
            if (v) update("cover", v);
          }}
        >
          <ImagePlus /> Choose cover
        </button>
        {item.cover && (
          <button
            className="icon"
            type="button"
            title="Reset cover"
            onClick={() => update("cover", "")}
          >
            <X />
          </button>
        )}
      </div>
      {input("name", "Asset name", "e.g. Elven Village")}
      <div className="pair">
        {input("source", "Source", "Store or creator")}
        <datalist id="sources">
          {unique([...sources, ...allSources]).map((s) => (
            <option key={s}>{s}</option>
          ))}
        </datalist>
        <label>
          Asset type
          <select
            value={item.kind}
            onChange={(e) => update("kind", e.target.value)}
          >
            {kinds.map((k) => (
              <option key={k}>{k}</option>
            ))}
          </select>
        </label>
      </div>
      {input("url", "Product link", "https://…")}
      <div className="pair">
        {input("publisher", "Publisher")}
        {input("engine", "Engine / compatibility")}
      </div>
      <label>
        Tags
        <input
          value={tags}
          onChange={(e) => tag(e.target.value)}
          placeholder="Fantasy, Medieval, Modular"
        />
        {a.tagEvidence &&
          !a.automaticTags &&
          tags !== (a.tags?.join(", ") || "") && (
            <small className="tagWarning">
              Saving a custom list pauses automatic tags for this product.
            </small>
          )}
      </label>
      {input("license", "License", "Terms or reference link")}
      <label>
        Notes
        <textarea
          rows={3}
          value={item.notes || ""}
          onChange={(e) => update("notes", e.target.value)}
        />
      </label>
      {!!collections.length && (
        <div className="wrap">
          {collections.map((c) => (
            <button
              className={
                "control " + (item.collections?.includes(c) ? "on" : "")
              }
              key={c}
              type="button"
              onClick={() => update("collections", toggle(item.collections, c))}
            >
              {!item.collections?.includes(c) && <Plus />}
              {c}
            </button>
          ))}
        </div>
      )}
      <div className="actions">
        <button type="button" onClick={cancel}>
          Cancel
        </button>
        <button className="primary">Save asset</button>
      </div>
    </form>
  );
}
export const toggle = (arr: string[] = [], s: string) =>
  arr.includes(s) ? arr.filter((c) => c !== s) : [...arr, s];

export function TagSuggestions({
  asset,
  saving,
  apply,
}: {
  asset: Asset;
  saving: boolean;
  apply: (data: { hiddenSuggestions: string[] | null; tags?: null }) => void;
}) {
  if (asset.automaticTags) {
    return (
      <details className="tagReasons">
        <summary>Custom tags · Review automatic tags</summary>
        <p>This replaces your custom list and restores hidden suggestions.</p>
        <div className="wrap">
          {asset.automaticTags.length
            ? asset.automaticTags.map((tag) => (
                <span key={tag} className="tag">
                  {tag}
                </span>
              ))
            : "No automatic tags available. Your list will be cleared."}
        </div>
        <button
          disabled={saving}
          className="textLink"
          onClick={() => apply({ tags: null, hiddenSuggestions: null })}
        >
          Use automatic tags
        </button>
      </details>
    );
  }
  const suggestions = Object.entries(asset.tagEvidence || {});
  if (!suggestions.length) return null;
  const hidden = asset.hiddenSuggestions || [];
  const count = suggestions.filter(([tag]) => hidden.includes(tag)).length;
  return (
    <details className="tagReasons">
      <summary>
        Automatic tags · {suggestions.length}
        {count > 0 && " · " + count + " hidden"}
      </summary>
      <p>
        Hide a suggestion for this product. New suggestions will still appear.
      </p>
      {suggestions.map(([tag, reason]) => {
        const off = hidden.includes(tag);
        const action = off ? "Restore" : "Hide";
        return (
          <div className="tagReason" key={tag}>
            <div>
              <strong className={off ? "suppressed" : ""}>{tag}</strong>
              <small>{reason}</small>
            </div>
            <button
              disabled={saving}
              className="textLink"
              aria-label={action + " " + tag}
              onClick={() => apply({ hiddenSuggestions: toggle(hidden, tag) })}
            >
              {action}
            </button>
          </div>
        );
      })}
    </details>
  );
}
