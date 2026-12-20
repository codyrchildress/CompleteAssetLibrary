# Architecture

## Data flow

The React app talks to a single Tauri command in `src-tauri/src/main.rs`. Blocking scanner, database and native dialog work runs off the UI thread. `src-tauri/src/catalog.rs` handles the SQLite schema, image cache and scanner. `src/model.ts` defines the asset shape and pure filter functions. The browser demo is isolated from native state.

## Identity and refresh

- A root is a folder plus its scan mode. The current Windows file key is its lowercase path. Manual records use a UUID with a manual prefix.
- Records retain imported JSON and a missing flag. Edits are stored as a separate JSON overlay. Reads apply a fixed list of editable keys. A partial update merges into the overlay. An explicitly edited field overrides future imports.
- A scan walks supported files without following directory links, gathers metadata and commits one root in a transaction. Existing timestamps survive refresh. Unreachable roots are left alone. Refresh is manual.
- Collection names live in preferences and membership in asset overlays. Renaming or dropping a collection updates memberships and preferences transactionally.
- Cover filenames are derived from source path, size and modified time. The app limits image decoding, creates bounded PNG previews and grants the WebView access to specific preview and playable media paths. It never extracts archives or loads their scripts. Thumbnails can outlive removed records.

## Unity account snapshots

The Unity module parses the saved My Assets HTML from a local multipart archive. It does not execute page code or load remote URLs. Artwork is matched to embedded Unity key images, decoded under size limits and written to the local cover cache. The database transaction starts after all pages parse successfully. Parsing can leave unreferenced thumbnails if a later page fails.

Each product has a rootless record keyed by `unity:<product ID>`. The catalog projects matching local package metadata onto this record, preferring a present file and then sorting by path. Scanned rows remain independent so refresh and source removal keep working. The first matching local edit overlay seeds a new account card. Later account edits persist independently. Multiple local copies appear as a single card. Local-only assets are unaffected.

The offline example accepts an explicit catalog directory followed by one or more archive paths. Use a temporary database for tests. Never use private exports as committed fixtures.

## Fab library scan and snapshots

`src-tauri/src/fab/live.rs` opens a dedicated WebView2 profile for Fab and Epic. Only the main app window can invoke the library command. Navigation is restricted to HTTPS Fab and Epic Games hosts. For each sequential UI poll the worker checks the library URL and evaluates the fixed `src-tauri/src/fab_scan.js` reader, which independently checks the origin and path. It collects rendered product tiles before scrolling, advances recognized pagination controls, and collects anonymous card art from allowed Fab and Epic media hosts. It tries responsive sources, lazy-loaded images, posters and inline backgrounds, with bounded retries and a fresh request for unsigned previews after a failed load. It does not read login fields or cookies. The separate browser profile may retain cookies and browsing data.

Both import paths accept only UUID product links under `/listings/` and `/library/assets/` on Fab. The reader sends the ID and a library-only flag. Native state validates each UUID, rebuilds a canonical link using the correct route and merges by ID across page changes. No schema change is required. Each step carries at most 100 listings and 12 JPEG previews. The session limits are 100,000 products and approximately 192 MiB of covers. A quiet bottom for 12 seconds ends the scan. Interrupted or stalled scans with products can still be reviewed. The scanner checks the live results announcement outside the product grid and exact category counts if available. A rounded All products badge is never treated as an exact count. The highest reported value is advisory because the live announcement tracks results as they load. The preview compares the scanned IDs with saved Fab IDs before selection. Products absent from this preview are counted separately from the difference between scanned and reported totals. Neither a settled page nor a matching count proves ownership or completeness. The separate library-only detail view builds its URL from a validated UUID, shares the Fab session, and never runs the scanner. When no art is available the app renders a deterministic title card without creating a fake thumbnail file. Cancellation releases the in-memory batch. Finishing passes the batch to the shared Fab preview.

`src-tauri/src/fab.rs` reads the main HTML part of MHTML snapshots saved from the Fab library. It checks the origin and route, resolves listing links, validates UUIDs and builds canonical HTTPS links. It looks for the seller and artwork within one listing at a time. Only embedded image parts are read. The offline reader never runs page scripts or requests remote images.

The native bridge holds one pending batch in memory and gives the UI a preview token and a list of candidates. The user selects from those IDs. A mismatched token or unknown ID fails before writing. Cancel drops the batch. Confirm decodes supported covers with the same bounds as Unity and upserts the selected records in one transaction. As with Unity, a failed transaction can leave unreferenced image files. A cover restored on an existing product is counted separately from artwork on new products. The rootless key `fab:<UUID>` and `fabId` field keep these cards separate from Unity package joins, manually entered records and ordinary files. An update preserves the original date, earlier art and seller when missing, and the entire edit overlay.

For a read-only diagnostic, run `cargo run --release --example fab_preview -- PAGE.mhtml` from the Rust project. The example uses an in-memory catalog and prints aggregate counts. The saved page is a user-supplied snapshot. It cannot prove account ownership or completeness.

## Classification

`src-tauri/src/catalog/classify.rs` runs when reading Unity and Fab products, after combining file and account metadata and before applying the edit overlay. The initial type uses the same label table as new account imports. A specific package category takes precedence. For generic packages, ordered title rules match whole words, so audio can take precedence over the environment a sound pack depicts. The UI shows the source or a review prompt. For generic products with no title match, a publisher and series or subject can supply a type. Match each imported field independently so a title and a store label cannot form a phrase across fields. The classifier records one normalized match per suggested tag in `tagEvidence`. The displayed `tags` array combines imported labels with visible `suggestedTags`.

The existing SQLite edit overlay stores optional `hiddenSuggestions`. Apply it only to the current inferred labels, keeping the evidence available for restoring hidden suggestions. If a store later supplies the same label, the imported value wins. An explicit `tags` array, even an empty one, replaces the full list. The UI receives the original combined list as `automaticTags` for preview. Resetting tags removes both overlay keys with a JSON merge patch containing null values. A null `kind` resets only the type. Editing another field leaves the tag list untouched.

No schema migration or record rewrite is required. The UI reloads the native catalog after changes to these overrides. SQLite retains raw records and edits, and the JSON export contains the projected metadata.

For local checks run `cargo run --release --example category_audit -- PATH_TO_DATABASE` from the Rust project. It reads the specified database in read-only mode and prints aggregate type counts. An optional second argument creates a new file containing private card data. Keep that output outside the repository.

## Adding sources

To add another file type, extend the extension mapping and the metadata reader and cover logic in the scanner. Keep the user overlay separate and add a fixture for rescan behavior. For account sources introduce a stable key combining connector name and provider product ID, handle editions separately, and reuse the display shape. A remote source needs a different refresh policy from a directory. Do not infer ownership from product page visibility. Never commit real catalog data, access tokens or personal paths.

## Scaling boundaries

The app loads the full metadata list into memory and renders cards incrementally. Large roots can take time on initial thumbnail creation. Future indexing should support cancellation, progress events and paged queries. No continuous watcher, remote sign-in or automatic cross-market deduplication is implemented.
