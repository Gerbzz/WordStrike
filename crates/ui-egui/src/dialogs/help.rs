//! WordStrike Help & Keyboard Shortcuts dialog (`ui.dialog {"name": "help"}`).

use egui::{Context, Ui};
use serde_json::{Value, json};

use craft::behavior::ColumnWidth;
use craft::theme::Variant;
use craft::ui::buttons::Button;
use craft::ui::contract::{Gap, Props as _, Show as _, ShowContainer as _, clicked};
use craft::ui::dialog::{Dialog, DialogId, DialogResult, DialogStack, StackDialog, dialog_id};
use craft::ui::display::{Divider, Shade, Text};
use craft::ui::layout_components::{Grid, Row, Stack};
use craft::ui::runtime::env::Label;
use craft::ui::sections::{DialogRole, FooterButton};
use craft::ui::style::TypeRole;

use super::host::{DialogHooks, Settle, open_with};
use crate::WordApp;

/// What an interactive button inside the Help dialog asked to open after closing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HelpAction {
    Commands,
    Keyboard,
    About,
}

/// Essential keyboard shortcuts shown in the Help quick reference.
const SHORTCUTS: [(&str, &str); 10] = [
    ("Ctrl+N", "Create a new blank document"),
    ("Ctrl+O", "Open an existing document (.docx, .doc, .rtf, .odt, .md, .wstrike)"),
    ("Ctrl+S", "Save the current document"),
    ("Ctrl+P", "Open Print preview and PDF export"),
    ("Ctrl+Z / Ctrl+Y", "Undo or redo your last edit"),
    ("Ctrl+B / Ctrl+I / Ctrl+U", "Toggle Bold, Italic, or Underline"),
    ("Ctrl+F", "Search inside the document (Navigation Pane)"),
    ("Ctrl+H", "Find and Replace text"),
    ("Alt+Q", "Search any WordStrike command"),
    ("Alt / Esc", "Show ribbon KeyTips, or dismiss menus and dialogs"),
];

const SHORTCUT_COLUMNS: [ColumnWidth; 2] = [ColumnWidth::Content, ColumnWidth::fill(1.0)];

/// Opens the Help & Keyboard Shortcuts dialog (`"help"`).
pub(crate) fn open(app: &mut WordApp, name: &str, _params: &Value, parent: Option<DialogId>) -> Option<DialogId> {
    if name != "help" {
        return None;
    }
    Some(open_with(app, parent, HelpDialog { follow_up: None }, DialogHooks { prepare: None, settle: settle_help }))
}

fn settle_help(app: &mut WordApp, _ctx: &Context, id: DialogId) -> Settle {
    let Some(res) = app.dialog_host.take_by_id::<HelpDialog>(id) else {
        return Settle::Keep;
    };
    if let DialogResult::Ok(Some(action)) = res {
        let dialog = match action {
            HelpAction::Commands => "commands",
            HelpAction::Keyboard => "customizeKeyboard",
            HelpAction::About => "about",
        };
        let _ = app.run("ui.dialog", json!({"name": dialog}));
    }
    Settle::Done
}

pub(crate) struct HelpDialog {
    follow_up: Option<HelpAction>,
}

impl StackDialog for HelpDialog {
    type Result = Option<HelpAction>;

    fn id(&self) -> DialogId {
        dialog_id("help")
    }

    fn key(&self) -> Option<&str> {
        Some("help")
    }

    fn show(&mut self, ui: &mut Ui, _stack: &DialogStack) -> Option<DialogResult<Option<HelpAction>>> {
        let mut chosen: Option<HelpAction> = None;
        let shown = Dialog::new(tl!("WordStrike Help").to_string())
            .buttons([FooterButton::new(tl!("Close").to_string(), DialogRole::Accept)])
            .show(ui, |ui, _| {
                Stack::new().gap(Gap::Section).show(ui, |ui, _| {
                    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
                        Text::new(Label::from(tl!("Getting Started").to_string())).role(TypeRole::Heading).show(ui);
                        Text::new(Label::from(
                            tl!("Create or open documents from File, format structure with Home › Styles, and export clean PDFs or Word documents from Export.")
                                .to_string(),
                        ))
                        .shade(Shade::Muted)
                        .show(ui);
                        Text::new(Label::from(
                            tl!("Specialized tabs (Mailings, Developer, and Citations) can be enabled anytime in File › Options › Customize Ribbon.")
                                .to_string(),
                        ))
                        .shade(Shade::Muted)
                        .show(ui);
                    });

                    Divider::horizontal().show(ui);

                    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
                        Text::new(Label::from(tl!("Essential Keyboard Shortcuts").to_string())).role(TypeRole::Heading).show(ui);
                        Grid::new(&SHORTCUT_COLUMNS).gap(Gap::Item).show(ui, |ui, _| {
                            for (keys, desc) in SHORTCUTS {
                                Text::new(Label::from(keys.to_string())).role(TypeRole::BodyStrong).show(ui);
                                Text::new(Label::from(tl!(desc).to_string())).shade(Shade::Muted).show(ui);
                            }
                        });
                    });

                    Divider::horizontal().show(ui);

                    Row::new().gap(Gap::Item).show(ui, |ui, _| {
                        if clicked(&Button::new(tl!("Search Commands…").to_string()).id_salt("help-commands").show(ui)) {
                            chosen = Some(HelpAction::Commands);
                        }
                        if clicked(&Button::new(tl!("Customize Keyboard…").to_string()).id_salt("help-keyboard").show(ui)) {
                            chosen = Some(HelpAction::Keyboard);
                        }
                        if clicked(&Button::new(tl!("About WordStrike").to_string()).variant(Variant::GHOST).id_salt("help-about").show(ui)) {
                            chosen = Some(HelpAction::About);
                        }
                    });
                });
            });
        if chosen.is_some() {
            self.follow_up = chosen;
            return Some(DialogResult::Ok(self.follow_up.take()));
        }
        shown.output.closed.map(|_| DialogResult::Ok(self.follow_up.take()))
    }
}
