import { useState, useRef, useEffect, type ReactNode } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import {
  Box,
  Boxes,
  Mountain,
  UserRound,
  Music2,
  Image,
  Film,
  WandSparkles,
  Package,
  Shapes,
  Wrench,
  Sparkles,
  FileType,
  Folder,
  HardDrive,
  X,
  ChevronDown,
  Check,
  Heart,
  AudioLines,
  FileQuestion,
  Layers3,
  PanelsTopLeft,
  FileBox,
  Blend,
  Tags,
} from "lucide-react";
import { tagKey, tagOptions, type Asset } from "./model";

export function SourceIcon({ source: s }: { source: string }) {
  if (s === "Unity Asset Store")
    return (
      <svg className="brand" viewBox="0 0 24 24" fill="currentColor">
        <path d="M11 0 3 4.5 6 6.3l3.4-2V9L5 11.5l-3.2-2V6L0 7v10l9 5.2v-3.6L5 16.2v-2l6 3.5V24l2-1.1v-5.2l6-3.5v2l-4 2.4v3.6l9-5.2V7l-2-1v3.5l-3 2L14.6 9V4.3l3.4 2 3-1.8L13 0v8.2l-1 .6-1-.6z" />
      </svg>
    );
  if (s === "Fab") return <b className="brand fab">Fab</b>;
  if (s === "KitBash3D") return <b className="brand kit">K</b>;
  if (s === "Sketchfab")
    return (
      <span className="brand sketch">
        <Box size={12} color="white" />
      </span>
    );
  if (s === "Humble Bundle") return <b className="brand humble">H</b>;
  if (s === "CGTrader") return <b className="brand cg">cg</b>;
  return s === "Local files" ? <HardDrive /> : <Layers3 />;
}
export function Kind({ kind }: { kind: string }) {
  const Icon =
    (
      {
        "3D Model": Box,
        Environment: Mountain,
        Character: UserRound,
        Audio: AudioLines,
        Music: Music2,
        UI: PanelsTopLeft,
        Template: FileBox,
        Shader: Blend,
        Image,
        Video: Film,
        Material: Shapes,
        Animation: WandSparkles,
        VFX: Sparkles,
        Package,
        Tool: Wrench,
        Font: FileType,
      } as Record<string, typeof Box>
    )[kind] || Boxes;
  return <Icon />;
}
// A local title card for products whose original thumbnail is unavailable.
// It is display-only, so it never masks missing artwork or prevents a retry.
function FabTitleCard({ asset }: { asset: Asset }) {
  const seed = Number.parseInt((asset.fabId ?? "").slice(0, 6), 16) || 0;
  const hue = [173, 211, 246, 268, 325, 24, 148, 350][seed % 8];
  const words = asset.name.match(/[\p{L}\p{N}]+/gu) || [];
  const letters = (
    words.length > 1
      ? words
          .slice(0, 2)
          .map((w) => Array.from(w)[0])
          .join("")
      : Array.from(words[0] || "Fab")
          .slice(0, 2)
          .join("")
  ).toUpperCase();
  return (
    <div
      className="fabTitleCard"
      aria-hidden="true"
      style={{
        background: `radial-gradient(ellipse at 80% 90%, hsl(${hue} 52% 41%),transparent 63%),linear-gradient(120deg, hsl(${hue + 18} 45% 15%),hsl(${hue} 46% 23%))`,
      }}
    >
      <svg
        viewBox="0 0 320 196"
        preserveAspectRatio="xMidYMid slice"
        fill="none"
        stroke={`hsl(${hue} 80% 79%)`}
        strokeWidth=".95"
      >
        <g transform={`translate(245 110) rotate(${(seed % 130) - 65})`}>
          {Array.from({ length: 24 }, (_, i) => (
            <ellipse
              key={i}
              cx={i * 1.5}
              rx={21 + i * 4.6}
              ry={45 + i * 4.3}
              transform={`rotate(${i * (3 + (seed % 5))})`}
              opacity={0.8 - i * 0.023}
            />
          ))}
        </g>
      </svg>
      <div>
        <b>{letters}</b>
        <span>{asset.publisher || asset.kind}</span>
      </div>
    </div>
  );
}
export function Preview({
  a,
  home,
  detail = false,
}: {
  a: Asset;
  home: string;
  detail?: boolean;
}) {
  const [failed, fail] = useState(false);
  const file = a.cover || a.autoCover;
  if (
    detail &&
    a.path &&
    !a.missing &&
    /^(mp4|webm|mov)$/i.test(a.format || "")
  )
    return <video controls src={convertFileSrc(a.path)} />;
  if (file && !failed && a.accountCover === file && !a.cover) {
    const src = convertFileSrc(home + "\\covers\\" + file);
    return (
      <div className="unityArt">
        <img alt="" loading="lazy" className="blur" src={src} />
        <img
          alt=""
          loading="lazy"
          className="square"
          src={src}
          onError={() => fail(true)}
        />
      </div>
    );
  }
  if (file && !failed)
    return (
      <img
        className="art"
        loading="lazy"
        alt=""
        src={
          file.startsWith("data:")
            ? file
            : convertFileSrc(home + "\\covers\\" + file)
        }
        onError={() => fail(true)}
      />
    );
  if (a.fabId) return <FabTitleCard asset={a} />;
  if (a.tile !== undefined)
    return (
      <div
        className="tile"
        style={{
          backgroundPosition:
            ((a.tile % 4) * 100) / 3 + "% " + Math.floor(a.tile / 4) * 50 + "%",
        }}
      />
    );
  return (
    <div className={"fallback color" + (a.kind.charCodeAt(0) % 5)}>
      {a.missing ? <FileQuestion /> : <Kind kind={a.kind} />}
      <span>{a.format || a.kind}</span>
    </div>
  );
}
export function Star({ a, save }: { a: Asset; save: (a: Asset) => void }) {
  return (
    <button
      className={"heart icon " + (a.star ? "liked" : "")}
      title={a.star ? "Remove from favorites" : "Add to favorites"}
      aria-pressed={!!a.star}
      onClick={() => save({ ...a, star: !a.star })}
    >
      <Heart fill={a.star ? "currentColor" : "none"} />
    </button>
  );
}
function usePopup() {
  const [open, set] = useState(false),
    ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    function close(e: PointerEvent) {
      if (!ref.current?.contains(e.target as Node)) set(false);
    }
    function esc(e: KeyboardEvent) {
      if (e.key === "Escape") {
        e.stopPropagation();
        set(false);
        ref.current?.querySelector("button")?.focus();
      }
    }
    document.addEventListener("pointerdown", close);
    document.addEventListener("keydown", esc);
    return () => {
      document.removeEventListener("pointerdown", close);
      document.removeEventListener("keydown", esc);
    };
  }, [open]);
  return { open, set, ref };
}

export function TagFilter({
  results,
  selected,
  onChange,
}: {
  results: Asset[];
  selected: string[];
  onChange: (tags: string[]) => void;
}) {
  const { open, set, ref } = usePopup();
  const [query, search] = useState("");
  const choices = open
    ? tagOptions(results, selected).filter(({ label }) =>
        tagKey(label).includes(tagKey(query.trim())),
      )
    : [];
  return (
    <div ref={ref} className="select">
      <button
        aria-expanded={open}
        className={"control " + (selected.length ? "on" : "")}
        onClick={() => {
          search("");
          set(!open);
        }}
      >
        <Tags />
        <span>Tags{selected.length ? " · " + selected.length : ""}</span>
        <ChevronDown />
      </button>
      {open && (
        <div className="menu tagMenu">
          <input
            autoFocus
            aria-label="Find tags"
            placeholder="Find tags…"
            value={query}
            onChange={(e) => search(e.target.value)}
          />
          <div className="tagHint">
            Match all selected tags
            {!!selected.length && (
              <button className="clear" onClick={() => onChange([])}>
                Clear tags
              </button>
            )}
          </div>
          <div className="tagChoices">
            {choices.map(({ label, count }) => {
              const key = tagKey(label);
              const active = selected.some((t) => tagKey(t) === key);
              return (
                <label key={key}>
                  <input
                    type="checkbox"
                    checked={active}
                    onChange={() => {
                      onChange(
                        active
                          ? selected.filter((t) => tagKey(t) !== key)
                          : [...selected, label],
                      );
                      search("");
                    }}
                  />
                  <span>{label}</span>
                  <small aria-hidden="true">{count}</small>
                </label>
              );
            })}
            {!choices.length && <p>No matching tags</p>}
          </div>
        </div>
      )}
    </div>
  );
}

export function Select({
  icon,
  label,
  value,
  values,
  onChange,
  sort = false,
}: {
  icon: ReactNode;
  label: string;
  value: string;
  values: string[];
  onChange: (v: string) => void;
  sort?: boolean;
}) {
  const { open, set, ref } = usePopup();
  return (
    <div ref={ref} className={"select " + (sort ? "sort" : "")}>
      <button
        aria-expanded={open}
        className={"control " + (!sort && value ? "on" : "")}
        onClick={() => set(!open)}
      >
        {icon}
        <span>{value || label}</span>
        <ChevronDown size={14} />
      </button>
      {open && (
        <div className="menu">
          {(sort ? values : ["", ...values]).map((v) => (
            <button
              key={v}
              onClick={() => {
                onChange(v);
                set(false);
              }}
            >
              {v || "All " + label.toLowerCase()}
              {value === v && <Check size={15} />}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
export function Modal({
  title,
  close,
  children,
  side = false,
}: {
  title: string;
  close: () => void;
  children: ReactNode;
  side?: boolean;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current!;
    d.showModal();
    return () => d.close();
  }, []);
  return (
    <dialog
      ref={ref}
      className={side ? "side" : ""}
      aria-label={title}
      onCancel={(e) => {
        e.preventDefault();
        close();
      }}
      onClick={(e) => {
        if (e.target === e.currentTarget) close();
      }}
    >
      <div className="body">
        <div className="modalTitle">
          <h2>{title}</h2>
          <button className="icon" onClick={close} title="Close">
            <X />
          </button>
        </div>
        {children}
      </div>
    </dialog>
  );
}
export function FolderIcon({ index }: { index: number }) {
  return (
    <Folder
      style={{
        color: ["#ae8cff", "#64bafb", "#5ccaaa", "#f3b065", "#f68596"][
          index % 5
        ],
      }}
      fill="currentColor"
      strokeWidth={1.3}
    />
  );
}
