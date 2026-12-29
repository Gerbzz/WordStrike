# WordStrike screenshot provenance

## Current desktop & offscreen captures (`v0.22.0`, 29 December 2026)

All published screenshots under `docs/assets/` and `docs/screenshots/` were captured directly from the rebuilt `v0.22.0` WordStrike workspace (`wordstrike.exe` live Windows `eframe`/`wgpu` desktop window and headless offscreen `wgpu` `ui_shot` example) with zero post-processing, raster overlays, or mockups.

- **Document fixture**: WordStrike's built-in self-authored sample document (*The Open Studio Handbook*, bundled SIL OFL `Inter` font) and cold-launch Start Screen (`File › Home`). No personal or third-party files were used.
- **Visual checks verified**: integrated single-bar Windows title bar (no stacked OS chrome), `WS` profile badge, single-CTA `Export` accent discipline, 10-tab progressive-disclosure ribbon with zero overlap at 960 px and 1440 px, unclipped Styles gallery previews (`Normal`, `No Spacing`, `Heading 1`), Light ("Editorial Alabaster & Strike Cobalt"), Dark ("Midnight Obsidian & Strike Cobalt"), Dark Page, Start Screen (Light & Dark), and the keyboard-accessible **WordStrike Help** dialog.
- **Automated E2E verification**: backed by headless `cargo test --locked -p wordcraft-ui-egui --test e2e_smoke` and live desktop `tests/e2e-smoke.ps1` (create/type/format/table/save/close/reopen `.docx`, tagged `%PDF` export, Help dialog, Light/Dark theme switching, and clean exit).

| Published image | Resolution | Capture source | SHA-256 |
| --- | --- | --- | --- |
| `docs/assets/wordstrike-workspace.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Light) | `08C182CD3747C968579BD5F598E109DF59E0FE17A9BB9B2ADF22111B26E4356E` |
| `docs/assets/wordstrike-windows-frame.png` | 1280 × 860 | Live `wordstrike.exe --sample` (Light, integrated Windows frame) | `B4CF6D0F4CF29374211E8D3FDC1313E9458902D4DA055F3D89F0BC1E8D6555C6` |
| `docs/assets/wordstrike-editor-client.png` | 1280 × 860 | Live `wordstrike.exe --sample` (Dark, integrated Windows frame) | `4423578BE346D427DF1B14E82CB6000B50F93C6BA083F30C49C55D19E2056B4C` |
| `docs/screenshots/wordstrike-light-1440.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Light, 1440 px) | `070443867CF5BFAC78CAAE62F1FA917671EA2CE6C7EA9F29D66366FA5011BBC9` |
| `docs/screenshots/wordstrike-dark-1440.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Dark, 1440 px) | `9EBF054FFA25235186A5FD55969A14A92C9337CAB782B1EB0FA8413776AC20B6` |
| `docs/screenshots/wordstrike-dark-page-1440.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Dark + Dark Page, 1440 px) | `9A5725148D7E558E727464E0D9C40E0B67DDCA3EAD7E15F7B708E8B97DDD28D2` |
| `docs/screenshots/wordstrike-light-960.png` | 960 × 700 | `ui_shot` offscreen `wgpu` (Light, 960 px narrow) | `0009C363674E621125AD88600BCDD979F4691DAD2B997261E054DA6CAFAB5125` |
| `docs/screenshots/wordstrike-dark-960.png` | 960 × 700 | `ui_shot` offscreen `wgpu` (Dark, 960 px narrow) | `EC6828E95DC9B009940F72E628EF5E8EEF1D13915F2F2D3CD820E2C85EF8B417` |
| `docs/screenshots/wordstrike-start-screen-light.png` | 1280 × 820 | `ui_shot` offscreen `wgpu` (Start Screen, Light) | `B564F0254D9E0A18003A056A3DAA0CF38313AE05DFA6892693E00F7C43C7542F` |
| `docs/screenshots/wordstrike-start-screen-dark.png` | 1280 × 820 | `ui_shot` offscreen `wgpu` (Start Screen, Dark) | `377B4FD689E76BE0EEB8436CFB93A20ADAFBDF3B306120BA2E0C457DBBAA30E0` |
| `docs/screenshots/wordstrike-help-dialog.png` | 1440 × 900 | `ui_shot` offscreen `wgpu` (Help tab + Help & Shortcuts dialog) | `70A6DD889A7D49380AACF83BD2F21C75C50E3FA1C4445CE9E2A78ECC29BD5570` |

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
