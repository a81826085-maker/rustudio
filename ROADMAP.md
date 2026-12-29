# ListStudio roadmap

ListStudio is a GPL-3.0-only fork of Rustudio. Keep upstream copyright and license notices, and clearly mark ListStudio-specific changes.

This roadmap separates features already advertised by the inherited codebase from work that still needs implementation and verification. A feature listed as existing is not automatically verified on every Android device.

## ListStudio-only features

- [x] **Scene Doctor**: offline scene scan for loose parts, lights, transparent parts and scripts; select flagged parts and explicitly anchor selected parts with Undo support.
- [x] **Compact Android build**: one ARM64 APK by default; optional ARM32/x86_64 builds remain maintainer-only.

## Existing foundation — audit and stabilize

- [ ] Mobile/touch editing: test gestures, virtual cursor, floating keyboard, and compact panel layout on real Android phones.
- [ ] Terrain tools: verify brush controls, material painting, water, and large-map performance.
- [ ] Animation Editor: verify timeline editing, preview, and saving.
- [ ] Luau editor: verify autocomplete, diagnostics, and debugging workflow.
- [ ] Toolbox / asset browser: verify search, preview, import, and asset permissions.
- [ ] Plugins and addons: verify install, enable/disable, and safe failure handling.
- [ ] Team Create: test invitations, Play/Edit permissions, reconnects, simultaneous edits, and Android background keepalive.
- [ ] Multi-client test: verify local server/client launch and simulated players.
- [ ] Green ListStudio branding: replace remaining user-visible Rustudio labels and use the same icon in Android launcher, README, desktop, and web where supported.
- [ ] Android release: make CI build the APK, install it on a clean device, and verify startup, project open/save, and update behavior.

## New capabilities to build

### AI Builder
- [ ] Natural-language scene and object generation.
- [ ] Editable output made from normal project instances, not a flattened picture.
- [ ] Preview changes before applying them; undo generated changes.
- [ ] Provider settings and optional user-supplied API keys; never embed private keys in the app or repository.
- [ ] Clear limits, progress, cancellation, and useful error messages.

### ListStudio Marketplace
- [ ] Searchable catalog for models, materials, audio, plugins, and templates.
- [ ] Asset detail page with preview, author, license, version, and compatibility.
- [ ] Import into the current project with dependency and permission checks.
- [ ] Creator publishing flow and moderation/reporting.
- [ ] Respect Roblox Creator Store terms and third-party asset licenses.

### Cloud Projects
- [ ] Optional cloud project storage and sync.
- [ ] Version history, restore, conflict resolution, and backups.
- [ ] Offline-first local projects remain usable without an account.
- [ ] Team permissions and clear storage quotas.

### Game Analytics
- [ ] Opt-in analytics for projects the creator owns.
- [ ] Aggregate sessions, retention, and performance metrics.
- [ ] Privacy-conscious collection, data export, and deletion controls.
- [ ] No collection of passwords, session cookies, or private player data.

### Workflow improvements
- [ ] Starter templates: Obby, Simulator, Horror, Survival, Tycoon, RPG, and blank project.
- [ ] Multiplayer test presets and one-tap local test launch.
- [ ] Mobile-friendly properties, hierarchy, asset search, and script debugging.
- [ ] Guided onboarding and searchable help.

## Delivery order

1. Stabilize the inherited mobile editor and Android build.
2. Complete branding consistently.
3. Improve templates, asset discovery, and mobile workflow.
4. Build AI Builder with safe preview/undo.
5. Build cloud projects and version history.
6. Build Marketplace publishing and moderation.
7. Add opt-in creator analytics.

## Definition of done

A feature is not complete because a README mentions it. Mark it complete only after implementation, automated tests where practical, and a real Android smoke test. Never publish an APK link until the artifact exists and its installation has been verified.
