import { useState } from "react";
import { ExternalLink, FileUp, LoaderCircle, Search } from "lucide-react";
import { Kind, Modal } from "./components";
import { type Library } from "./model";

type Candidate = {
  id: string;
  name: string;
  publisher: string;
  kind: string;
  existing: boolean;
};
type Preview = {
  token: number;
  pages: number;
  items: Candidate[];
  duplicates: number;
  skipped: number;
};
type Result = { count: number; added: number; covers: number };

export function FabImport({
  call,
  close,
  back,
  loaded,
  view,
}: {
  call: <T>(action: string, p?: unknown) => Promise<T>;
  close: () => void;
  back: () => void;
  loaded: (lib: Library) => void;
  view: () => void;
}) {
  const [preview, setPreview] = useState<Preview | null>(null);
  const [selected, select] = useState(new Set<string>());
  const [query, search] = useState("");
  const [result, setResult] = useState<Result | null>(null);
  const [busy, working] = useState("");
  const [error, report] = useState("");
  const visible =
    preview?.items.filter((a) =>
      [a.name, a.publisher, a.kind]
        .join(" ")
        .toLowerCase()
        .includes(query.toLowerCase().trim()),
    ) || [];
  const updates =
    preview?.items.filter((a) => selected.has(a.id) && a.existing).length || 0;
  function mark(items: Candidate[], on: boolean) {
    const next = new Set(selected);
    for (const a of items)
      if (on) next.add(a.id);
      else next.delete(a.id);
    select(next);
  }
  async function choose() {
    report("");
    working("Reading saved pages");
    try {
      const batch = await call<Preview | null>("fabPreview");
      if (!batch) return;
      setPreview(batch);
      select(new Set(batch.items.map((a) => a.id)));
      search("");
    } catch (e) {
      report(String(e));
    } finally {
      working("");
    }
  }
  async function exit(toMenu = false) {
    if (busy) return;
    if (preview)
      await call("fabCancel", { token: preview.token }).catch(() => {});
    if (toMenu) back();
    else close();
  }
  async function save() {
    if (!preview || !selected.size || busy) return;
    report("");
    working("Importing Fab products");
    try {
      const data = await call<Result>("fabImport", {
        token: preview.token,
        ids: [...selected],
      });
      setResult(data);
      setPreview(null);
      loaded(await call<Library>("load"));
    } catch (e) {
      report(String(e));
    } finally {
      working("");
    }
  }
  return (
    <Modal
      title={
        result
          ? "Fab import complete"
          : preview
            ? "Review Fab products"
            : "Import Fab My Library"
      }
      close={() => exit()}
    >
      {error && (
        <div className="error" role="alert">
          {error}
        </div>
      )}
      {busy && (
        <div className="busy" role="status">
          <LoaderCircle className="spin" />
          {busy}…
        </div>
      )}
      {result ? (
        <>
          <p>
            Saved the selected products. Imports only cover listings captured in
            the saved pages.
          </p>
          <dl>
            {Object.entries({
              "New products": result.added,
              "Updated products": result.count - result.added,
              "Products with cover art": result.covers,
              "Missing cover art": result.count - result.covers,
            }).map(([label, value]) => (
              <div key={label}>
                <dt>{label}</dt>
                <dd>{value}</dd>
              </div>
            ))}
          </dl>
          <div className="actions">
            <button
              onClick={() => {
                setResult(null);
                report("");
              }}
            >
              Import more
            </button>
            <button className="primary" disabled={!!busy} onClick={view}>
              View Fab
            </button>
          </div>
        </>
      ) : preview ? (
        <div className="fabPreview">
          <p>
            <strong>
              {preview.items.length} unique{" "}
              {preview.items.length === 1 ? "product" : "products"}
            </strong>{" "}
            from {preview.pages} saved {preview.pages === 1 ? "page" : "pages"}.
            {!!preview.duplicates && (
              <>
                {" "}
                Merged {preview.duplicates} repeated{" "}
                {preview.duplicates === 1 ? "link" : "links"}.
              </>
            )}
            {!!preview.skipped && (
              <>
                {" "}
                Skipped {preview.skipped} unreadable{" "}
                {preview.skipped === 1 ? "link" : "links"}.
              </>
            )}
          </p>
          <p>
            Check the names and count against My Library. Only checked products
            will be saved. Searching keeps your selection.
          </p>
          <div className="search">
            <Search />
            <input
              aria-label="Search Fab preview"
              placeholder="Search products, sellers, types…"
              value={query}
              onChange={(e) => search(e.target.value)}
            />
          </div>
          <div className="fabTools">
            <span>{visible.length} shown</span>
            <button onClick={() => mark(visible, true)}>Select shown</button>
            <button onClick={() => mark(visible, false)}>Clear shown</button>
          </div>
          <div className="fabList">
            {visible.map((a) => (
              <label key={a.id}>
                <input
                  type="checkbox"
                  aria-label={a.name}
                  checked={selected.has(a.id)}
                  onChange={(e) => mark([a], e.target.checked)}
                />
                <Kind kind={a.kind} />
                <span>
                  <strong title={a.name}>{a.name}</strong>
                  <small>
                    {[a.kind, a.publisher].filter(Boolean).join(" · ")}
                  </small>
                </span>
                <small>{a.existing ? "Update" : "New"}</small>
              </label>
            ))}
            {!visible.length && <p>No products match that search.</p>}
          </div>
          <p aria-live="polite">
            {selected.size - updates} new · {updates}{" "}
            {updates === 1 ? "update" : "updates"} · Your edits stay in place.
          </p>
          <div className="actions">
            <button onClick={() => exit()} disabled={!!busy}>
              Cancel
            </button>
            <button
              className="primary"
              disabled={!!busy || !selected.size}
              onClick={save}
            >
              Import selected ({selected.size})
            </button>
          </div>
        </div>
      ) : (
        <>
          <p>
            Bring your Fab products, store links and available cover art into
            this library. Your Epic sign-in stays in your browser.
          </p>
          <ol className="unitySteps">
            <li>
              <button
                className="textLink"
                onClick={() =>
                  call("url", { url: "https://www.fab.com/library" }).catch(
                    (e) => report(String(e)),
                  )
                }
              >
                Open My Library <ExternalLink />
              </button>{" "}
              and sign in to Fab.
            </li>
            <li>
              Scroll to load the products you want. In Brave or Chrome press{" "}
              <kbd>Ctrl S</kbd> and choose{" "}
              <strong>Webpage, Single File (.mhtml)</strong>.
            </li>
            <li>
              For large libraries, save smaller filtered groups with different
              names. Preview one or more pages together.
            </li>
          </ol>
          <p>
            Only saved tiles can be read. Launcher-only purchases may be absent.
            Keep snapshots private. Repeated imports match by Fab listing ID.
          </p>
          <div className="actions">
            <button onClick={() => exit(true)} disabled={!!busy}>
              Back
            </button>
            <button className="primary" disabled={!!busy} onClick={choose}>
              <FileUp />
              Preview pages
            </button>
          </div>
        </>
      )}
    </Modal>
  );
}
