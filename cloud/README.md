# ListStudio Cloud Core

This repository hosts the ListStudio data-only content feed.

Android checks the manifest in the background after startup and downloads only
listed resources. Every downloaded file is checked against its SHA-256 digest
and exact byte count before it is installed in the app-private resource cache.

Feed:
`https://raw.githubusercontent.com/a81826085-maker/rustudio/main/cloud/manifest.json`

Current catalog:
`https://raw.githubusercontent.com/a81826085-maker/rustudio/main/cloud/catalog.json`

## What is delivered

- `api-dump.json`: the Roblox API reference is mirrored through the hash-verified cloud feed. Android prefers this verified cache when available; the compressed APK copy remains as a first-launch/offline fallback until a blocking bootstrap screen is implemented.
- `catalog.json`: catalog metadata describing the Creator Marketplace,
  base Studio content and ListStudio's own content packs.
- Declarative addon files under `addons/<id>/` are installed into the normal
  user addon directory. The editor refreshes its addon registry when the
  background sync finishes, so data-only themes, keymaps and snippet packs can
  become available without another APK.
- Future JSON catalogs, templates metadata, UI themes, tutorials and media
  can be added as data-only files through the same manifest.

The native Rust/Android engine is **not** downloaded or executed from this feed.
Native code changes ship through APK updates. Cloud addon packages are limited
to declarative TOML/JSON and media; executable Lua/Luau, JavaScript, WASM and
native libraries are not accepted by the downloader. Roblox Studio's compatible built-in
content is handled separately by the existing Studio content downloader, while
the existing Asset Manager can browse and insert Creator Marketplace assets.

## Manifest rules

Each file entry contains:
- `path`: relative path under the app-private `resources/cloud/` directory;
- `url`: HTTPS URL;
- `sha256`: lowercase SHA-256 digest of the exact downloaded bytes;
- `bytes`: expected byte count.

The bootstrapper rejects parent traversal, unsupported file extensions,
non-HTTPS URLs, oversized files, size mismatches and digest mismatches. It
writes to a temporary file and renames only after successful verification.

## Offline behaviour

If the feed is unavailable, the editor continues with bundled resources and
the last verified cache. The feed is checked again on a later launch.
