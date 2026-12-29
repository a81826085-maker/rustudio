# ListStudio Cloud Core

This repository hosts the signed-by-hash content manifest consumed by the Android
bootstrapper. The bootstrapper downloads **data assets only** (JSON catalogs,
templates, textures, sounds and other non-executable resources), verifies each
file's BLAKE3 digest and installs it atomically in the app-private resource
directory.

Native Rust/Android code is not downloaded or executed from this feed. Changes
to native engine code still ship in a signed APK update. This avoids silently
executing remote code and keeps the editor usable offline after the first sync.

## Feed

The Android app reads:

`https://raw.githubusercontent.com/a81826085-maker/rustudio/main/cloud/manifest.json`

Each future `files` entry must have:
- `path`: relative path under `cloud/`, with no parent traversal;
- `url`: HTTPS URL;
- `blake3`: lowercase BLAKE3 digest of the exact downloaded bytes;
- `bytes`: expected byte count.

The bootstrapper rejects oversized files, unsupported paths, non-HTTPS URLs,
size mismatches and digest mismatches. Downloads use temporary files and are
renamed into place only after verification.

## Offline behaviour

If the feed is unavailable, the app continues using the last verified cache
and bundled resources. The manifest is checked again on a later launch.
