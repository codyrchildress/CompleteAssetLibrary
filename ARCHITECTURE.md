# Architecture

## Data flow

The React app talks to a single Tauri command in `src-tauri/src/main.rs`. Blocking scanner, database and native dialog work runs off the UI thread. `src-tauri/src/catalog.rs` handles the SQLite schema, image cache and scanner. `src/model.ts` defines the asset shape and pure filter functions. The browser demo is isolated from native state.

## Identity and refresh

- A root is a folder plus its scan mode. The current Windows file key is its lowercase path. Manual records use a UUID with a manual prefix.
- Records retain imported JSON and a missing flag. Edits are stored as a separate JSON overlay. Reads apply a fixed list of editable keys. A partial update merges into the overlay. An explicitly edited field overrides future imports.
- A scan walks supported files without following directory links, gathers metadata and commits one root in a transaction. Existing timestamps survive refresh. Unreachable roots are left alone. Refresh is manual.
- Collection names live in preferences and membership in asset overlays. Renaming or dropping a collection updates memberships and preferences transactionally.
- Cover filenames are derived from source path, size and modified time. The app limits image decoding, creates bounded PNG previews and grants the WebView access to specific preview and playable media paths. It never extracts archives or loads their scripts. Thumbnails can outlive removed records.

## Adding sources

To add another file type, extend the extension mapping and the metadata reader and cover logic in the scanner. Keep the user overlay separate and add a fixture for rescan behavior. For account sources introduce a stable key combining connector name and provider product ID, handle editions separately, and reuse the display shape. A remote source needs a different refresh policy from a directory. Do not infer ownership from product page visibility. Never commit real catalog data, access tokens or personal paths.

## Scaling boundaries

Version 0.1 loads the full metadata list into memory and renders cards incrementally. Large roots can take time on initial thumbnail creation. Future indexing should support cancellation, progress events and paged queries. No continuous watcher, remote sign-in or automatic cross-market deduplication is implemented.
