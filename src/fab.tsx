import { useRef, useState } from "react";
import { FileUp, LoaderCircle, Search, ScanLine } from "lucide-react";
import { Kind, Modal } from "./components";
import { type Library } from "./model";

type Candidate = {
  id: string;
  name: string;
  publisher: string;
  kind: string;
  existing: boolean;
};
type ScanStatus = {
  token: number;
  count: number;
  total: number | null;
  covers: number;
  stage: string;
  artStatus?: string;
};
const scanning: Record<string, string> = {
  waiting: "Waiting for Fab sign-in",
  loading: "Waiting for product tiles",
  scanning: "Scanning My Library",
  checking: "Checking for more products",
};
const stopped: Record<string, string> = {
  stalled: "Fab stopped loading.",
  limit: "The scan reached its product limit.",
  closed: "The Fab window closed.",
  interrupted: "The library page was interrupted.",
  stopped: "You ended the scan early.",
};

type Preview = {
  scan?: ScanStatus;
  token: number;
  pages: number;
  absent?: number;
  items: Candidate[];
  duplicates: number;
  skipped: number;
};
type Result = {
  count: number;
  added: number;
  covers: number;
  recovered?: number;
  absent?: number;
  scan?: ScanStatus;
};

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
  view: (missing?: boolean) => void;
}) {
  const [preview, setPreview] = useState<Preview | null>(null);
  const [selected, select] = useState(new Set<string>());
  const [query, search] = useState("");
  const [result, setResult] = useState<Result | null>(null);
  const [busy, working] = useState("");
  const [error, report] = useState("");
  const [scan, setScan] = useState<ScanStatus | null>(null);
  const request = useRef<"cancel" | "close" | "finish" | null>(null);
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
  function review(batch: Preview) {
    setPreview(batch);
    select(new Set(batch.items.map((a) => a.id)));
    search("");
  }
  async function startScan() {
    report("");
    working("Opening Fab");
    request.current = null;
    let token: number | undefined;
    const canceled = () =>
      request.current === "cancel" || request.current === "close";
    try {
      const initial = await call<ScanStatus>("fabLiveStart");
      token = initial.token;
      setScan(initial);
      working("");
      // Serialize page reads and cancel/finish requests, including a late preview.
      for (;;) {
        await new Promise((resolve) => setTimeout(resolve, 340));
        if (canceled()) {
          await call("fabLiveCancel", { token });
          break;
        }
        const next = await call<ScanStatus | { preview: Preview }>(
          request.current === "finish" ? "fabLiveFinish" : "fabLivePoll",
          { token },
        );
        if ("preview" in next) {
          if (canceled()) await call("fabCancel", { token });
          else review(next.preview);
          break;
        }
        setScan(next);
      }
    } catch (e) {
      if (token !== undefined)
        await call("fabLiveCancel", { token }).catch(() => {});
      if (!canceled()) report(String(e));
    } finally {
      setScan(null);
      working("");
      if (request.current === "close") close();
    }
  }
  async function choose() {
    report("");
    working("Reading saved pages");
    try {
      const batch = await call<Preview | null>("fabPreview");
      if (batch) review(batch);
    } catch (e) {
      report(String(e));
    } finally {
      working("");
    }
  }
  async function exit(toMenu = false) {
    if (scan) {
      request.current = "close";
      return;
    }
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
      setResult({ ...data, absent: preview.absent, scan: preview.scan });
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
            : scan
              ? "Scanning Fab library"
              : "Import Fab library"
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
            Saved the selected products. Other products in your library are
            unchanged.
          </p>
          <dl>
            {Object.entries({
              "New products": result.added,
              "Updated products": result.count - result.added,
              "Products with cover art": result.covers,
              "Missing cover art": result.count - result.covers,
              "Covers restored": result.recovered ?? 0,
              "Previously saved products missing from preview":
                result.absent ?? 0,
            }).map(([label, value]) => (
              <div key={label}>
                <dt>{label}</dt>
                <dd>{value}</dd>
              </div>
            ))}
          </dl>
          {result.scan && <Coverage scan={result.scan} />}
          <div className="actions">
            <button
              onClick={() => {
                setResult(null);
                report("");
              }}
            >
              Import more
            </button>
            {result.count > result.covers && (
              <button onClick={() => view(true)} disabled={!!busy}>
                Missing covers
              </button>
            )}
            <button
              className="primary"
              disabled={!!busy}
              onClick={() => view()}
            >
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
            {preview.scan ? (
              <>· {preview.scan.covers} with cover art.</>
            ) : (
              <>
                from {preview.pages} saved{" "}
                {preview.pages === 1 ? "page" : "pages"}.
              </>
            )}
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
          {preview.scan && <Coverage scan={preview.scan} />}
          {!!preview.absent && (
            <p className="fabWarning">
              {preview.absent} previously saved Fab{" "}
              {preview.absent === 1 ? "product is" : "products are"} absent from
              this preview. These will stay in your library.
            </p>
          )}
          <p>
            Only checked products will be saved. Searching keeps your selection.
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
      ) : scan ? (
        <>
          <div className="fabProgress" role="status">
            <LoaderCircle className="spin" />
            <div>
              <strong>{scanning[scan.stage]}…</strong>
              <span>
                {scan.count} {scan.count === 1 ? "product" : "products"} found ·{" "}
                {scan.covers} covers
                {scan.total !== null && scan.total > scan.count && (
                  <> · {scan.total} reported by Fab</>
                )}
              </span>
              {scan.artStatus && <span>{scan.artStatus}</span>}
            </div>
          </div>
          <p>
            {scan.count
              ? "Leave My Library open while it scrolls. The preview will open automatically. You can also stop early and review the products found so far."
              : "Sign in with Epic if asked and open My Library in the Fab window. Scanning starts when the products appear. Clear any filters to include everything."}
          </p>
          <div className="actions">
            <button
              onClick={() => {
                request.current = "cancel";
              }}
            >
              Cancel scan
            </button>
            <button
              onClick={() =>
                call("fabLiveFocus", { token: scan.token }).catch((e) =>
                  report(String(e)),
                )
              }
            >
              Show Fab
            </button>
            <button
              className="primary"
              disabled={!scan.count}
              onClick={() => {
                request.current = "finish";
              }}
            >
              Review now
            </button>
          </div>
        </>
      ) : (
        <>
          <p>
            Collect products, store links and available cover art from My
            Library. Review the results before saving anything.
          </p>
          <ol className="unitySteps">
            <li>Sign in with Epic in the separate Fab window if asked.</li>
            <li>
              Leave My Library open with filters cleared. The app scrolls and
              loads more products automatically.
            </li>
          </ol>
          <p>
            Fab may remember your sign-in on this computer. Purchases visible
            only in the Epic Games Launcher won’t appear.
          </p>
          <div className="actions">
            <button onClick={() => exit(true)} disabled={!!busy}>
              Back
            </button>
            <button
              title="Choose saved Fab My Library pages (.mhtml)"
              disabled={!!busy}
              onClick={choose}
            >
              <FileUp /> Preview pages
            </button>
            <button className="primary" disabled={!!busy} onClick={startScan}>
              <ScanLine /> Scan Fab library
            </button>
          </div>
        </>
      )}
    </Modal>
  );
}
function Coverage({ scan }: { scan: ScanStatus }) {
  const gap = scan.total === null ? null : scan.total - scan.count;
  return (
    <>
      {scan.stage !== "end" || gap !== 0 ? (
        <p role="alert" className="fabWarning">
          {stopped[scan.stage]}{" "}
          {gap === null
            ? "Fab’s total was unavailable. "
            : gap !== 0 && (
                <>
                  Fab reported {scan.total} products.{" "}
                  {gap > 0
                    ? gap + " missing from this scan. "
                    : "More products were found than reported. "}
                </>
              )}
          The scan may be incomplete.
        </p>
      ) : (
        <p className="fabMatch">
          Matched all {scan.total} results reported by Fab.
        </p>
      )}
      {scan.artStatus && <p>Cover details · {scan.artStatus}</p>}
    </>
  );
}
