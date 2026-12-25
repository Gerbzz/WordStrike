# WordStrike native source adaptation

## Source and scope

This root workspace is based on `storytold/wordcraft` commit
[`18b29644beb1ee88259e7230d983c4156ef72e71`](https://github.com/storytold/wordcraft/commit/18b29644beb1ee88259e7230d983c4156ef72e71)
(upstream version `0.22.0`, **+7,333 commits** ahead of the previous `04f6f53b` / `0.6.1` checkpoint).
The previous `native/wordstrike/` nesting and obsolete `vendor/designcraft-page/` subset
are removed; the WordCraft workspace now lives directly at the repository root, while
the pure `.wstrike` archive reader lives at `legacy/wordstrike/`.

Upstream `.github/workflows/`, `AGENTS.md`, `CLAUDE.md`, `.mcp.json`, `docs/brand/`,
`assets/app-icon/`, `packaging/`, `.coderabbit.yaml`, and `sonar-project.properties`
are intentionally excluded so `storytold` CI, rules, and trademarks do not leak into WordStrike.

## First-party branding and isolation

- Desktop binary: `wordstrike` (`apps/wordcraft/Cargo.toml`, `apps/wordcraft/build.rs`, `src/main.rs`).
- App ID: `com.prowebdevsolutions.wordstrike` (`crates/ui-egui/src/os_window.rs`).
- Default author / avatar: `WordStrike User` (`WS`, replacing upstream `WordCraft User` / `WU`).
- Settings directory: `%APPDATA%\WordStrike` (Windows), `~/Library/Application Support/WordStrike` (macOS), `$XDG_CONFIG_HOME/wordstrike` (Linux) (`crates/control-key/src/lib.rs`).
- Icons: `assets/app-icon/wordstrike-geometric*` rendered from `assets/branding/WordStrike-geometric.svg`.
- Auto-updates & OS default-app registration: disabled (`crates/ui-egui/src/updates_ui.rs`, `apps/wordcraft/src/main.rs`).
- Modified first-party manifests omit `license.workspace = true` (`apps/wordcraft`, `crates/engine`, `crates/mcp`, `crates/ui-egui`, `crates/control-key`, `legacy/wordstrike`).

## Legacy document conversion

`file.importLegacy` is replayed onto `wordcraft` v0.22.0 (`crates/engine/src/legacy.rs`,
`crates/engine/src/cmd/file.rs`, `crates/engine/tests/legacy_import.rs`) with the
Backstage Open page button (`crates/ui-egui/src/backstage/home.rs`), async picker
(`crates/ui-egui/src/file_dialogs.rs`), and unsaved-changes guard
(`crates/ui-egui/src/app/commands.rs`). It reads `.wstrike` archives via
`legacy/wordstrike` (relaxed `rustix = "1.1"` to satisfy `craft-atomic` `^1.1.6`),
checks automation read roots before opening, preserves list/XML/image validation limits,
and clears the path while setting `dirty = true` so the user must Save As to a native document.

## Earlier backports superseded by v0.22.0

The four October 2026 narrow backports (`1b368288` Markdown code-span line endings,
`c331610c` locale-number overflow, `3f9eee9f` XML format sniff I/O gateway, and
`551deaae` omitted table cell margins) are superseded by `storytold/wordcraft` `18b29644` (v0.22.0).

## License and attribution

The upstream MIT/Apache-2.0 license files (`LICENSE-MIT`, `LICENSE-APACHE`), `NOTICE`,
`ATTRIBUTION.md`, `contributors/`, and included font licenses remain intact at the root.
First-party `legacy/wordstrike` and Strike branding assets carry no new license grant.
