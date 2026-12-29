# WordStrike screenshot provenance

## Current desktop & offscreen captures (`v0.22.0`, 29 December 2026)

All published screenshots under `docs/assets/` and `docs/screenshots/` were captured directly from the rebuilt `v0.22.0` WordStrike workspace (`wordstrike.exe` live Windows `eframe`/`wgpu` desktop window with cursor parked off-window and headless offscreen `wgpu` `ui_shot` example) with zero post-processing, raster overlays, or mockups.

- **Document fixture**: WordStrike's built-in self-authored sample document (*The Open Studio Handbook*, bundled SIL OFL `Inter` font) and cold-launch Start Screen (`File › Home`). No personal or third-party files were used.
- **Visual checks verified**: integrated single-bar Windows title bar (no stacked OS chrome), zero captured OS pointer artifacts, `WS` profile badge, single-CTA `Export` accent discipline, 10-tab progressive-disclosure ribbon with zero overlap at 960 px and 1440 px, breathing `Cleanup` group caption at 960 px, unclipped Styles gallery previews (`Normal`, `No Spacing`, `Heading 1`), Light ("Editorial Alabaster & Strike Cobalt"), Dark ("Midnight Obsidian & Strike Cobalt"), Dark Page, full-bleed unified-surface Start Screen (Light & Dark, progressively disclosing only actionable cold-launch rail items with SVG-icon `More templates…` and `Open a document…` controls), and the keyboard-accessible **WordStrike Help** dialog with uniform Help-tab modal dimming and uniform secondary button styling.
- **Automated E2E verification**: backed by headless `cargo test --locked -p wordcraft-ui-egui --test e2e_smoke` and live desktop `tests/e2e-smoke.ps1` (create/type/format/table/save/close/reopen `.docx`, tagged `%PDF` export, Help dialog, Light/Dark theme switching, and clean exit).

| Published image | Resolution | Capture source | SHA-256 |
| --- | --- | --- | --- |
| `docs/assets/wordstrike-workspace.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Light) | `11BA74DA3F378C4D6D506A568240EC8A7C067B60843202C7BD996E75F6FFF886` |
| `docs/assets/wordstrike-windows-frame.png` | 1280 × 860 | Live `wordstrike.exe --sample` (Light, integrated Windows frame, cursor off-window) | `2AEAB604CC6A2DCF56F616F148D54FD93B349AF03CF4E6A0E33EB0CAD11FA88A` |
| `docs/assets/wordstrike-editor-client.png` | 1280 × 860 | Live `wordstrike.exe --sample` (Dark, integrated Windows frame, cursor off-window) | `B3324296D78B1E5CABC4E10F2063EBF645A639D9AC1BE85AB1A7D90D5A6DBD90` |
| `docs/screenshots/wordstrike-light-1440.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Light, 1440 px) | `11BA74DA3F378C4D6D506A568240EC8A7C067B60843202C7BD996E75F6FFF886` |
| `docs/screenshots/wordstrike-dark-1440.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Dark, 1440 px) | `3CB9837C3E347DE93FC171F4CA3682C0985E7A903397F0F6762345E2AC0EC6EB` |
| `docs/screenshots/wordstrike-dark-page-1440.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Dark + Dark Page, 1440 px) | `A4DF138E0B4A236FE2B8C24F093D9A49644DBA2415D87DC267F3D0446BE4FB13` |
| `docs/screenshots/wordstrike-light-960.png` | 960 × 700 | `ui_shot` offscreen `wgpu` (Light, 960 px narrow) | `156D665941203B687A1D0ACEE68C620D4CB0B6739B9EC6A6ACB017A3DD8546EE` |
| `docs/screenshots/wordstrike-dark-960.png` | 960 × 700 | `ui_shot` offscreen `wgpu` (Dark, 960 px narrow) | `CA9D9C24F0FD619830B8E24BA2CE048A7CC2B4B089DC47BE3546F8805250DD4D` |
| `docs/screenshots/wordstrike-start-screen-light.png` | 1280 × 820 | `ui_shot` offscreen `wgpu` (Start Screen, Light) | `7F1CBA2661FA64A3BFFB92C1AB92E112659D0EBD662F00DF53BA1C89A5F7B441` |
| `docs/screenshots/wordstrike-start-screen-dark.png` | 1280 × 820 | `ui_shot` offscreen `wgpu` (Start Screen, Dark) | `389DA2E8FBD1F598ACC6AAA7F838042F0F083D29B2549ABDA98B75DC263F995A` |
| `docs/screenshots/wordstrike-help-dialog.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Help tab + Help & Shortcuts dialog) | `BE5B83324877EB7A81EDAB84F36315DB1629F5DEB854B464C0FD5B5136238631` |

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
