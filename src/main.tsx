import { useEffect, useState, useMemo, useRef, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri, convertFileSrc } from "@tauri-apps/api/core";
import {
  LayoutGrid,
  Heart,
  Clock3,
  Plus,
  Search,
  RefreshCw,
  ChevronRight,
  List,
  Box,
  ClipboardList,
  Tags,
  Sparkles,
  ArrowDownWideNarrow,
  HardDrive,
  X,
  FolderPlus,
  Link2,
  ExternalLink,
  FolderOpen,
  Pencil,
  Check,
  Trash2,
  Download,
  LoaderCircle,
  LibraryBig,
  EyeOff,
  FileUp,
  Layers,
  Settings,
  PanelLeft,
} from "lucide-react";
import "@fontsource-variable/inter/index.css";
import "./style.css";
import {
  demo,
  empty,
  sources,
  unique,
  filter,
  sorts,
  initial,
  sizes,
  availability,
  kinds,
  type Filters,
  type Asset,
  type Library,
} from "./model";
import {
  Preview,
  Star,
  SourceIcon,
  Select,
  TagFilter,
  Modal,
  FolderIcon,
  Kind,
} from "./components";
import { FabImport } from "./fab";
import { Editor, TagSuggestions, toggle } from "./editor";

const native = isTauri();
const call = <T,>(action: string, p: unknown = {}) =>
  invoke<T>("library", { action, p });
function getDemo(): Library {
  const saved = localStorage.getItem("demo-v1");
  return saved ? JSON.parse(saved) : demo();
}
function App() {
  const [sample, setSample] = useState(!native);
  const [lib, setLib] = useState<Library>(() => (native ? empty : getDemo()));
  const [busy, working] = useState(native ? "Opening library" : "");
  const [error, problem] = useState("");
  const [msg, notify] = useState("");
  const [f, setF] = useState(initial);
  const [sort, setSort] = useState(native ? sorts[4] : sorts[0]);
  const [list, setList] = useState(localStorage.getItem("view") === "list");
  const [limit, setLimit] = useState(80);
  const [hidden, hide] = useState(window.innerWidth <= 810);
  const [modal, show] = useState("");
  const [applying, setApplying] = useState(false);
  const [chosen, select] = useState("");
  const [name, setName] = useState("");
  const [renaming, rename] = useState("");
  const [remove, confirm] = useState("");
  const [size, resize] = useState(
    Number(localStorage.getItem("cardSize")) || 245,
  );
  const panel = useRef<HTMLDivElement>(null),
    search = useRef<HTMLInputElement>(null);
  const { assets, collections, roots, home } = lib;
  const accountAssets = assets.filter((i) => i.unityAccount);
  const hiddenCount = accountAssets.filter((i) => i.unityHidden).length;
  const [summary, setSummary] = useState<{
    count: number;
    added: number;
    linked: number;
    duplicates: number;
    covers: number;
    pages: number;
  } | null>(null);
  const a = assets.find((a) => a.id === chosen);
  const results = useMemo(() => filter(assets, f, sort), [assets, f, sort]);
  const allSources = useMemo(
    () =>
      unique([
        ...sources.filter((s) => assets.some((a) => a.source === s)),
        ...assets.map((i) => i.source),
      ]),
    [assets],
  );
  const toReview = assets.filter((a) => a.typeBasis === "Needs review").length;
  const untagged = assets.filter((a) => !a.tags?.length).length;
  const heading = f.collection || f.source || f.page;
  const filtered = f.search || f.tags.length > 0 || f.kind || f.status;
  const set = (data: Partial<Filters>) => setF({ ...f, ...data });
  function navigate(data: Partial<Filters> = {}) {
    if (data.page === "Recently added") setSort(sorts[0]);
    setF({ ...initial, ...data });
    close();
  }
  function close() {
    show("");
    select("");
    problem("");
    confirm("");
    rename("");
  }
  function report(e: unknown) {
    problem(String(e));
  }
  useEffect(() => {
    if (native)
      call<Library>("load")
        .then(setLib)
        .catch(report)
        .finally(() => working(""));
  }, []);
  useEffect(() => {
    panel.current?.scrollTo(0, 0);
    setLimit(80);
  }, [f, sort]);
  useEffect(() => {
    if (!msg) return;
    const t = setTimeout(() => notify(""), 4700);
    return () => clearTimeout(t);
  }, [msg]);
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key.toLowerCase() === "k" && !modal) {
        e.preventDefault();
        search.current?.focus();
        search.current?.select();
      }
      if (e.key === "Escape" && !modal) {
        if (f.search) set({ search: "" });
        else problem("");
      }
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });
  function update(data: Library) {
    if (sample) localStorage.setItem("demo-v1", JSON.stringify(data));
    setLib(data);
  }
  async function applyMetadata(id: string, data: Record<string, unknown>) {
    if (sample || applying) return;
    setApplying(true);
    try {
      await call("save", { id, data });
      setLib(await call<Library>("load"));
      problem("");
    } catch (e) {
      report(e);
    } finally {
      setApplying(false);
    }
  }
  async function save(item: Asset, finish = false, confirmType = false) {
    const old = assets.find((x) => x.id === item.id);
    const exists = !!old;
    try {
      const changes = Object.fromEntries(
        Object.entries(item).filter(
          ([k, v]) => !old || old[k as keyof Asset] !== v,
        ),
      );
      if (confirmType) changes.kind = item.kind;
      if (!sample) await call("save", { id: item.id, data: changes });
      if (old?.typeBasis && changes.kind)
        item = { ...item, typeBasis: "Manual" };
      if (!sample && old?.tagEvidence && changes.tags) {
        // The native projection supplies a preview of the full automatic list.
        setLib(await call<Library>("load"));
      } else {
        if (old?.suggestedTags && changes.tags)
          item = { ...item, suggestedTags: [] };
        update({
          ...lib,
          assets: exists
            ? assets.map((x) => (x.id === item.id ? item : x))
            : [item, ...assets],
        });
      }
      if (finish) {
        if (!exists) {
          setSort(sorts[0]);
          navigate();
        }
        select(item.id);
        show("details");
        problem("");
      }
    } catch (e) {
      report(e);
    }
  }
  async function addCollection() {
    const c = name.trim();
    if (!c) return;
    if (collections.some((s) => s.toLowerCase() === c.toLowerCase()))
      return problem("That collection already exists.");
    const data = [...collections, c];
    try {
      if (!sample) await call("collections", { data });
      const changed = a
        ? { ...a, collections: [...(a.collections || []), c] }
        : null;
      if (changed && !sample)
        await call("save", {
          id: changed.id,
          data: { collections: changed.collections },
        });
      update({
        ...lib,
        collections: data,
        assets: changed
          ? assets.map((x) => (x.id === changed.id ? changed : x))
          : assets,
      });
      setName("");
      problem("");
      if (a) show("details");
      else navigate({ collection: c });
    } catch (e) {
      report(e);
    }
  }
  function newCollection() {
    setName("");
    rename("");
    show("collection");
  }
  async function changeCollection(next: string) {
    if (
      next &&
      collections.some(
        (c) => c !== renaming && c.toLowerCase() === next.toLowerCase(),
      )
    )
      return problem("That name is already in use.");
    try {
      const replace = (arr: string[]) =>
        arr.map((c) => (c === renaming ? next : c)).filter(Boolean);
      const data = replace(collections);
      if (!sample)
        await call("change_collection", { id: renaming, next, data });
      update({
        ...lib,
        collections: data,
        assets: assets.map((item) =>
          item.collections?.includes(renaming)
            ? { ...item, collections: replace(item.collections) }
            : item,
        ),
      });
      navigate({ collection: next });
    } catch (e) {
      report(e);
    }
  }
  async function task(action: string, id = "") {
    if (busy) return;
    problem("");
    notify("");
    if (action === "demo") {
      setSort(sorts[0]);
      setLib(getDemo());
      setSample(true);
      navigate();
      return;
    }
    if (sample && action === "remove") {
      update({ ...lib, assets: assets.filter((x) => x.id !== id) });
      close();
      return;
    }
    if (sample && action !== "return")
      return problem(
        "Folder scanning and backups are available in the Windows library.",
      );
    working(
      (
        {
          backup: "Creating backup",
          unityPages: "Reading Unity pages",
          refresh: "Refreshing sources",
          return: "Opening library",
          forget: "Removing source",
          remove: "Removing entry",
        } as Record<string, string>
      )[action] || "Scanning assets",
    );
    try {
      if (action === "backup") {
        const path = await call<string | null>("backup");
        if (path) {
          close();
          notify("Backup saved to " + path);
        }
        return;
      }
      const result =
        action === "return" ? true : await call<any>(action, { id });
      if (
        !result &&
        ["unity", "customUnity", "folder", "unityPages"].includes(action)
      )
        return;
      const next = await call<Library>("load");
      setLib(next);
      setSample(false);
      if (action === "unityPages") {
        setSummary(result);
        navigate({ page: "Unity account" });
        show("importReport");
      } else if (action === "refresh") {
        const errors = result
          .filter((r: any) => r.error)
          .map((r: any) => r.error);
        const n = result.reduce((s: number, r: any) => s + (r.skipped || 0), 0);
        if (errors.length) problem(errors.join(" • "));
        else
          notify(
            "Sources refreshed · " +
              next.assets.length +
              " assets" +
              (n ? " · " + n + " skipped" : ""),
          );
      } else {
        navigate();
        if (result?.count !== undefined)
          notify(
            result.count +
              " assets found" +
              (result.skipped ? " · " + result.skipped + " skipped" : ""),
          );
      }
    } catch (e) {
      report(e);
    } finally {
      working("");
    }
  }
  function link(url: string) {
    if (!/^https?:\/\//i.test(url)) return problem("Invalid web link");
    if (native) call("url", { url }).catch(report);
    else window.open(url, "_blank", "noopener,noreferrer");
  }
  async function pick() {
    try {
      if (!sample) return await call<string | null>("cover");
      return await new Promise<string | null>((resolve, reject) => {
        const el = document.createElement("input");
        el.type = "file";
        el.accept = "image/png,image/jpeg,image/webp";
        el.oncancel = () => resolve(null);
        el.onchange = () => {
          const file = el.files?.[0];
          if (!file) return resolve(null);
          if (file.size > 1000000)
            return reject("Try a cover below 1 MB for the demo.");
          const reader = new FileReader();
          reader.onload = () => resolve(String(reader.result));
          reader.onerror = () => reject("Could not read image");
          reader.readAsDataURL(file);
        };
        el.click();
      });
    } catch (e) {
      report(e);
      return null;
    }
  }
  function nav(
    text: string,
    icon: ReactNode,
    count: number,
    data: Partial<Filters>,
  ) {
    return (
      <button
        key={text}
        className={
          "nav " +
          (f.source === (data.source || "") &&
          f.collection === (data.collection || "") &&
          f.page === (data.page || initial.page)
            ? "active"
            : "")
        }
        onClick={() => navigate(data)}
      >
        {icon}
        <span>{text}</span>
        <small>{count}</small>
      </button>
    );
  }
  function option(
    icon: ReactNode,
    title: string,
    desc: string,
    onClick: () => void,
  ) {
    return (
      <button className="option" onClick={onClick}>
        {icon}
        <div>
          <strong>{title}</strong>
          <p>{desc}</p>
        </div>
        <ChevronRight />
      </button>
    );
  }
  const message = (
    <>
      {error && (
        <div className="error" role="alert">
          {error}
          <button className="icon" title="Dismiss" onClick={() => problem("")}>
            <X />
          </button>
        </div>
      )}
      {busy && (
        <div className="busy" role="status">
          <LoaderCircle className="spin" />
          {busy}…
        </div>
      )}
    </>
  );
  const isNew = modal === "manual";
  return (
    <div className={"app " + (hidden ? "collapsed" : "")}>
      <aside>
        <div className="logo">
          <img src="/mark.svg" alt="" />
          Asset Library
        </div>
        <div className="navigation">
          <h3>Library</h3>
          {nav("All assets", <LayoutGrid />, assets.length, {})}
          {nav("Favorites", <Heart />, assets.filter((a) => a.star).length, {
            page: "Favorites",
          })}
          {nav(
            "Recently added",
            <Clock3 />,
            assets.filter((a) => a.added >= Date.now() - 30 * 86400000).length,
            { page: "Recently added" },
          )}
          {(toReview > 0 || f.page === "Needs review") &&
            nav("Needs review", <ClipboardList />, toReview, {
              page: "Needs review",
            })}
          {(untagged > 0 || f.page === "Untagged") &&
            nav("Untagged", <Tags />, untagged, { page: "Untagged" })}
          <h3>
            Sources
            <button
              className="icon"
              title="Add source"
              onClick={() => show("add")}
            >
              <Plus />
            </button>
          </h3>
          {allSources.map((s) =>
            nav(
              s,
              <SourceIcon source={s} />,
              assets.filter((a) => a.source === s).length,
              { source: s },
            ),
          )}
          {!!accountAssets.length &&
            nav("Unity account", <LibraryBig />, accountAssets.length, {
              page: "Unity account",
            })}
          {!!hiddenCount &&
            nav("Hidden in Unity", <EyeOff />, hiddenCount, {
              page: "Hidden in Unity",
            })}
          {!allSources.length && (
            <button className="nav" onClick={() => show("add")}>
              <FolderPlus />
              Add a source
            </button>
          )}
          {!sample && assets.length > 0 && (
            <>
              <h3>Types</h3>
              {unique(assets.map((i) => i.kind))
                .sort()
                .map((k) => (
                  <button
                    key={k}
                    className={"nav " + (f.kind === k ? "active" : "")}
                    onClick={() => set({ kind: f.kind === k ? "" : k })}
                  >
                    <Kind kind={k} />
                    <span>{k}</span>
                    <small>{assets.filter((i) => i.kind === k).length}</small>
                  </button>
                ))}
            </>
          )}
          <h3>
            Collections
            <button
              className="icon"
              title="New collection"
              onClick={newCollection}
            >
              <Plus />
            </button>
          </h3>
          {collections.map((c, i) =>
            nav(
              c,
              <FolderIcon index={i} />,
              assets.filter((a) => a.collections?.includes(c)).length,
              { collection: c },
            ),
          )}
          {!collections.length && (
            <button className="nav" onClick={newCollection}>
              <FolderPlus />
              New collection
            </button>
          )}
        </div>
        <div className="bottom">
          {sample && (
            <button
              className="demo"
              onClick={() => (native ? task("return") : show("settings"))}
            >
              <Layers />
              {native ? "Exit demo" : "Demo library"}
              <ChevronRight />
            </button>
          )}
          <button className="nav" onClick={() => show("settings")}>
            <Settings />
            Settings
          </button>
        </div>
      </aside>
      <main>
        <header>
          <button
            className="icon collapse"
            title="Toggle sidebar"
            onClick={() => hide(!hidden)}
          >
            <PanelLeft />
          </button>
          <div className="search">
            <Search />
            <input
              ref={search}
              aria-label="Search assets"
              placeholder="Search assets, tags, publishers..."
              value={f.search}
              onChange={(e) => set({ search: e.target.value })}
            />
            {f.search ? (
              <button
                className="icon"
                title="Clear search"
                onClick={() => set({ search: "" })}
              >
                <X />
              </button>
            ) : (
              <kbd>Ctrl K</kbd>
            )}
          </div>
          <div className="space" />
          {!sample && (
            <button
              className="icon"
              disabled={!!busy}
              title="Refresh sources"
              onClick={() => (roots.length ? task("refresh") : show("add"))}
            >
              <RefreshCw className={busy ? "spin" : ""} />
            </button>
          )}
          <button
            className="primary"
            disabled={!!busy}
            onClick={() => show("add")}
          >
            <Plus />
            Add assets
          </button>
        </header>
        <div className="heading">
          <h1>{heading}</h1>
          <span className="count">{results.length}</span>
          {f.collection && (
            <button
              className="icon"
              title="Manage collection"
              onClick={() => {
                rename(f.collection);
                setName(f.collection);
                show("collection");
              }}
            >
              <Pencil />
            </button>
          )}
          <div className="space" />
          {!list && (
            <input
              title="Thumbnail size"
              aria-label="Thumbnail size"
              className="range"
              type="range"
              min="185"
              max="395"
              step="5"
              value={size}
              onChange={(e) => {
                resize(+e.target.value);
                localStorage.setItem("cardSize", e.target.value);
              }}
            />
          )}
          <div className="switch">
            {[false, true].map((v) => (
              <button
                className={"icon " + (v === list ? "on" : "")}
                key={String(v)}
                aria-pressed={v === list}
                title={v ? "List view" : "Grid view"}
                onClick={() => {
                  setList(v);
                  localStorage.setItem("view", v ? "list" : "grid");
                }}
              >
                {v ? <List /> : <LayoutGrid />}
              </button>
            ))}
          </div>
        </div>
        <div className="filters">
          <Select
            icon={<Box />}
            label="Asset types"
            values={unique(assets.map((a) => a.kind)).sort()}
            value={f.kind}
            onChange={(kind) => set({ kind })}
          />
          {f.page !== "Untagged" && (
            <TagFilter
              results={results}
              selected={f.tags}
              onChange={(tags) => set({ tags })}
            />
          )}
          <Select
            icon={<HardDrive />}
            label="Availability"
            values={["On disk", "Catalog only", "Missing", "No cover art"]}
            value={f.status}
            onChange={(status) => set({ status })}
          />
          {filtered && (
            <button
              className="clear"
              onClick={() =>
                set({ kind: "", tags: [], search: "", status: "" })
              }
            >
              Clear
            </button>
          )}
          <div className="space" />
          <Select
            sort
            icon={<ArrowDownWideNarrow />}
            label="Sort"
            values={sorts}
            value={sort}
            onChange={setSort}
          />
        </div>
        {!!f.tags.length && (
          <div className="activeTags">
            {f.tags.map((tag) => (
              <button
                key={tag}
                className="tag"
                aria-label={"Remove tag " + tag}
                onClick={() => set({ tags: toggle(f.tags, tag) })}
              >
                {tag}
                <X />
              </button>
            ))}
          </div>
        )}
        {f.page === "Needs review" && toReview > 0 && (
          <div className="reviewHint">
            Open a package to assign its type. You can also confirm Package for
            a mixed pack.
          </div>
        )}
        <div
          ref={panel}
          className="panel"
          onScroll={(e) => {
            const p = e.currentTarget;
            if (
              p.scrollHeight - p.scrollTop - p.clientHeight < 500 &&
              limit < results.length
            )
              setLimit(limit + 80);
          }}
        >
          <div
            className={list ? "rows" : "grid"}
            style={
              list
                ? {}
                : {
                    gridTemplateColumns:
                      "repeat(auto-fill, minmax(min(100%, " +
                      size +
                      "px), 1fr))",
                  }
            }
          >
            {results.slice(0, limit).map((i) => (
              <article key={i.id}>
                <button
                  className="asset"
                  onClick={() => {
                    select(i.id);
                    show("details");
                  }}
                >
                  <div className="thumb">
                    <Preview a={i} key={i.cover || i.autoCover} home={home} />
                    {i.missing && <small className="missing">Missing</small>}
                  </div>
                  <div className="summary">
                    <strong title={i.name}>{i.name}</strong>
                    <div className="meta">
                      <SourceIcon source={i.source} />
                      <span title={i.source}>
                        {i.source === "Unity Asset Store" ? (
                          <>
                            Unity
                            <span className="storeSuffix"> Asset Store</span>
                          </>
                        ) : (
                          i.source
                        )}
                      </span>
                      <i /> <span>{i.kind}</span>
                    </div>
                  </div>
                  {list && (
                    <>
                      <span className="publisher">{i.publisher}</span>
                      <span className="fileSize">
                        {i.bytes !== undefined
                          ? sizes(i.bytes)
                          : availability(i)}
                      </span>
                    </>
                  )}
                </button>
                <Star a={i} save={save} />
              </article>
            ))}
          </div>
          {results.length > limit && (
            <button
              className="control more"
              onClick={() => setLimit(limit + 80)}
            >
              Show more
            </button>
          )}
          {!busy && !results.length && (
            <div className="empty">
              <LibraryBig />
              <h2>
                {!assets.length
                  ? "Start your asset library"
                  : f.page === "Untagged" && !untagged
                    ? "Every asset has tags"
                    : f.page === "Needs review" && !toReview
                      ? "Review complete"
                      : f.collection && !filtered
                        ? "This collection is empty"
                        : "No matching assets"}
              </h2>
              <p>
                {!assets.length
                  ? "Index a folder, scan Unity’s cache, or add a product link."
                  : f.page === "Needs review" && !toReview
                    ? "Every imported product has a type."
                    : f.collection && !filtered
                      ? "Open an asset and select this collection to add it."
                      : "Try different filters or browse all assets."}
              </p>
              {!assets.length ? (
                <div className="wrap">
                  <button
                    className="primary"
                    disabled={!!busy}
                    onClick={() => show("add")}
                  >
                    <Plus />
                    Add assets
                  </button>
                  <button className="control" onClick={() => task("demo")}>
                    Explore demo
                  </button>
                </div>
              ) : (
                <button className="control" onClick={() => navigate()}>
                  View all assets
                </button>
              )}
            </div>
          )}
        </div>
      </main>
      {!modal && message}
      {msg && !modal && (
        <div className="toast" role="status">
          <Check />
          {msg}
        </div>
      )}

      {modal === "fab" && (
        <FabImport
          call={call}
          loaded={setLib}
          back={() => show("add")}
          close={close}
          view={(missing = false) =>
            navigate({ source: "Fab", status: missing ? "No cover art" : "" })
          }
        />
      )}
      {modal && modal !== "fab" && (
        <Modal
          side={modal === "details"}
          title={
            (
              {
                add: "Add assets",
                unityPages: "Import Unity My Assets",
                importReport: "Unity import complete",
                details: "Asset details",
                edit: "Edit asset",
                manual: "New asset",
                settings: "Library settings",
                collection: renaming ? "Manage collection" : "New collection",
                drop: "Remove collection?",
                delete: "Remove from library?",
              } as Record<string, string>
            )[modal]
          }
          close={close}
        >
          {message}
          {modal === "unityPages" && (
            <>
              <p>
                Import your account library without downloading any packages.
                Your sign-in stays in your browser.
              </p>
              <ol className="unitySteps">
                <li>
                  <button
                    className="textLink"
                    onClick={() =>
                      link("https://assetstore.unity.com/account/assets")
                    }
                  >
                    Open My Assets <ExternalLink size={14} />
                  </button>{" "}
                  and set View Results to 100.
                </li>
                <li>
                  Let the thumbnails load, then press <kbd>Ctrl S</kbd>. Save
                  each page as <strong>Webpage, Single File (.mhtml)</strong>{" "}
                  under a different name.
                </li>
                <li>
                  Repeat for <strong>Hidden Assets</strong> if needed. Select
                  the saved pages together below.
                </li>
              </ol>
              <p>
                Existing products are matched by Unity ID. Your edits and
                downloads stay in place. Imports are additive. Store these pages
                privately because they may include account details.
              </p>
              <div className="actions">
                <button onClick={() => show("add")}>Back</button>
                <button
                  className="primary"
                  disabled={!!busy}
                  onClick={() => task("unityPages")}
                >
                  <FileUp />
                  Select pages
                </button>
              </div>
            </>
          )}
          {modal === "importReport" && summary && (
            <>
              <p>
                Read {summary.pages} saved pages. Compare the counts with Unity
                before discarding the exports.
              </p>
              <dl>
                {Object.entries({
                  "Unique products": summary.count,
                  "New cards": summary.added,
                  "Matched to local files": summary.linked,
                  "Product thumbnails": summary.covers,
                  "Repeated rows": summary.duplicates,
                  "Account total": accountAssets.length,
                  "Hidden in Unity": hiddenCount,
                }).map(([k, n]) => (
                  <div key={k}>
                    <dt>{k}</dt>
                    <dd>{n}</dd>
                  </div>
                ))}
              </dl>
              <div className="actions">
                <button onClick={() => show("unityPages")}>Import more</button>
                <button className="primary" onClick={close}>
                  View assets
                </button>
              </div>
            </>
          )}
          {modal === "add" && (
            <>
              {sample ? (
                <p>
                  {native
                    ? "Exit the demo to scan folders or add to your personal library."
                    : "Browser demo · Changes stay in this browser. Use the desktop app for Unity and local folders."}
                </p>
              ) : (
                <>
                  {option(
                    <SourceIcon source="Unity Asset Store" />,
                    "Unity account",
                    "Import saved My Assets pages, including undownloaded purchases.",
                    () => show("unityPages"),
                  )}
                  {option(
                    <SourceIcon source="Fab" />,
                    "Fab library",
                    "Scan My Library automatically and review products before importing.",
                    () => show("fab"),
                  )}
                  {option(
                    <HardDrive />,
                    "Unity download cache",
                    "Index downloaded packages in the default Unity cache.",
                    () => task("unity"),
                  )}
                  <button
                    className="textLink"
                    onClick={() => task("customUnity")}
                  >
                    Choose a custom Unity cache…
                  </button>
                  {option(
                    <FolderPlus />,
                    "Local folder",
                    "Scan models, images, audio, videos and more in a folder and its subfolders.",
                    () => task("folder"),
                  )}
                </>
              )}
              {option(
                <Link2 />,
                sample ? "Add demo entry" : "Manual entry",
                "Record a store link, tags and cover from any source.",
                () => show("manual"),
              )}
              {native && sample && (
                <button className="control" onClick={() => task("return")}>
                  Return to my library
                </button>
              )}
            </>
          )}
          {modal === "settings" && (
            <>
              <p>
                {sample
                  ? "Demo entries are separate from your personal catalog."
                  : "Your catalog and preview images are stored locally."}
              </p>
              {!sample && (
                <>
                  <code>{home}</code>
                  <h4>Unity account</h4>
                  <p>
                    {accountAssets.length} products · {hiddenCount} hidden in
                    Unity
                  </p>
                  <button
                    className="textLink"
                    onClick={() => show("unityPages")}
                  >
                    Update from saved pages…
                  </button>
                  <h4>Fab library</h4>
                  <p>
                    {assets.filter((a) => a.fabId).length} imported products
                  </p>
                  <button className="textLink" onClick={() => show("fab")}>
                    Scan or update Fab library…
                  </button>
                  <h4>Indexed folders</h4>
                  {!roots.length && <p>No folders connected.</p>}
                  {roots.map(([r, u]) => (
                    <div key={r} className="root">
                      <div>
                        <strong>
                          {u ? "Unity Asset Store" : "Local folder"}
                        </strong>
                        <code>{r.replaceAll("/", "\\")}</code>
                      </div>
                      <button
                        className="icon"
                        title="Remove source"
                        onClick={() => {
                          confirm(r);
                          show("delete");
                        }}
                      >
                        <Trash2 />
                      </button>
                    </div>
                  ))}
                  {option(
                    <Download />,
                    "Back up library",
                    "Save a copy of the database, covers and a JSON asset list.",
                    () => task("backup"),
                  )}
                </>
              )}
              {native &&
                option(
                  <Layers />,
                  sample ? "Return to my library" : "Explore demo library",
                  sample
                    ? "Use your local catalog."
                    : "Browse twelve fictional examples separately.",
                  () => task(sample ? "return" : "demo"),
                )}
              <h4>Display</h4>
              <button
                className="control"
                onClick={() => {
                  resize(245);
                  localStorage.setItem("cardSize", "245");
                  setList(false);
                  localStorage.setItem("view", "grid");
                }}
              >
                Reset grid size and view
              </button>
              <p className="version">Complete Asset Library · v0.7.0</p>
            </>
          )}
          {modal === "delete" && (
            <>
              <p>
                {remove
                  ? "Remove this folder’s catalog entries and their edits?"
                  : "Remove this manual entry and its edits?"}{" "}
                Original files will stay in place.
              </p>
              <code>{remove || a?.name}</code>
              <div className="actions">
                <button onClick={close}>Cancel</button>
                <button
                  className="danger control"
                  onClick={() =>
                    task(remove ? "forget" : "remove", remove || chosen)
                  }
                >
                  Remove
                </button>
              </div>
            </>
          )}
          {modal === "drop" && (
            <>
              <p>
                Remove “{renaming}” from your collections? All assets will stay
                in the library.
              </p>
              <div className="actions">
                <button onClick={close}>Cancel</button>
                <button
                  className="control danger"
                  onClick={() => changeCollection("")}
                >
                  Remove collection
                </button>
              </div>
            </>
          )}
          {modal === "collection" && (
            <form
              onSubmit={(e) => {
                e.preventDefault();
                if (renaming) changeCollection(name.trim());
                else addCollection();
              }}
            >
              <label>
                Collection name
                <input
                  autoFocus
                  required
                  maxLength={80}
                  value={name}
                  placeholder="e.g. Fantasy RPG"
                  onChange={(e) => setName(e.target.value)}
                />
              </label>
              <div className="actions">
                {renaming && (
                  <button
                    className="danger"
                    type="button"
                    onClick={() => show("drop")}
                  >
                    Remove collection
                  </button>
                )}
                <button
                  type="button"
                  onClick={() => (a ? show("details") : close())}
                >
                  Cancel
                </button>
                <button className="primary" disabled={!name.trim()}>
                  {renaming
                    ? "Save changes"
                    : a
                      ? "Create and add asset"
                      : "Create collection"}
                </button>
              </div>
            </form>
          )}
          {(isNew || modal === "edit") && (
            <Editor
              a={
                a || {
                  id: "manual:" + crypto.randomUUID(),
                  manual: true,
                  added: Date.now(),
                  name: "",
                  kind: "3D Model",
                  source: "",
                  collections: f.collection ? [f.collection] : [],
                }
              }
              home={home}
              save={(item) => save(item, true)}
              allSources={allSources}
              collections={collections}
              pick={pick}
              cancel={() => (a ? show("details") : close())}
            />
          )}
          {modal === "details" && a && (
            <>
              <div className="hero">
                <Preview
                  key={a.cover || a.autoCover}
                  detail
                  a={a}
                  home={home}
                />
              </div>
              {a.path &&
                !a.missing &&
                /^(mp3|wav|ogg|flac|m4a|opus)$/i.test(a.format || "") && (
                  <audio controls src={convertFileSrc(a.path)} />
                )}
              <div className="title">
                <h2>{a.name}</h2>
                <Star a={a} save={save} />
              </div>
              <div className="meta">
                <SourceIcon source={a.source} />
                {a.source}
                <i />
                {a.kind}
              </div>
              <div className="wrap buttons">
                {!sample &&
                a.fabId &&
                a.url === "https://www.fab.com/library/assets/" + a.fabId ? (
                  <button
                    className="primary"
                    onClick={() =>
                      call("fabProduct", { id: a.fabId }).catch(report)
                    }
                  >
                    <ExternalLink /> Open in My Library
                  </button>
                ) : (
                  a.url && (
                    <button className="primary" onClick={() => link(a.url!)}>
                      <ExternalLink />
                      Open listing
                    </button>
                  )
                )}
                {a.path && !a.missing && (
                  <button
                    className="control"
                    onClick={() => call("show", { id: a.id }).catch(report)}
                  >
                    <FolderOpen />
                    Show file
                  </button>
                )}
                <button className="control" onClick={() => show("edit")}>
                  <Pencil />
                  Edit
                </button>
              </div>
              {a.fabId && !a.cover && !a.autoCover && (
                <p>
                  No Fab artwork was available. Use Edit to choose your own
                  cover.
                </p>
              )}
              {a.typeBasis === "Needs review" && (
                <form
                  className="reviewType"
                  onSubmit={(e) => {
                    e.preventDefault();
                    const kind = String(
                      new FormData(e.currentTarget).get("kind"),
                    );
                    save({ ...a, kind }, false, true);
                  }}
                >
                  <label>
                    Asset type
                    <select name="kind" defaultValue={a.kind}>
                      {kinds.map((k) => (
                        <option key={k}>{k}</option>
                      ))}
                    </select>
                  </label>
                  <button className="primary">Set type</button>
                </form>
              )}
              {a.typeBasis === "Manual" &&
                (a.productId || a.fabId) &&
                !sample && (
                  <button
                    className="textLink"
                    disabled={applying}
                    onClick={() => applyMetadata(a.id, { kind: null })}
                  >
                    Use automatic type
                  </button>
                )}
              <dl>
                {Object.entries({
                  "Type source": a.typeBasis,
                  Publisher: a.publisher,
                  Availability: availability(a),
                  Format: a.format,
                  "File size": a.bytes !== undefined ? sizes(a.bytes) : "",
                  "Unity library": a.unityAccount
                    ? a.unityHidden
                      ? "Hidden in Unity"
                      : "My Assets"
                    : "",
                  "Product ID": a.productId,
                  "Fab listing ID": a.fabId,
                  "Purchase date": a.purchaseDate,
                  "Store version": a.storeVersion,
                  "Local version": a.version,
                  Engine: a.engine,
                  License: a.license || "Unverified",
                }).map(([k, v]) =>
                  v ? (
                    <div key={k}>
                      <dt>{k}</dt>
                      <dd>{v}</dd>
                    </div>
                  ) : null,
                )}
              </dl>
              {a.path && <code>{a.path.replaceAll("/", "\\")}</code>}
              {a.notes && <p className="notes">{a.notes}</p>}
              {!!a.tags?.length && (
                <>
                  <h4>Tags</h4>
                  <div className="wrap">
                    {a.tags.map((t) => (
                      <button
                        key={t}
                        className="tag"
                        onClick={() => navigate({ tags: [t] })}
                        title={
                          a.suggestedTags?.includes(t)
                            ? a.tagEvidence?.[t] ||
                              (a.fabId
                                ? "Suggested from Fab metadata"
                                : "Suggested from Unity metadata")
                            : "Filter by this tag"
                        }
                      >
                        {a.suggestedTags?.includes(t) && (
                          <Sparkles aria-label="Suggested tag" />
                        )}
                        {t}
                      </button>
                    ))}
                  </div>
                </>
              )}
              {!sample && (
                <TagSuggestions
                  key={a.id}
                  asset={a}
                  saving={applying}
                  apply={(data) => applyMetadata(a.id, data)}
                />
              )}
              <h4>Collections</h4>
              {collections.map((c, i) => (
                <button
                  className="nav"
                  key={c}
                  aria-pressed={a.collections?.includes(c) || false}
                  onClick={() =>
                    save({ ...a, collections: toggle(a.collections, c) })
                  }
                >
                  <FolderIcon index={i} />
                  <span>{c}</span>
                  {a.collections?.includes(c) ? (
                    <Check color="#b49afa" />
                  ) : (
                    <Plus />
                  )}
                </button>
              ))}
              <button className="nav" onClick={newCollection}>
                <FolderPlus />
                New collection
              </button>
              {a.manual && (
                <button className="danger nav" onClick={() => show("delete")}>
                  <Trash2 />
                  Remove from library
                </button>
              )}
            </>
          )}
        </Modal>
      )}
    </div>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
