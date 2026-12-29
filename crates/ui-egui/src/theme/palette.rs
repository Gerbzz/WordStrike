//! WordStrike's dedicated Light and Dark studio palette ("Editorial Cobalt & Slate").
//!
//! Replaces the generic flat gray ArtCraft/Word defaults with distinct tonal depth across
//! canvas, chrome, ribbon band, and elevated panels while meeting WCAG AA contrast floors
//! across text, captions, accents, and control borders in both modes.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use craft::theme::{
    ColorToken, ContrastIntent, ModePins, ModeSeeds, Pins, Rgba, Seeds, ShapeSeed, Status, ThemeDef, ThemeId, Variants,
};

/// Cached WordStrike theme definition so `RootEnv::library_theme` reuses the same `Arc` identity.
static WORDSTRIKE_THEME: OnceLock<Arc<ThemeDef>> = OnceLock::new();

/// Returns WordStrike's first-class studio theme (Light + Dark).
pub fn wordstrike_theme() -> Arc<ThemeDef> {
    Arc::clone(WORDSTRIKE_THEME.get_or_init(|| Arc::new(build_theme())))
}

fn build_theme() -> ThemeDef {
    let id = ThemeId::parse("wordstrike.studio").unwrap_or_else(|_| ThemeId::suite_default());
    ThemeDef {
        id,
        name: "WordStrike".to_string(),
        version: 1,
        seeds: Seeds {
            // Cool editorial slate neutral seed; PWDS Strike Cobalt accent; Ember warn.
            neutral: Rgba::rgb(0x4A, 0x55, 0x68),
            accent: Rgba::rgb(0x25, 0x63, 0xEB),
            status: Status {
                good: Rgba::rgb(0x16, 0x80, 0x4E),
                warn: Rgba::rgb(0xD9, 0x5B, 0x16),
                bad: Rgba::rgb(0xDC, 0x26, 0x26),
                info: Rgba::rgb(0x25, 0x63, 0xEB),
            },
        },
        mode_seeds: ModeSeeds::default(),
        shape: Some(ShapeSeed {
            radius: None,
            radius_offset: None,
            button_radius: Some(5.0),
            edge: None,
            knob: None,
            wells: None,
        }),
        variants: Variants::Both,
        pins: ModePins { light: light_pins(), dark: dark_pins() },
        high_contrast: ModePins::default(),
        contrast_intent: ContrastIntent::Standard,
        icon_pack: None,
        apps: BTreeMap::new(),
    }
}

/// Light mode: Editorial Alabaster & Strike Cobalt — crisp figure-ground separation between
/// cool-slate desk canvas, tinted top chrome, airy ribbon band, and pure-white document sheets.
fn light_pins() -> Pins {
    use ColorToken as T;
    Pins::from_iter([
        // Tinted architectural surfaces (distinct depth steps, never flat undifferentiated gray).
        (T::SurfaceCanvas, Rgba::rgb(0xDC, 0xE2, 0xEC)),
        (T::SurfaceChrome, Rgba::rgb(0xE8, 0xED, 0xF5)),
        (T::SurfaceBackground, Rgba::rgb(0xF4, 0xF7, 0xFB)),
        (T::SurfacePanel, Rgba::rgb(0xFF, 0xFF, 0xFF)),
        (T::SurfaceRaised, Rgba::rgb(0xFF, 0xFF, 0xFF)),
        (T::SurfaceSunken, Rgba::rgb(0xEB, 0xF0, 0xF7)),
        (T::SurfaceTitle, Rgba::rgb(0xE8, 0xED, 0xF5)),
        // High-legibility ink ladder (muted/faint/disabled meet strict legibility expectations).
        (T::TextNormal, Rgba::rgb(0x11, 0x18, 0x27)),
        (T::TextMuted, Rgba::rgb(0x33, 0x41, 0x55)),
        (T::TextFaint, Rgba::rgb(0x47, 0x55, 0x69)),
        (T::TextDisabled, Rgba::rgb(0x64, 0x74, 0x8B)),
        (T::TextOnAccent, Rgba::rgb(0xFF, 0xFF, 0xFF)),
        (T::TextOnStrong, Rgba::rgb(0xFF, 0xFF, 0xFF)),
        // Crisp cool-slate rules & accessible >= 3.5:1 control edges.
        (T::LineBorder, Rgba::rgb(0xC5, 0xCF, 0xDF)),
        (T::LineDivider, Rgba::rgb(0xD3, 0xDC, 0xE8)),
        (T::LineControlEdge, Rgba::rgb(0x64, 0x74, 0x8B)),
        (T::LineFocus, Rgba::rgb(0x1D, 0x4E, 0xD8)),
        // Strike Cobalt accent & deep Backstage brand rail.
        (T::AccentSolid, Rgba::rgb(0x1D, 0x4E, 0xD8)),
        (T::AccentHover, Rgba::rgb(0x1A, 0x44, 0xBE)),
        (T::AccentPressed, Rgba::rgb(0x15, 0x38, 0x9E)),
        (T::AccentStrong, Rgba::rgb(0x18, 0x42, 0xB8)),
        (T::AccentStrongHover, Rgba::rgb(0x14, 0x37, 0x9C)),
        (T::AccentStrongPressed, Rgba::rgb(0x10, 0x2C, 0x80)),
        (T::AccentSoft, Rgba::rgb(0xDB, 0xE6, 0xFC)),
        (T::AccentBorder, Rgba::rgb(0x93, 0xB4, 0xF5)),
        (T::AccentText, Rgba::rgb(0x16, 0x3D, 0xA8)),
        // Harmonized cobalt-tinted interaction states.
        (T::StateHover, Rgba::rgb(0xDC, 0xE4, 0xF2)),
        (T::StatePressed, Rgba::rgb(0xCB, 0xD6, 0xEA)),
        (T::StateSelected, Rgba::rgb(0xD4, 0xE2, 0xFA)),
        (T::StateSelectedHover, Rgba::rgb(0xC3, 0xD6, 0xF8)),
    ])
}

/// Dark mode: Midnight Obsidian & Strike Cobalt — deep slate-obsidian workspace anchored to
/// PWDS brand surfaces with luminous sky-cobalt accents and crisp off-white legibility.
fn dark_pins() -> Pins {
    use ColorToken as T;
    Pins::from_iter([
        // Stepped midnight-obsidian surfaces (genuine visual depth across canvas, chrome, ribbon, panels).
        (T::SurfaceCanvas, Rgba::rgb(0x0C, 0x10, 0x18)),
        (T::SurfaceChrome, Rgba::rgb(0x13, 0x19, 0x26)),
        (T::SurfaceBackground, Rgba::rgb(0x19, 0x21, 0x30)),
        (T::SurfacePanel, Rgba::rgb(0x1F, 0x29, 0x3B)),
        (T::SurfaceRaised, Rgba::rgb(0x27, 0x34, 0x4B)),
        (T::SurfaceSunken, Rgba::rgb(0x10, 0x16, 0x22)),
        (T::SurfaceTitle, Rgba::rgb(0x13, 0x19, 0x26)),
        // Calm warm off-white ink ladder with WCAG AA+ contrast on every dark surface.
        (T::TextNormal, Rgba::rgb(0xF1, 0xF5, 0xF9)),
        (T::TextMuted, Rgba::rgb(0xCB, 0xD5, 0xE1)),
        (T::TextFaint, Rgba::rgb(0x98, 0xA8, 0xBE)),
        (T::TextDisabled, Rgba::rgb(0x6E, 0x7E, 0x96)),
        (T::TextOnAccent, Rgba::rgb(0x0B, 0x12, 0x20)),
        (T::TextOnStrong, Rgba::rgb(0xFF, 0xFF, 0xFF)),
        // Refined midnight borders & >= 3.5:1 control edges.
        (T::LineBorder, Rgba::rgb(0x2D, 0x3A, 0x52)),
        (T::LineDivider, Rgba::rgb(0x26, 0x32, 0x47)),
        (T::LineControlEdge, Rgba::rgb(0x6F, 0x83, 0xA3)),
        (T::LineFocus, Rgba::rgb(0x60, 0xA5, 0xFA)),
        // Luminous sky-cobalt icons/rings + deep royal-cobalt primary fill & Backstage rail.
        (T::AccentSolid, Rgba::rgb(0x60, 0xA5, 0xFA)),
        (T::AccentHover, Rgba::rgb(0x7C, 0xB8, 0xFC)),
        (T::AccentPressed, Rgba::rgb(0x93, 0xC5, 0xFD)),
        (T::AccentStrong, Rgba::rgb(0x1E, 0x4E, 0xD8)),
        (T::AccentStrongHover, Rgba::rgb(0x1A, 0x44, 0xBF)),
        (T::AccentStrongPressed, Rgba::rgb(0x16, 0x38, 0xA1)),
        (T::AccentSoft, Rgba::rgb(0x1E, 0x33, 0x58)),
        (T::AccentBorder, Rgba::rgb(0x3B, 0x82, 0xF6)),
        (T::AccentText, Rgba::rgb(0x93, 0xC5, 0xFD)),
        // Subtle cobalt-slate interaction states.
        (T::StateHover, Rgba::rgb(0x26, 0x33, 0x4A)),
        (T::StatePressed, Rgba::rgb(0x30, 0x40, 0x5C)),
        (T::StateSelected, Rgba::rgb(0x1F, 0x36, 0x5E)),
        (T::StateSelectedHover, Rgba::rgb(0x27, 0x42, 0x72)),
    ])
}

#[cfg(test)]
mod tests {
    use craft::theme::{Appearance, Contrast, Mode, Size, TextSize, contrast_ratio, resolve};

    use super::wordstrike_theme;

    #[test]
    fn wordstrike_theme_meets_wcag_aa_and_has_distinct_surface_depth_in_both_modes() {
        let theme = wordstrike_theme();
        for mode in [Mode::Light, Mode::Dark] {
            let appearance = Appearance {
                mode,
                contrast: Contrast::Standard,
                size: Size::Compact,
                text_size: TextSize::Small,
                reduced_motion: false,
            };
            let resolved = resolve(&theme, appearance, None);
            let c = &resolved.tokens.color;

            // Surface depth: canvas, chrome, background, and panel must not collapse into one flat fill.
            assert_ne!(c.surface.canvas, c.surface.background, "{mode:?}: canvas and background must differ");
            assert_ne!(c.surface.chrome, c.surface.background, "{mode:?}: chrome and background must differ");
            assert_ne!(c.surface.background, c.surface.panel, "{mode:?}: background and panel must differ");

            // Text readability >= 4.5:1 across primary surfaces.
            for (name, bg) in [("chrome", c.surface.chrome), ("background", c.surface.background), ("panel", c.surface.panel)] {
                let normal = contrast_ratio(c.text.normal, bg);
                let muted = contrast_ratio(c.text.muted, bg);
                let faint = contrast_ratio(c.text.faint, bg);
                let accent = contrast_ratio(c.accent.text, bg);
                assert!(normal >= 7.0, "{mode:?} text.normal on {name} too low: {normal:.2}:1");
                assert!(muted >= 4.5, "{mode:?} text.muted on {name} below AA: {muted:.2}:1");
                assert!(faint >= 4.5, "{mode:?} text.faint on {name} below AA: {faint:.2}:1");
                assert!(accent >= 4.5, "{mode:?} accent.text on {name} below AA: {accent:.2}:1");
            }

            // Primary CTA / Backstage brand rail contrast >= 4.5:1.
            let on_strong = contrast_ratio(c.text.on_strong, c.accent.strong);
            let on_accent = contrast_ratio(c.text.on_accent, c.accent.solid);
            assert!(on_strong >= 4.5, "{mode:?} text.on_strong on accent.strong below AA: {on_strong:.2}:1");
            assert!(on_accent >= 4.5, "{mode:?} text.on_accent on accent.solid below AA: {on_accent:.2}:1");

            // Control borders >= 3.0:1 against panel/background.
            let edge_bg = contrast_ratio(c.line.control_edge, c.surface.background);
            let edge_panel = contrast_ratio(c.line.control_edge, c.surface.panel);
            assert!(edge_bg >= 3.0, "{mode:?} line.control_edge on background below 3:1: {edge_bg:.2}:1");
            assert!(edge_panel >= 3.0, "{mode:?} line.control_edge on panel below 3:1: {edge_panel:.2}:1");
        }
    }
}
