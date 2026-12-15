# Complete Asset Library

A Windows desktop catalog for game assets. Browse downloaded Unity packages, ordinary files and manually added products together. The executable uses the current Windows account’s local catalog. It needs WebView2, but no developer tools, account login or internet connection for local browsing.

## Start here

1. Open **Complete Asset Library.exe** in the project folder. A fresh Windows account starts with an empty library.
2. Use **Add assets → Unity Asset Store** to index the standard downloaded package cache. Choose the custom cache option if you moved it. Use **Local folder** for recordings, models, textures, archives or other libraries. Pick the parent once. Nested or overlapping sources are rejected.
3. Choose **Manual entry** for purchases elsewhere or products you haven’t downloaded. Type any source name and add a link, artwork and tags. Unity cache indexing does not sign in or enumerate online entitlements.
4. Press **Ctrl K** and search across names, tags, publishers, categories, file paths, formats, collections and notes. Words can match different fields. Filter by type, tag or availability. Recently added covers the last 30 days. The slider changes card size.
5. Open a card to inspect details, show its file in Explorer, follow a listing, edit metadata, or add it to a collection. Click a collection’s pencil to rename or remove it. Mark favorites with the heart.
6. Use **Refresh sources** after downloading or moving files. The scanner does not move originals. Disconnected roots retain their records. Missing files within a reachable folder are flagged. A move to a new path creates a new record. Removing a folder in Settings removes its entries and their edits.
7. **Settings → Explore demo library** opens a separate fictional sample catalog. Demo edits stay in the WebView profile. **Exit demo** returns to your real catalog.

## Previews and limits

The Unity importer reads the gzip header and looks for matching product images already cached by Unity. Store links are derived from product IDs. Availability of older listings is up to the marketplace. A package is one record. Models and archives are indexed without unpacking them. Some image formats are catalog-only. For a model or audio file you can place a JPG, PNG or WebP with the same base name beside it. You can also choose a cover in Edit. Local audio and video playback depends on WebView2 codec support.

The source label, engine version and license notes are separate. A product appearing here does not establish usage rights or compatibility. Check the original terms before using it.

## Back up and restore

**Settings → Back up library** writes a new timestamped folder with the SQLite database, cached covers and a readable JSON list. Original asset files are excluded. Back them up separately. The catalog includes private file paths and notes.

To restore, close the app. Make a safety copy of the current database and covers first. Copy the backup’s `library.sqlite3` and `covers` into the directory shown in Settings, normally `%LOCALAPPDATA%\com.completeassetlibrary.desktop`. Reopen the app. Keep original paths available. Do not replace the WebView profile.

## Development

Use Node 22.13 or compatible, Rust stable (MSVC), Visual Studio C++ Build Tools, a Windows SDK and WebView2. The included release is an unsigned local build.

```powershell
$env:Path = "$HOME\.cargo\bin;$env:Path"
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\CompleteAssetLibraryBuild"
npm.cmd ci
npm.cmd run desktop
```

For a browser-only demo run `npm.cmd run dev`. The web page has no native file access. These commands check and build the app from the project root.

```powershell
npm.cmd test
npm.cmd run test:ui
cargo test --manifest-path src-tauri/Cargo.toml --release --test import
npm.cmd run package
```

The browser test uses Edge. With the build directory above the release is in `%LOCALAPPDATA%\CompleteAssetLibraryBuild\release\complete-asset-library.exe`. Copy it to a convenient location after closing any older copy. No installer is required.
