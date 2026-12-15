# Complete Asset Library development

- Read README.md and ARCHITECTURE.md before changing import or persistence behavior. Update ROADMAP.md and CHANGELOG.md for meaningful releases.
- Preserve source files. Use fixtures for tests. The ignored import_my_unity_cache test writes to the real local catalog. Only run it when a real import is requested.
- Keep personal metadata, thumbnails, logs and binaries out of Git. Keep build artifacts outside OneDrive by using the Cargo target directory in README.md.
- Preserve manual edits on refresh. Test schema changes against a copy and include a migration path.
- Run the TypeScript, UI and Rust tests described in README.md as relevant. Verify native behavior in the packaged app when touching the Tauri bridge. Keep browser demo state separate.
