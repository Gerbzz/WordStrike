<p align="center">
  <a href="https://gerbzz.github.io/WordStrike/"><strong>WordStrike website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/WordStrike/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/WordStrike/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/WordStrike/"><img src="assets/branding/WordStrike.png" alt="WordStrike v2 instant-recognition logo" width="144" height="144" /></a>
</p>

<h1 align="center">WordStrike</h1>

<p align="center">
  <a href="https://prowebdevsolutions.com"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/PWDS-logo-orange.svg" />
    <img src="assets/branding/PWDS-logo.png" alt="ProWebDevSolutions" width="116" />
  </picture></a>
</p>

<p align="center">
  <strong>Give every page a purpose. Native Rust word processing for Windows with rich layout, DOCX and tagged PDF export, Zotero citations, and local-first storage.</strong>
</p>

<p align="center">
  Native Rust &nbsp; · &nbsp; Windows x64 &nbsp; · &nbsp; <a href="LICENSE-MIT">MIT</a> / <a href="LICENSE-APACHE">Apache-2.0</a> foundation &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/WordStrike/actions/workflows/release-windows.yml">Windows builds</a> &nbsp; · &nbsp; <a href="ADAPTATION.md">Adaptation &amp; notices</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/WordStrike/"><img src="docs/assets/wordstrike-workspace.png" width="100%" alt="WordStrike native ribbon workspace showing The Open Studio Handbook, Styles gallery, rulers, and structured tables" /></a>
</p>

<p align="center">
  <img src="docs/assets/wordstrike-overview.svg" alt="Rich Layout, DOCX and PDF workflows, and local-first Offline Rust execution." width="100%" />
</p>

## Quick start

1. Download **`WordStrike-windows-x64.zip`** from the [latest Windows release](https://github.com/Gerbzz/WordStrike/releases/latest), verify its SHA-256 digest against `SHA256SUMS.txt`, extract the archive, and open `wordstrike.exe`.
2. Author structured documents with ribbon controls, styles, rulers, headers/footers, tables, and bundled SIL OFL fonts (`Inter`, `Source Sans 3`, `Source Serif 4`, `JetBrains Mono`).
3. Open and convert `.docx`, `.doc`, `.odt`, `.rtf`, `.md`, `.html`, and `.tex` files, or export searchable, tagged PDFs with embedded font subsets.
4. Import earlier `.wstrike` archives via **File → Open** (`file.importLegacy`). The original `.wstrike` archive remains untouched until you **Save As** to a native document.

> Settings and recovery files stay local under `%APPDATA%\WordStrike`. Background auto-updaters and OS default-app hijacking are disabled by design.

## See it on Windows

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/wordstrike-editor-client.png"><img src="docs/assets/wordstrike-editor-client.png" width="100%" alt="WordStrike Matte Charcoal and PWDS Strike Orange dark theme workspace showing the integrated title bar, ribbon, Inter typography tools, Styles gallery, and page canvas" /></a>
      <br/><strong>Matte Charcoal &amp; Strike Orange dark mode</strong><br/>
      Swappable <code>egui</code> / <code>eframe</code> front end backed by pure-Rust shaping (<code>harfrust</code> / <code>skrifa</code>), pagination, and <code>vello_cpu</code> rendering.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/wordstrike-windows-frame.png"><img src="docs/assets/wordstrike-windows-frame.png" width="100%" alt="WordStrike Neutral Alabaster and PWDS Strike Orange light theme workspace showing the integrated single-bar title bar, ribbon, and sample document" /></a>
      <br/><strong>Integrated Windows desktop shell</strong><br/>
      Compiled as <code>wordstrike.exe</code> with embedded 7-size Windows PE icon resources, integrated single-bar Windows chrome, and isolated app identity.
    </td>
  </tr>
</table>

Untouched CI runtime captures, hashes, and verification scope are recorded in [NATIVE_RUNTIME_ACCEPTANCE.md](docs/NATIVE_RUNTIME_ACCEPTANCE.md). The archived legacy prototype capture remains documented in [SCREENSHOT_PROVENANCE.md](docs/SCREENSHOT_PROVENANCE.md).

## Development

<details>
<summary><strong>Workspace guide</strong> · Root Cargo workspace, crates, CLI, and legacy reader</summary>

WordStrike adapts the `storytold/wordcraft` Rust workspace (pinned to commit [`18b29644`](https://github.com/storytold/wordcraft/commit/18b29644beb1ee88259e7230d983c4156ef72e71), `v0.22.0`) directly at the repository root, alongside the standalone `.wstrike` archive reader in `legacy/wordstrike`.

| Package | What it does |
| --- | --- |
| [apps/wordcraft](apps/wordcraft) | Native Windows desktop binary (`wordstrike.exe`) built on `eframe` + `wgpu` with embedded Windows PE icon and version metadata. |
| [apps/wordcraft-cli](apps/wordcraft-cli) | Headless command-line tool for document conversion, inspection, raster rendering, command scripting, and MCP serving. |
| [apps/wordcraft-web](apps/wordcraft-web) | Browser/WebAssembly runner (`eframe` WebGPU with WebGL2 fallback). |
| [crates/ui-egui](crates/ui-egui) | Word-style ribbon UI, Backstage views, rulers, Focus mode, and command dispatch; swappable without coupling core crates. |
| [crates/engine](crates/engine) | Editing session, selection, undo stack, command registry, file I/O dispatch, and `file.importLegacy`. |
| [crates/doc](crates/doc) | Document model: stories, paragraphs, runs, tables, sections, styles, numbering, fields, notes, comments, and revisions. |
| [crates/layout](crates/layout) &amp; [crates/geom](crates/geom) | Text shaping, line breaking, lists, tables, pagination, headers/footers, hit testing, and exact typography units (pt/twips/EMU). |
| [crates/render](crates/render) &amp; [crates/fonts](crates/fonts) | Pure-Rust `vello_cpu` page/thumbnail rasterizer and bundled OFL + system/WOFF2 font database. |
| [crates/docx](crates/docx) &amp; [crates/validate](crates/validate) | OOXML WordprocessingML (`.docx`) reader/writer paired with structural package integrity checks. |
| [crates/docbin](crates/docbin) &amp; [crates/formats](crates/formats) | Legacy Word 97–2003 `.doc` reader plus OpenDocument Text, RTF, Markdown, HTML, LaTeX, and plain-text I/O. |
| [crates/pdf](crates/pdf) | Tagged, searchable PDF export via `craft-pdf` / Krilla with embedded font subsets, links, and outlines. |
| [crates/zotero](crates/zotero) | Zotero word-processor citation wire protocol answered against an engine session. |
| [crates/mcp](crates/mcp) &amp; [crates/control-key](crates/control-key) | Local Model Context Protocol bridge exposing WordStrike commands headlessly or against a running desktop window. |
| [legacy/wordstrike](legacy/wordstrike) | Independent pure-Rust `.wstrike` archive reader bridged into `crates/engine` without mutating legacy files. |

</details>

<details>
<summary><strong>Build and verify on Windows</strong></summary>

Install Rust 1.95 or newer (Rust Edition 2024, Cargo resolver 3). From the repository root in PowerShell:

```powershell
# Inspect workspace metadata
cargo metadata --no-deps --format-version 1

# Build release desktop binary (Windows x64 with embedded PE icon/version resources)
$env:WORDCRAFT_REQUIRE_WINRES = '1'
cargo build --release --locked --target x86_64-pc-windows-msvc -p wordcraft --bin wordstrike

# Run targeted engine, UI, E2E smoke, and legacy persistence checks
cargo test --locked -p wordcraft-engine --test legacy_import
cargo test --locked -p wordcraft-engine --lib safe_save
cargo test --locked -p wordcraft-ui-egui --test e2e_smoke
cargo test --locked -p wordcraft-ui-egui --lib legacy_import
cargo test --locked -p wordcraft-ui-egui --lib save_changes_waits_for_the_save_as_answer
cargo test --locked --manifest-path legacy/wordstrike/Cargo.toml
```

To verify a downloaded release archive against `SHA256SUMS.txt`:

```powershell
Get-FileHash .\WordStrike-windows-x64.zip -Algorithm SHA256
```

</details>

## Release packaging, attribution, and source terms

- **Automated Windows releases**: [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) builds `wordstrike.exe` on `windows-latest`, supports Authenticode signing via Azure Artifact Signing when configured, and publishes `WordStrike-windows-x64.zip`, `build-manifest.json`, and `SHA256SUMS.txt` on GitHub Releases. See [PROJECT.md](PROJECT.md) for architecture and workflow details.
- **Upstream foundation &amp; licenses**: The root workspace adapts [`storytold/wordcraft`](https://github.com/storytold/wordcraft) commit [`18b29644`](https://github.com/storytold/wordcraft/commit/18b29644beb1ee88259e7230d983c4156ef72e71) (`v0.22.0`). Upstream dual-license texts ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)), [`NOTICE`](NOTICE), [`ATTRIBUTION.md`](ATTRIBUTION.md), `contributors/`, and bundled SIL OFL 1.1 font licenses remain intact at the repository root.
- **First-party code &amp; limits**: First-party `legacy/wordstrike` and Strike branding assets carry no separate license grant; modified first-party manifests omit `license.workspace = true`. Neither WordStrike nor its legacy importer is claimed to match Microsoft Word across every edge case. See [ADAPTATION.md](ADAPTATION.md) and [SOURCE_SCOPE.md](SOURCE_SCOPE.md).
- **PWDS brand artwork**: The company mark in this masthead is the [official PWDS logo](https://github.com/Gerbzz/PWDS-Website/blob/main/public/prowebdevsolutions-logo.png) with the [official orange display asset](https://prowebdevsolutions.com/images/prowebdevsolutions-logo-orange.svg) for dark backgrounds. The app icon is the approved v2 instant-recognition WordStrike mark ([provenance](assets/branding/provenance.json)), while the [geometric identity](assets/branding/GEOMETRIC-IDENTITY.md) and historical Strike artwork remain preserved at their original paths.
