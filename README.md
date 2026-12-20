# Complete Asset Library

A Windows desktop catalog for game assets. Browse Fab and Unity account purchases, downloaded Unity packages, ordinary files and manually added products together. The executable uses the current Windows account’s local catalog. It needs WebView2, but no developer tools, account login or internet connection for local browsing.

## Start here

1. Open **Complete Asset Library.exe** in the project folder. A fresh Windows account starts with an empty library.
2. Choose **Add assets → Fab library** to scan My Library, or **Add assets → Unity account** for saved Unity pages. Use **Add assets → Unity download cache** to index the standard downloaded package cache. Choose the custom cache option if you moved it. Use **Local folder** for recordings, models, textures, archives or other libraries. Pick the parent once. Nested or overlapping sources are rejected.
3. Choose **Manual entry** for purchases elsewhere or products you haven’t downloaded. Type any source name and add a link, artwork and tags. Unity cache indexing does not sign in or enumerate online entitlements.
4. Press **Ctrl K** and search across names, tags, publishers, categories, file paths, formats, collections and notes. Words can match different fields. Filter by type, tags or availability. Recently added covers the last 30 days. The slider changes card size.
5. Open a card to inspect details, show its file in Explorer, follow a listing, edit metadata, or add it to a collection. Click a collection’s pencil to rename or remove it. Mark favorites with the heart.
6. Use **Refresh sources** after downloading or moving files. The scanner does not move originals. Disconnected roots retain their records. Missing files within a reachable folder are flagged. A move to a new path creates a new record. Removing a folder in Settings removes its entries and their edits.
7. **Settings → Explore demo library** opens a separate fictional sample catalog. Demo edits stay in the WebView profile. **Exit demo** returns to your real catalog.

## Import a Unity account

Open [My Assets](https://assetstore.unity.com/account/assets) in a desktop Chromium browser and sign in directly with Unity. In **Assets** clear any filters and select 100 results per page. Wait until the displayed range and images match the page. Save each page with **Ctrl S → Webpage, Single File (.mhtml)** under a different filename. Repeat with the **Hidden Assets** filter. Check the separate UPM tab manually. This importer handles the Assets tab only.

Use **Add assets → Unity account → Select pages** to select the archives together. The app reads them locally and matches Unity product IDs. Check the report against the store totals. The Unity account view includes hidden items. Use **Hidden in Unity** for the subset and **Availability → Catalog only** for products without local downloads.

Import updated pages to add new purchases and update metadata. A folder refresh only checks files. Missing products on a later export are retained because the selection can be partial. The catalog combines imports by product ID across accounts. A custom title, tag list or other edit takes priority. Use the type and tags on each card to browse across stores.

Keep archives private and outside the source repository. They may contain personal account details. The app does not need them for browsing once an import succeeds. It stores product fields, labels, and thumbnails and never requests a password. The page format depends on Unity's current English desktop layout.

## Scan and import a Fab library

1. Choose **Add assets → Fab library → Scan Fab library**. Sign in with Epic if asked in the separate Fab window. It uses its own WebView2 profile under `%LOCALAPPDATA%\com.completeassetlibrary.desktop\FabBrowser` and may remember the session. Use the direct Epic sign-in if an external provider cannot open.
2. Leave [My Library](https://www.fab.com/library) open with filters cleared. The app reads loaded product cards, scrolls, and follows recognized English load-more or next-page controls. The main window shows progress. **Cancel scan** discards the scan. **Review now** previews what has loaded so far.
3. Check the count and names against Fab. The scan reads both store listings and library-only products. It compares unique IDs with Fab’s reported results and uses the product-type counts when available. A matching count covers the reported results only. A filtered view, slow load or hidden product can still leave gaps. The preview flags discrepancies, interrupted scans and unavailable totals. It also counts previously saved products missing from this preview. These stay in the catalog.
4. Clear unwanted selections. Searching keeps selections outside the visible results. **Cancel** discards the preview.
5. Choose **Import selected** to save cards. The report shows new products, updates, restored covers and missing artwork. Use **View Fab** to browse them. Scan again to update by Fab ID or retry missing images. Use **Open in My Library** for library-only products to open them with the app’s existing Fab session.

Use **Fab → Availability → No cover art** to find products without source or custom artwork. Some unlisted products have no image even on their Fab detail page. Those cards use a local monogram and publisher label until a scan finds artwork or you choose a cover in **Edit**. The monogram never counts as recovered artwork. Previously imported cards and manual edits are retained. **Refresh sources** only checks folders.

If you have saved pages, **Preview pages** accepts private Brave or Chrome **Webpage, Single File (.mhtml)** snapshots of My Library. Keep them outside the project. The importer reads only product tiles in the selected files, up to 128 MB each and 256 MB per batch.

The importer reads names, seller information, links and available cover images. It does not download packages or infer usage rights, local availability or engine compatibility. Missing artwork can be added in Edit. Older purchases that appear only in the Epic Games Launcher require separate handling. See the [Epic guide to Fab and legacy purchases](https://dev.epicgames.com/documentation/fab/purchasing-and-downloading-assets-in-fab). Page markup may change over time.

## Browse by type and tags

Open **Tags** to search the tags on the current results. Check multiple tags to require all of them. For example, combine **Fantasy** and **Low Poly**, then choose **Environment** under Asset types. Counts show how many of the current results have each tag. Remove one selected tag with its × or use **Clear** to reset the filters. Alternate spellings such as Lowpoly and Low Poly match together.

For Unity, a specific cache category or recognized store label takes priority over the title. For Fab and Unity, the app checks the product’s function before its subject. A forest sound pack can be **Audio** with a **Forest** tag. Publisher and series help identify some Epic Games and Quixel packs. Open a product and check **Type source**. Use **Needs review** to assign a type to an unclear product, or confirm **Package** for a mixed pack. **Use automatic type** clears a manual type choice.

Sparkles mark suggested tags. Open **Automatic tags** on the product to see the matching words and their source. **Hide** removes one suggestion from the card and tag filters. **Restore** brings it back. These choices survive refreshes, and a new label supplied by the store still appears. Use **Untagged** to find assets with no visible tags across all sources.

Changing the tag list in **Edit** gives that product a custom list and pauses suggestions. Open **Custom tags** to preview the automatic list. **Use automatic tags** replaces your custom list and restores hidden suggestions. Editing other fields leaves tag choices alone.

The rules run offline when you open the library. Existing purchases need no new import. Ambiguous names can lead to incorrect guesses. A match does not verify package contents, license terms or compatibility.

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
cargo test --manifest-path src-tauri/Cargo.toml --release --test import --test account --test fab
npm.cmd run package
```

The browser test uses Edge. With the build directory above the release is in `%LOCALAPPDATA%\CompleteAssetLibraryBuild\release\complete-asset-library.exe`. Copy it to a convenient location after closing any older copy. No installer is required.
