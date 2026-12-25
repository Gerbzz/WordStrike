# WordStrike — Project Overview

WordStrike is the PWDS Strike Suite native rich-text word processor for Windows, built in Rust with `egui` / `eframe` on the `storytold/wordcraft` engine.

## Architecture

- **Root Cargo workspace (`Cargo.toml`)**:
  - `apps/wordcraft` (Cargo package `wordcraft`, binary `wordstrike` / `wordstrike.exe`): Native Windows desktop editor using `eframe` + `wgpu`, custom ribbon/title-bar shell, Backstage views, print spooling, and embedded Windows PE icon/version resources (`apps/wordcraft/build.rs`).
  - `apps/wordcraft-cli` (binary `wordcraft-cli`): Headless document conversion, validation, inspection, rendering, and MCP server CLI.
  - `apps/wordcraft-web` (binary `wordcraft-web`): WebAssembly/Trunk target.
  - `crates/*`: Modular document, layout, rendering, PDF, DOCX/ODF/RTF/Markdown/HTML format engines, proofing, Zotero citations, control-key isolation, MCP bridge, and `wordcraft-ui-egui` desktop UI.
  - `legacy/wordstrike`: Standalone pure-Rust `.wstrike` archive reader kept outside the root workspace and bridged into `crates/engine` via `file.importLegacy`.
- **Launcher & suite metadata**: `strike-app.json` at the repository root declares canonical launcher discovery fields (`id`, `repo`, `binary_name`, `portable_zip_pattern`, `appdata_dir`, `release_workflow`).

## Upstream Baseline

- **Upstream repository**: `storytold/wordcraft`
- **Pinned commit**: `18b29644beb1ee88259e7230d983c4156ef72e71` (`v0.22.0`)
- **Workspace toolchain**: Rust Edition 2024, MSRV `1.95`, Cargo resolver `3`
- **Excluded upstream files**: `.github/workflows/`, `AGENTS.md`, `CLAUDE.md`, `.mcp.json`, `docs/brand/`, `assets/app-icon/`, `packaging/`, `.coderabbit.yaml`, and `sonar-project.properties` are excluded so upstream CI, trademarks, and update channels do not leak into WordStrike.

## WordStrike Branding & Customizations

- **Executable & PE metadata**: Compiled as `wordstrike.exe` with `ProductName = "WordStrike"`, `CompanyName = "PWDS"`, and the 7-size geometric icon (`assets/app-icon/wordstrike-geometric.ico` / `wordstrike-geometric-256.png`).
- **Identity & settings isolation**:
  - App ID: `com.prowebdevsolutions.wordstrike` (nightly: `com.prowebdevsolutions.wordstrike.nightly-v1`)
  - Settings & recovery root: `%APPDATA%\WordStrike` (Windows), `~/Library/Application Support/WordStrike` (macOS), `$XDG_CONFIG_HOME/wordstrike` (Linux)
  - Default document author & avatar: `WordStrike User` (`WS`)
- **Update & OS isolation**: Upstream ArtCraft self-update checks (`updates_ui`, `--finish-update`) and OS default-app registration (`make_default_app`) are disabled; updates are distributed through GitHub Releases and PWDS Strike Launcher.
- **Legacy `.wstrike` import**: Backstage `File > Open` exposes `file.importLegacy`, converting legacy `.wstrike` archives into unsaved native documents with explicit Save As confirmation.
- **Licensing & attribution**: Upstream MIT/Apache-2.0 licenses (`LICENSE-MIT`, `LICENSE-APACHE`), `NOTICE`, `ATTRIBUTION.md`, and font OFL texts remain intact; modified first-party manifests omit `license.workspace = true` (see `ADAPTATION.md`).

## Build & Release Workflow

### Local Validation

```powershell
# Verify workspace manifest and binary targets
cargo metadata --no-deps --format-version 1

# Build release binary (Windows x64)
$env:WORDCRAFT_REQUIRE_WINRES = '1'
cargo build --release --locked --target x86_64-pc-windows-msvc -p wordcraft --bin wordstrike

# Run targeted engine/UI/legacy checks
cargo test --locked -p wordcraft-engine --test legacy_import --test safe_save
cargo test --locked -p wordcraft-ui-egui --lib legacy_import
cargo test --locked --manifest-path legacy/wordstrike/Cargo.toml
```

### Automated Windows Releases

`.github/workflows/release-windows.yml` runs on `windows-latest` via `workflow_dispatch` or pushing a `v*` tag:

1. Builds `wordstrike.exe` (`cargo build --release --locked --target x86_64-pc-windows-msvc -p wordcraft --bin wordstrike`) with `WORDCRAFT_REQUIRE_WINRES=1` and `WORDCRAFT_BUILD_SHA`.
2. Packages `WordStrike-windows-x64.zip` containing `wordstrike.exe`, `build-manifest.json`, `strike-app.json`, and license/attribution notices.
3. Emits top-level `build-manifest.json` (with SHA-256 checksums, version, commit, and `binary_name`) and `SHA256SUMS.txt`.
4. Uploads the bundle as a workflow artifact and publishes a GitHub Release on `v*` tags.
