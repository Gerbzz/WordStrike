# WordStrike screenshot provenance

## Current desktop & offscreen captures (`v0.22.0`, 2 January 2027)

All published screenshots under `docs/assets/` and `docs/screenshots/` were captured directly from the rebuilt `v0.22.0` WordStrike workspace (`ui_shot` headless offscreen `wgpu` rendering of the real `WordApp`, alongside live `wordstrike.exe` E2E verification) with zero post-processing, raster overlays, or mockups.

- **Document fixture**: WordStrike's built-in self-authored sample document (*The Open Studio Handbook*, bundled SIL OFL `Inter` font) and cold-launch Start Screen (`File › Home`). No personal or third-party files were used.
- **Visual checks verified**: integrated single-bar Windows title bar (no stacked OS chrome), zero captured OS pointer artifacts, `WS` orange/black profile badge, single-CTA `Export` accent discipline (`#F97316` PWDS Strike Orange with `#000000` black ink), 10-tab progressive-disclosure ribbon with zero overlap at 960 px and 1440 px, breathing `Cleanup` group caption at 960 px, unclipped Styles gallery previews (`Normal`, `No Spacing`, `Heading 1`), Dark ("Spotify Matte Neutral Charcoal & PWDS Strike Orange" — `#000000` void, `#121212` base, `#181818` panels & rails, `#242424` elevated cards & inputs, `#282828` hover, `#FFFFFF` primary ink, `#B3B3B3` muted ink, zero navy/slate/purple tint), Light ("Neutral Alabaster & PWDS Strike Orange"), Dark Page, full-bleed unified-surface Start Screen (Light & Dark, progressively disclosing only actionable cold-launch rail items with SVG-icon `More templates…` and `Open a document…` controls), and the keyboard-accessible **WordStrike Help** dialog with uniform Help-tab modal dimming and uniform secondary button styling.
- **Automated E2E verification**: backed by headless `cargo test --locked -p wordcraft-ui-egui --test e2e_smoke` and live desktop `tests/e2e-smoke.ps1` (create/type/format/table/save/close/reopen `.docx`, tagged `%PDF` export, Help dialog, Light/Dark theme switching, and clean exit).

| Published image | Resolution | Capture source | SHA-256 |
| --- | --- | --- | --- |
| `docs/assets/wordstrike-workspace.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Dark, Spotify Charcoal & Strike Orange) | `65EFF2CED76353C21D0E80AC1B28E5EE7A236FF24E97D8FADFD960F8291CF20C` |
| `docs/assets/wordstrike-windows-frame.png` | 1280 × 860 | `ui_shot` offscreen `wgpu` (Light, Neutral Alabaster & Strike Orange) | `E658178F44072CBC7970524170006486FFAC92AF3491F51100D7A3FD5480A435` |
| `docs/assets/wordstrike-editor-client.png` | 1280 × 860 | `ui_shot` offscreen `wgpu` (Dark, Spotify Charcoal & Strike Orange) | `58258C3253E35C828EC7A7E3F6CE6E92DE56BFA93AD8A88E0F0901518A40EFE7` |
| `docs/screenshots/wordstrike-light-1440.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Light, 1440 px) | `188ECE9458815DEC56562D777BDFB737D2815E13256673B113125EB03ADC5B83` |
| `docs/screenshots/wordstrike-dark-1440.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Dark, 1440 px) | `65EFF2CED76353C21D0E80AC1B28E5EE7A236FF24E97D8FADFD960F8291CF20C` |
| `docs/screenshots/wordstrike-dark-page-1440.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Dark + Dark Page, 1440 px) | `1AE13601E0E83F36D066C0D40A0D44F96A78FE0F1BAEC1565F1E8619A0E7C9B2` |
| `docs/screenshots/wordstrike-light-960.png` | 960 × 700 | `ui_shot` offscreen `wgpu` (Light, 960 px narrow) | `BF613B2D6D9E404B3D0784285D339B883E7D11163C32147AE29E470C83527A81` |
| `docs/screenshots/wordstrike-dark-960.png` | 960 × 700 | `ui_shot` offscreen `wgpu` (Dark, 960 px narrow) | `E6A36F2C4F90D8282DCC6E0C1DF73A3A760972739CF384241A443C66C9DFB2C7` |
| `docs/screenshots/wordstrike-start-screen-light.png` | 1280 × 820 | `ui_shot` offscreen `wgpu` (Start Screen, Light) | `D49459BC9D88783CFEAA79CFD42229CAD22B9B0E06F576376214692154652399` |
| `docs/screenshots/wordstrike-start-screen-dark.png` | 1280 × 820 | `ui_shot` offscreen `wgpu` (Start Screen, Dark) | `897B0CEB07ECF8E657FDCBA59C43EFAB1CEA6D45D1790E4C78DCF1DA88ED6439` |
| `docs/screenshots/wordstrike-help-dialog.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Dark Help tab + Help & Shortcuts dialog) | `FE5DE65CBB1811BAB1A501B40C0CE5031E9B730EBBFC77A717409EC6CE302B63` |

### Reproduction commands (Windows PowerShell)

```powershell
# 1. Headless E2E smoke test suite (6 full workflows)
cargo test --locked -p wordcraft-ui-egui --test e2e_smoke

# 2. Live desktop E2E smoke test (create/edit/format/save/reopen/PDF/themes)
$env:WORDCRAFT_REQUIRE_WINRES = '1'
cargo build --locked -p wordcraft --bin wordstrike
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tests\e2e-smoke.ps1 -Executable .\target\debug\wordstrike.exe

# 3. Deterministic offscreen wgpu captures via ui_shot
cargo run --locked -p wordcraft-ui-egui --example ui_shot -- <script.jsonl>
```

---

## Historical archive: legacy `wordstrike-native` prototype capture (14 October 2026)

`assets/screenshots/wordstrike-editor.png` is preserved as historical provenance from the earlier `wordstrike-native` egui/eframe Glow prototype on 14 October 2026 UTC (1380 × 840). That prototype opened a local, self-authored `.wstrike` project via `--capture FILE.png`.

| Archived prototype item | SHA-256 |
| --- | --- |
| Synthetic `.wstrike` fixture used locally (not published) | `D2C671F5D9B2BC1E6ECB502A6B1C9A4FD434441C7C45246A50DEB963BF7C16ED` |
| Local capture executable (not published) | `F339E3334BB470E04FF29B0456C3BF64639D2EC9C6FF5F760B4C1FA16B9F0D0B` |
| Archived prototype screenshot PNG (`assets/screenshots/wordstrike-editor.png`) | `47D1F1A4E39BB53A104DD5A1E5AD29A59292042A045B78070F9DC78C3BCADAEF` |
