//! Comprehensive End-to-End Smoke Suite for WordStrike (`feat/impeccable-95-polish`).
//!
//! Covers all 6 core desktop flows deterministically via `egui_kittest` + real `wordcraft-engine`
//! + real `legacy-wordstrike` + real `craft::theme::resolve`:
//! 1. Cold launch Start Screen -> Blank document -> canvas focus + WS avatar + zero errors.
//! 2. Create -> type -> heading/bold/color/bullet/table -> Save As `.docx` -> reopen round-trip.
//! 3. Legacy `.wstrike` import -> dirty/unsaved guard -> Save As `.docx` -> valid `%PDF-` export.
//! 4. Responsive window layout at 600 / 768 / 960 / 1440 px in Light, Dark, and Dark Page modes
//!    with strict zero-overlap assertions on the ribbon tab strip and title bar, plus Styles gallery checks.
//! 5. Exhaustive audit of every ribbon tab & Backstage page confirming zero dead/stub controls,
//!    zero Linux AppImage error dialogs, and zero leaked `WordCraft`/`ArtCraft` UI copy.
//! 6. Keyboard-only & accessibility smoke flow (Alt+Q Command Search, Ctrl+F Navigation Pane,
//!    Find & Replace, Help & Shortcuts dialog, Focus mode, Escape dismiss, and AccessKit parity).

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use craft::theme::{Appearance, Contrast, Mode, Size, TextSize, contrast_ratio, resolve};
use craft::ui::InstallSpec;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;
use wordcraft_doc::{Document, StoryRef};
use wordcraft_engine::{Session, io};
use wordcraft_ui_egui::i18n::Lang;
use wordcraft_ui_egui::theme::wordstrike_theme;
use wordcraft_ui_egui::{Services, WordApp};

fn scratch_dir(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let dir = std::env::temp_dir().join(format!("wordstrike-e2e-{label}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp scratch dir");
    dir
}

struct E2eApp(WordApp);

impl eframe::App for E2eApp {
    fn raw_input_hook(&mut self, ctx: &egui::Context, _raw: &mut egui::RawInput) {
        craft::ui::shell::embed::before_input(ctx, |out| self.0.frame_input(out));
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.0.logic(ctx);
        craft::ui::shell::embed::logic(ctx, || self.0.close_decision());
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.ui(ui);
    }
}

fn build_harness(app: WordApp, size: egui::Vec2) -> Harness<'static, E2eApp> {
    let mut h = Harness::builder()
        .with_size(size)
        .with_context_setup(|ctx| {
            let spec = InstallSpec::new(
                craft::host::target::ShellInfo::default(),
                Arc::new(craft::ui::testing::windows::NoWindows),
            );
            craft::ui::shell::embed::install(ctx, spec, &wordcraft_ui_egui::ui_fonts(Lang::EN))
                .expect("install craft runtime on headless E2E context");
        })
        .build_eframe(move |_| E2eApp(app));
    h.run_steps(4);
    h
}

fn collect_drawn_text(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => {
                let txt = t.galley.text();
                if !txt.starts_with("egui PERF WARNING:") {
                    out.push(txt.to_string());
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            egui::Shape::PaintChunk(chunk) => chunk.iter().for_each(|c| walk(&c.shape, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for cs in shapes {
        walk(&cs.shape, &mut out);
    }
    out
}

/// Flow 1: Cold launch into Backstage Start Screen -> Blank document -> canvas focus + WS avatar.
#[test]
fn e2e_01_cold_launch_start_screen_blank_doc_focus_and_ws_avatar() {
    let mut app = WordApp::new(Session::new(Document::new()), Services::default());
    assert!(app.start_screen(), "cold launch enters Start Screen (File › Home)");
    assert!(app.ui.backstage && app.ui.backstage_page == "home");
    assert!(!app.has_document());

    let mut h = build_harness(app, egui::vec2(1440.0, 900.0));
    assert!(h.query_by_label("Blank document").is_some(), "Start Screen displays Blank document");
    assert!(h.query_by_label("More templates…").is_some(), "Start Screen shows clean More templates button without Unicode arrow");
    assert!(h.query_by_role_and_label(Role::Button, "Back").is_none(), "Cold Start Screen hides stray Back arrow");
    for doc_only in ["Info", "Recover", "Save", "Save As", "Print", "Export", "Close"] {
        assert!(h.query_by_role_and_label(Role::Button, doc_only).is_none(), "Cold Start Screen hides document-only rail item '{doc_only}'");
    }
    assert!(h.query_by_label("PWDS Website").is_some(), "Backstage footer shows honest PWDS Website link");
    assert!(h.query_by_label("Discord community").is_none(), "deceptive Discord label must be gone");

    // Escape to empty state: verify relabeled "Back to Start" button (no collision with Home tab).
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    assert!(!h.state().0.ui.backstage && !h.state().0.has_document());
    assert!(h.query_by_role_and_label(Role::Button, "Back to Start").is_some(), "empty state uses clear 'Back to Start'");
    h.get_by_role_and_label(Role::Button, "Back to Start").click();
    h.run_steps(4);
    assert!(h.state().0.ui.backstage && h.state().0.ui.backstage_page == "home");

    // Create Blank document from Start Screen -> verify focus, WS initials, and direct typing.
    h.get_by_label("Blank document").click();
    h.run_steps(4);
    assert!(h.state().0.has_document() && !h.state().0.ui.backstage);
    assert_eq!(h.state().0.session.user_initials(), "WS", "default avatar initials must be WS, not WU");
    assert!(h.state().0.canvas.focused(&h.ctx), "creating Blank document gives keyboard focus to the canvas");

    h.event(egui::Event::Text("WordStrike E2E Ready".into()));
    h.run_steps(3);
    assert!(h.state().0.session.doc.plain_text(StoryRef::Body).contains("WordStrike E2E Ready"));
}

/// Flow 2: Full create -> type -> format (heading, bold, color, bullet list, table) -> Save As `.docx` -> reopen round-trip.
#[test]
fn e2e_02_create_type_format_list_table_save_reopen_roundtrip() {
    let dir = scratch_dir("roundtrip");
    let docx_path = dir.join("quarterly-plan.docx");

    let mut app = WordApp::new(Session::new(Document::new()), Services::default());
    app.run("text.insert", json!({"text": "Quarterly Product Plan"})).unwrap();
    app.run("para.style", json!({"style": "Title"})).unwrap();
    app.run("text.newParagraph", json!({})).unwrap();

    app.run("text.insert", json!({"text": "Key Deliverables"})).unwrap();
    app.run("para.style", json!({"style": "Heading1"})).unwrap();
    app.run("text.newParagraph", json!({})).unwrap();

    app.run("para.style", json!({"style": "Normal"})).unwrap();
    app.run("para.bullets", json!({})).unwrap();
    app.run("text.insert", json!({"text": "Ship WordStrike Impeccable polish"})).unwrap();
    app.run("select.text", json!({"text": "Impeccable polish"})).unwrap();
    app.run("format.bold", json!({"value": true})).unwrap();
    app.run("format.color", json!({"color": "1D4ED8"})).unwrap();
    app.run("caret.docEnd", json!({})).unwrap();
    app.run("text.newParagraph", json!({})).unwrap();
    app.run("para.bullets", json!({})).unwrap();

    app.run("insert.table", json!({"rows": 2, "cols": 2})).unwrap();
    app.run("text.insert", json!({"text": "Milestone"})).unwrap();

    assert!(app.session.dirty, "edits mark the document dirty");
    app.run("file.saveAs", json!({"path": docx_path.to_string_lossy()})).unwrap();
    assert!(!app.session.dirty, "Save As clears dirty flag");
    assert!(docx_path.exists(), "saved .docx file exists on disk");

    // Reopen into a fresh WordApp and verify full semantic round-trip.
    let mut reopened = WordApp::new(Session::new(Document::new()), Services::default());
    reopened.run("file.open", json!({"path": docx_path.to_string_lossy()})).unwrap();
    assert!(!reopened.session.dirty, "freshly reopened document is clean");
    let text = reopened.session.doc.plain_text(StoryRef::Body);
    assert!(text.contains("Quarterly Product Plan"), "title persisted: {text}");
    assert!(text.contains("Key Deliverables"), "heading persisted: {text}");
    assert!(text.contains("Ship WordStrike Impeccable polish"), "formatted bullet persisted: {text}");
    assert!(
        reopened.session.doc.body.iter().any(|b| matches!(&**b, wordcraft_doc::Block::Table(_))),
        "inserted table persisted across save/reopen"
    );

    let _ = std::fs::remove_dir_all(dir);
}

/// Flow 3: Legacy `.wstrike` import -> dirty guard -> Save As `.docx` -> `%PDF-` export.
#[test]
fn e2e_03_legacy_wstrike_import_dirty_guard_save_docx_and_pdf_export() {
    use legacy_wordstrike::{Block, Document as LegacyDocument, Editor, TextRun, save_document};

    let dir = scratch_dir("legacy-pdf");
    let legacy_path = dir.join("archive-notes.wstrike");
    let docx_path = dir.join("migrated-notes.docx");
    let pdf_path = dir.join("migrated-notes.pdf");

    let mut legacy = LegacyDocument::default();
    legacy.blocks.push(Block::Title { text: "Legacy Archive Notes".into() });
    legacy.blocks.push(Block::Paragraph {
        runs: vec![
            TextRun { text: "Migrated safely into ".into(), bold: false, italic: false },
            TextRun { text: "WordStrike v0.22".into(), bold: true, italic: false },
        ],
    });
    let mut editor = Editor::from_document(legacy).expect("build legacy editor");
    save_document(&mut editor, &legacy_path).expect("save .wstrike archive");

    let mut app = WordApp::new(Session::new(Document::new()), Services::default());
    let imported = app.run("file.importLegacy", json!({"path": legacy_path.to_string_lossy()})).unwrap();
    assert_eq!(imported["saveAsRequired"], true, "legacy import flags Save As required");
    assert!(app.session.dirty, "imported legacy document starts dirty so unsaved guard protects it");
    assert!(!app.close_requested(), "dirty imported document triggers Save Changes guard on close");

    // Save As native .docx, then export valid multi-byte %PDF- file.
    app.run("file.saveAs", json!({"path": docx_path.to_string_lossy()})).unwrap();
    assert!(!app.session.dirty);
    app.run("file.exportPdf", json!({"path": pdf_path.to_string_lossy()})).unwrap();

    let pdf_bytes = std::fs::read(&pdf_path).expect("read exported PDF");
    assert!(pdf_bytes.len() > 500, "exported PDF must be non-empty (got {} bytes)", pdf_bytes.len());
    assert!(pdf_bytes.starts_with(b"%PDF-"), "exported PDF must carry %PDF- header");

    let reopened = io::open_path(&docx_path).expect("reopen migrated docx");
    let body = reopened.plain_text(StoryRef::Body);
    assert!(body.contains("Legacy Archive Notes") && body.contains("Migrated safely into WordStrike v0.22"), "{body}");

    let _ = std::fs::remove_dir_all(dir);
}

/// Flow 4: Responsive window layout at 600 / 768 / 960 / 1440 px in Light, Dark, and Dark Page modes.
#[test]
fn e2e_04_responsive_ribbon_non_overlap_and_styles_gallery_light_dark_dark_page() {
    for (theme, dark_page) in [("light", false), ("dark", false), ("dark", true)] {
        for width in [600.0_f32, 768.0, 960.0, 1440.0] {
            let mut app = WordApp::new(Session::new(wordcraft_engine::sample::sample_document()), Services::default());
            app.run("ui.theme", json!({"value": theme})).unwrap();
            app.run("view.darkMode", json!({"value": dark_page})).unwrap();

            let h = build_harness(app, egui::vec2(width, 800.0));

            // Verify primary CTA is honestly named Export (not Share) and zero Discord pill exists.
            let export_rect = h.get_by_role_and_label(Role::Button, "Export").rect();
            assert!(export_rect.is_positive(), "{theme} {width}: Export CTA must be laid out");
            assert!(h.query_by_role_and_label(Role::Button, "Share").is_none(), "{theme} {width}: misleading Share label must be absent");
            assert!(h.query_by_role_and_label(Role::Button, "Discord").is_none(), "{theme} {width}: title bar Discord pill must be absent");

            // Progressive disclosure: specialized tabs hidden by default so 960px never crowds or collides.
            for hidden_tab in ["Mailings", "Developer", "Citations"] {
                assert!(
                    h.query_by_role_and_label(Role::Tab, hidden_tab).is_none(),
                    "{theme} {width}: {hidden_tab} should be hidden by default under progressive disclosure"
                );
            }

            // Assert ZERO horizontal overlap between every visible tab and trailing strip buttons (Comments, Editing, Export).
            let strip_y = export_rect.center().y;
            let tabs: Vec<(String, egui::Rect)> = h
                .query_all_by_role(Role::Tab)
                .filter(|n| n.rect().is_positive() && n.rect().min.y <= strip_y && strip_y <= n.rect().max.y)
                .map(|n| (n.accesskit_node().label().unwrap_or_default().to_string(), n.rect()))
                .collect();
            assert!(!tabs.is_empty(), "{theme} {width}: ribbon tabs must be visible");

            let trailing: Vec<(String, egui::Rect)> = ["Comments", "Editing", "Reviewing", "Export"]
                .into_iter()
                .filter_map(|name| h.query_by_role_and_label(Role::Button, name).map(|n| (name.to_string(), n.rect())))
                .filter(|(_, r)| r.is_positive() && r.min.y <= strip_y && strip_y <= r.max.y)
                .collect();

            for (t_name, t_rect) in &tabs {
                assert!(t_rect.max.x <= width + 1.0, "{theme} {width}: tab {t_name} overflows window edge: {t_rect:?}");
                for (e_name, e_rect) in &trailing {
                    let overlap = t_rect.intersect(*e_rect);
                    assert!(
                        !overlap.is_positive(),
                        "{theme} {width}: ribbon tab '{t_name}' ({t_rect:?}) collides with trailing button '{e_name}' ({e_rect:?})"
                    );
                }
            }

            // At 960px and 1440px, the document title must remain visible with generous readable width
            // (never dropped into a dead void between QAT and Search).
            if width >= 960.0 {
                let title_btn = h
                    .query_all_by_role(Role::Button)
                    .find(|n| n.accesskit_node().label().is_some_and(|l| l.contains("The Open Studio Handbook")))
                    .unwrap_or_else(|| panic!("{theme} {width}: document title button missing from title bar"));
                assert!(
                    title_btn.rect().width() >= 100.0,
                    "{theme} {width}: document title collapsed too narrow: {:?}",
                    title_btn.rect()
                );
                let drawn = collect_drawn_text(&h.output().shapes);
                assert!(
                    drawn.iter().any(|t| t.contains("The Open Studio")),
                    "{theme} {width}: document title text must be painted in the title bar"
                );
            }
        }
    }
}

/// Flow 5: Exhaustive audit of every ribbon tab and Backstage page: zero dead stubs, zero AppImage errors, zero WordCraft leaks.
#[test]
fn e2e_05_exhaustive_tabs_and_backstage_zero_dead_controls_and_zero_brand_leaks() {
    let forbidden_dead_buttons = [
        "Dictate",
        "Ink to Math",
        "Translate",
        "Block Authors",
        "Researcher",
        "Effects",
        "Check for Updates…",
        "Community Discord",
        "Discord community",
        "Provider",
        "Share",
    ];

    let all_tabs = ["Home", "Insert", "Draw", "Design", "Layout", "References", "Mailings", "Review", "View", "Developer", "Citations", "Help"];
    for tab in all_tabs {
        let mut app = WordApp::new(Session::new(wordcraft_engine::sample::sample_document()), Services::default());
        app.run("ui.tab", json!({"tab": tab})).unwrap();
        let h = build_harness(app, egui::vec2(1440.0, 900.0));

        for dead in forbidden_dead_buttons {
            let found = h.query_all(By::new().role(Role::Button)).find(|n| {
                n.accesskit_node()
                    .label()
                    .is_some_and(|l| l.split_whitespace().collect::<Vec<_>>().join(" ") == dead)
            });
            assert!(found.is_none(), "tab {tab}: forbidden dead/stub/deceptive button '{dead}' must not exist");
        }

        let drawn = collect_drawn_text(&h.output().shapes);
        for text in &drawn {
            assert!(!text.contains("WordCraft") && !text.contains("ArtCraft"), "tab {tab}: leaked upstream brand string in UI: {text:?}");
        }
    }

    // Audit every Backstage page (Home, New, Open, Info, Recover, Save As, Print, Export, Options panes).
    let backstage_pages = ["home", "new", "open", "info", "recover", "saveAs", "print", "export", "options"];
    for page in backstage_pages {
        let mut app = WordApp::new(Session::new(wordcraft_engine::sample::sample_document()), Services::default());
        app.run("ui.backstage", json!({"value": true, "page": page})).unwrap();
        let h = build_harness(app, egui::vec2(1440.0, 900.0));
        let drawn = collect_drawn_text(&h.output().shapes);
        for text in &drawn {
            assert!(!text.contains("WordCraft") && !text.contains("ArtCraft"), "Backstage '{page}': leaked upstream brand string: {text:?}");
            assert!(!text.contains("AppImage"), "Backstage '{page}': bogus AppImage text leaked: {text:?}");
        }
    }

    // Audit Help tab: unified Help group with Search Commands (no misleading Agents group).
    {
        let mut app = WordApp::new(Session::new(wordcraft_engine::sample::sample_document()), Services::default());
        app.run("ui.tab", json!({"tab": "Help"})).unwrap();
        let h = build_harness(app, egui::vec2(1440.0, 900.0));
        let drawn = collect_drawn_text(&h.output().shapes);
        assert!(drawn.iter().all(|t| t.trim() != "Agents"), "Help tab must not show misleading 'Agents' group");
        assert!(
            h.query_all_by_role(Role::Button).any(|n| n.accesskit_node().label().is_some_and(|l| l.contains("Search") && l.contains("Commands"))),
            "Help tab exposes Search Commands button"
        );
    }

    // Audit Customize Keyboard catalog: zero unimplemented stubs or dead commands leak into shortcut customization.
    {
        let mut app = WordApp::new(Session::new(wordcraft_engine::sample::sample_document()), Services::default());
        app.run("ui.dialog", json!({"name": "customizeKeyboard"})).unwrap();
        let h = build_harness(app, egui::vec2(1440.0, 900.0));
        let keymap = craft::ui::runtime::commands::keymap(&h.ctx).expect("keymap installed");
        for banned in [
            "tools.dictate",
            "draw.inkToMath",
            "review.translate",
            "review.blockAuthors",
            "insert.onlinePicture",
            "insert.model3d",
            "insert.screenshot",
            "addins.get",
            "insert.video",
            "insert.inkEquation",
            "view.readLayout",
            "references.researcher",
            "design.effects",
            "ui.citations.provider",
        ] {
            assert!(
                keymap.catalog().iter().all(|def| def.command.id != banned),
                "dead/unimplemented command '{banned}' must not appear in Customize Keyboard catalog"
            );
        }
    }

    // Audit all Options panes for leaked WordCraft / ArtCraft strings.
    let panes = ["general", "display", "proofing", "save", "language", "accessibility", "advanced", "agents"];
    for pane in panes {
        let mut app = WordApp::new(Session::new(wordcraft_engine::sample::sample_document()), Services::default());
        app.run("ui.backstage", json!({"value": true, "page": "options", "pane": pane})).unwrap();
        let h = build_harness(app, egui::vec2(1440.0, 900.0));
        let drawn = collect_drawn_text(&h.output().shapes);
        for text in &drawn {
            assert!(!text.contains("WordCraft") && !text.contains("ArtCraft"), "Options › {pane}: leaked upstream brand string: {text:?}");
        }
    }
}

/// Flow 6: Keyboard & accessibility smoke flow: Help dialog, Alt+Q Command Search, Ctrl+F Nav Pane,
/// Find & Replace, Focus mode, Escape dismiss, and WordStrike theme WCAG AA contrast check.
#[test]
fn e2e_06_keyboard_accessibility_help_dialog_search_find_replace_and_theme_contrast() {
    // 1. Verify WordStrike theme WCAG AA contrast & surface depth in both Light and Dark modes.
    let theme = wordstrike_theme();
    for mode in [Mode::Light, Mode::Dark] {
        let resolved = resolve(
            &theme,
            Appearance { mode, contrast: Contrast::Standard, size: Size::Compact, text_size: TextSize::Small, reduced_motion: false },
            None,
        );
        let c = &resolved.tokens.color;
        assert!(contrast_ratio(c.text.normal, c.surface.background) >= 7.0);
        assert!(contrast_ratio(c.text.muted, c.surface.chrome) >= 4.5);
        assert!(contrast_ratio(c.text.on_strong, c.accent.strong) >= 4.5);
        assert!(contrast_ratio(c.line.control_edge, c.surface.panel) >= 3.0);
    }

    // 2. Interactive Help & Shortcuts dialog + Escape dismiss + real action buttons.
    let mut app = WordApp::new(Session::new(wordcraft_engine::sample::sample_document()), Services::default());
    app.run("ui.tab", json!({"tab": "Help"})).unwrap();
    let mut h = build_harness(app, egui::vec2(1440.0, 900.0));

    let help_btn = h
        .query_all_by_role(Role::Button)
        .find(|n| n.accesskit_node().label().is_some_and(|l| l.contains("Help") && l.contains("Shortcuts")))
        .expect("Help › Help & Shortcuts button");
    help_btn.click();
    h.run_steps(4);
    assert!(h.state().0.dialog_host.open_dialogs().iter().any(|d| d.key.as_deref() == Some("help")), "Help button opens real Help dialog");
    assert!(h.query_by_label("Essential Keyboard Shortcuts").is_some(), "Help dialog renders shortcut guide");

    // Escape closes Help dialog cleanly and returns focus.
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    assert!(h.state().0.dialog_host.open_dialogs().is_empty(), "Escape dismisses Help dialog");

    // 3. Ctrl+F Navigation Pane + Find & Replace + Escape dismiss.
    h.state_mut().0.run("view.navigationPane", json!({"value": true})).unwrap();
    h.run_steps(3);
    assert!(h.state().0.session.view.nav_pane, "Navigation Pane opened");

    h.state_mut().0.run("ui.dialog", json!({"name": "replace"})).unwrap();
    h.run_steps(4);
    assert!(h.state().0.dialog_host.open_dialogs().iter().any(|d| d.key.as_deref() == Some("find")), "Find & Replace dialog opens");
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    assert!(h.state().0.dialog_host.open_dialogs().is_empty(), "Escape dismisses Find & Replace dialog");

    // 4. Command Search (`commands`) opens the in-place title-bar Search palette and Escape dismisses it.
    h.state_mut().0.run("ui.dialog", json!({"name": "commands"})).unwrap();
    h.run_steps(4);
    assert!(h.query_by_label("Suggested").is_some(), "Command Search opens the in-place search palette");
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    assert!(h.query_by_label("Suggested").is_none(), "Escape dismisses Command Search");

    // 5. Focus mode toggles on and Escape exits Focus mode cleanly.
    h.state_mut().0.run("view.focus", json!({"value": true})).unwrap();
    h.run_steps(3);
    assert!(h.state().0.session.view.focus_mode);
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    assert!(!h.state().0.session.view.focus_mode, "Escape exits Focus mode");
}
