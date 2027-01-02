//! WordStrike's dedicated Light and Dark studio palette ("Spotify Matte Charcoal & PWDS Strike Orange").
//!
//! Dark mode uses strict Spotify Matte Neutral Charcoal (`#000000` deep void, `#121212` base,
//! `#181818` panels & rails, `#242424` elevated cards & inputs, `#282828` hover, `#FFFFFF` primary
//! ink, `#B3B3B3` muted ink — zero navy, slate-blue, or purple tint) paired with PWDS Strike Orange
//! (`#F97316` primary accent, `#FB923C` bright hover, `#EA580C` active, `#000000` black ink on
//! filled orange CTA buttons). Both modes meet WCAG AA+ contrast floors across text, captions,
//! accents, and control borders.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use craft::theme::{ColorToken, ContrastIntent, ModePins, ModeSeeds, Pins, Rgba, Seeds, ShapeSeed, Status, ThemeDef, ThemeId, Variants};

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
            // Pure achromatic neutral seed (R == G == B, zero navy/slate/purple tint); PWDS Strike Orange accent.
            neutral: Rgba::rgb(0x73, 0x73, 0x73),
            accent: Rgba::rgb(0xF9, 0x73, 0x16),
            status: Status {
                good: Rgba::rgb(0x16, 0xA3, 0x4A),
                warn: Rgba::rgb(0xF5, 0x9E, 0x0B),
                bad: Rgba::rgb(0xDC, 0x26, 0x26),
                info: Rgba::rgb(0xF9, 0x73, 0x16),
            },
        },
        mode_seeds: ModeSeeds::default(),
        shape: Some(ShapeSeed { radius: None, radius_offset: None, button_radius: Some(5.0), edge: None, knob: None, wells: None }),
        variants: Variants::Both,
        pins: ModePins { light: light_pins(), dark: dark_pins() },
        high_contrast: ModePins::default(),
        contrast_intent: ContrastIntent::Standard,
        icon_pack: None,
        apps: BTreeMap::new(),
    }
}

/// Light mode: Neutral Alabaster & PWDS Strike Orange — crisp figure-ground separation between
/// neutral desk canvas, clean top chrome, airy ribbon band, pure-white document sheets, and
/// Strike Orange CTAs with black ink.
fn light_pins() -> Pins {
    use ColorToken as T;
    Pins::from_iter([
        // Pure neutral alabaster surfaces (distinct depth steps, zero blue/purple tint).
        (T::SurfaceCanvas, Rgba::rgb(0xE4, 0xE4, 0xE4)),
        (T::SurfaceChrome, Rgba::rgb(0xEF, 0xEF, 0xEF)),
        (T::SurfaceBackground, Rgba::rgb(0xF7, 0xF7, 0xF7)),
        (T::SurfacePanel, Rgba::rgb(0xFF, 0xFF, 0xFF)),
        (T::SurfaceRaised, Rgba::rgb(0xFF, 0xFF, 0xFF)),
        (T::SurfaceSunken, Rgba::rgb(0xF0, 0xF0, 0xF0)),
        (T::SurfaceTitle, Rgba::rgb(0xEF, 0xEF, 0xEF)),
        // High-legibility neutral ink ladder.
        (T::TextNormal, Rgba::rgb(0x12, 0x12, 0x12)),
        (T::TextMuted, Rgba::rgb(0x40, 0x40, 0x40)),
        (T::TextFaint, Rgba::rgb(0x59, 0x59, 0x59)),
        (T::TextDisabled, Rgba::rgb(0x73, 0x73, 0x73)),
        (T::TextOnAccent, Rgba::rgb(0x00, 0x00, 0x00)),
        (T::TextOnStrong, Rgba::rgb(0x00, 0x00, 0x00)),
        // Crisp neutral rules & accessible >= 3.5:1 control edges.
        (T::LineBorder, Rgba::rgb(0xD4, 0xD4, 0xD4)),
        (T::LineDivider, Rgba::rgb(0xE0, 0xE0, 0xE0)),
        (T::LineControlEdge, Rgba::rgb(0x73, 0x73, 0x73)),
        (T::LineFocus, Rgba::rgb(0xEA, 0x58, 0x0C)),
        // PWDS Strike Orange accent & black-on-orange primary CTAs.
        (T::AccentSolid, Rgba::rgb(0xEA, 0x58, 0x0C)),
        (T::AccentHover, Rgba::rgb(0xF9, 0x73, 0x16)),
        (T::AccentPressed, Rgba::rgb(0xD9, 0x4F, 0x08)),
        (T::AccentStrong, Rgba::rgb(0xF9, 0x73, 0x16)),
        (T::AccentStrongHover, Rgba::rgb(0xFB, 0x92, 0x3C)),
        (T::AccentStrongPressed, Rgba::rgb(0xEA, 0x58, 0x0C)),
        (T::AccentSoft, Rgba::rgb(0xFF, 0xED, 0xD5)),
        (T::AccentBorder, Rgba::rgb(0xEA, 0x58, 0x0C)),
        (T::AccentText, Rgba::rgb(0xB8, 0x3D, 0x04)),
        (T::AccentOnSoft, Rgba::rgb(0x9A, 0x34, 0x12)),
        // Neutral matte interaction states.
        (T::StateHover, Rgba::rgb(0xE8, 0xE8, 0xE8)),
        (T::StatePressed, Rgba::rgb(0xDC, 0xDC, 0xDC)),
        (T::StateSelected, Rgba::rgb(0xE2, 0xE2, 0xE2)),
        (T::StateSelectedHover, Rgba::rgb(0xD6, 0xD6, 0xD6)),
    ])
}

/// Dark mode: Spotify Matte Neutral Charcoal & PWDS Strike Orange — zero navy, slate-blue, or
/// purple tint across every surface, divider, and state fill, paired with `#F97316` Strike Orange
/// accents and `#000000` black ink on filled orange CTA buttons.
fn dark_pins() -> Pins {
    use ColorToken as T;
    Pins::from_iter([
        // Spotify Matte Neutral Charcoal surfaces (strictly achromatic R == G == B).
        (T::SurfaceCanvas, Rgba::rgb(0x00, 0x00, 0x00)), // #000000 deep void (pasteboard & Start backdrop)
        (T::SurfaceChrome, Rgba::rgb(0x0C, 0x0C, 0x0C)), // #0C0C0C ultra-matte title bar, rulers, status bar
        (T::SurfaceBackground, Rgba::rgb(0x12, 0x12, 0x12)), // #121212 Spotify base (tab strip, Backstage body)
        (T::SurfacePanel, Rgba::rgb(0x18, 0x18, 0x18)),  // #181818 panels, rails, dialogs, menus, side panes
        (T::SurfaceRaised, Rgba::rgb(0x24, 0x24, 0x24)), // #242424 elevated cards & ribbon body lift
        (T::SurfaceSunken, Rgba::rgb(0x24, 0x24, 0x24)), // #242424 elevated inputs, search bar, dropdowns
        (T::SurfaceTitle, Rgba::rgb(0x12, 0x12, 0x12)),  // #121212 dialog header strip
        // Crisp matte neutral ink ladder (#FFFFFF primary, #B3B3B3 muted, AA+ on every dark surface).
        (T::TextNormal, Rgba::rgb(0xFF, 0xFF, 0xFF)),   // #FFFFFF primary ink
        (T::TextMuted, Rgba::rgb(0xB3, 0xB3, 0xB3)),    // #B3B3B3 muted ink
        (T::TextFaint, Rgba::rgb(0x9E, 0x9E, 0x9E)),    // #9E9E9E faint/placeholder (>= 4.7:1 on #333333)
        (T::TextDisabled, Rgba::rgb(0x6E, 0x6E, 0x6E)), // #6E6E6E disabled
        (T::TextOnAccent, Rgba::rgb(0x00, 0x00, 0x00)), // #000000 black ink on Strike Orange
        (T::TextOnStrong, Rgba::rgb(0x00, 0x00, 0x00)), // #000000 black ink on filled orange CTA buttons
        // Pure neutral charcoal borders & >= 3.4:1 control edges.
        (T::LineBorder, Rgba::rgb(0x33, 0x33, 0x33)),
        (T::LineDivider, Rgba::rgb(0x2A, 0x2A, 0x2A)),
        (T::LineControlEdge, Rgba::rgb(0x76, 0x76, 0x76)),
        (T::LineFocus, Rgba::rgb(0xFB, 0x92, 0x3C)),
        // PWDS Strike Orange accent hierarchy (#F97316 primary, #FB923C bright hover, #EA580C active).
        (T::AccentSolid, Rgba::rgb(0xF9, 0x73, 0x16)),
        (T::AccentHover, Rgba::rgb(0xFB, 0x92, 0x3C)),
        (T::AccentPressed, Rgba::rgb(0xEA, 0x58, 0x0C)),
        (T::AccentStrong, Rgba::rgb(0xF9, 0x73, 0x16)),
        (T::AccentStrongHover, Rgba::rgb(0xFB, 0x92, 0x3C)),
        (T::AccentStrongPressed, Rgba::rgb(0xEA, 0x58, 0x0C)),
        (T::AccentSoft, Rgba::rgb(0x2E, 0x1D, 0x11)),
        (T::AccentBorder, Rgba::rgb(0xF9, 0x73, 0x16)),
        (T::AccentText, Rgba::rgb(0xFB, 0x92, 0x3C)),
        (T::AccentOnSoft, Rgba::rgb(0xFB, 0x92, 0x3C)),
        // Pure matte neutral interaction states (#282828 Spotify hover).
        (T::StateHover, Rgba::rgb(0x28, 0x28, 0x28)),
        (T::StatePressed, Rgba::rgb(0x33, 0x33, 0x33)),
        (T::StateSelected, Rgba::rgb(0x2C, 0x2C, 0x2C)),
        (T::StateSelectedHover, Rgba::rgb(0x36, 0x36, 0x36)),
    ])
}

#[cfg(test)]
mod tests {
    use craft::theme::{Appearance, Contrast, Mode, Rgba, Size, TextSize, contrast_ratio, resolve};

    use super::wordstrike_theme;

    fn assert_achromatic(name: &str, c: Rgba) {
        assert_eq!(c.0[0], c.0[1], "{name} must be neutral charcoal (no tint): {c:?}");
        assert_eq!(c.0[1], c.0[2], "{name} must be neutral charcoal (no tint): {c:?}");
    }

    #[test]
    fn wordstrike_theme_meets_wcag_aa_and_has_distinct_surface_depth_in_both_modes() {
        let theme = wordstrike_theme();
        for mode in [Mode::Light, Mode::Dark] {
            let appearance =
                Appearance { mode, contrast: Contrast::Standard, size: Size::Compact, text_size: TextSize::Small, reduced_motion: false };
            let resolved = resolve(&theme, appearance, None);
            assert!(resolved.warnings.is_empty(), "{mode:?} contrast warnings: {:?}", resolved.warnings);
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

            // Primary CTA contrast >= 4.5:1 across rest, hover, and pressed states.
            let on_strong = contrast_ratio(c.text.on_strong, c.accent.strong);
            let on_strong_hover = contrast_ratio(c.text.on_strong, c.accent.strong_hover);
            let on_strong_pressed = contrast_ratio(c.text.on_strong, c.accent.strong_pressed);
            let on_accent = contrast_ratio(c.text.on_accent, c.accent.solid);
            assert!(on_strong >= 4.5, "{mode:?} text.on_strong on accent.strong below AA: {on_strong:.2}:1");
            assert!(on_strong_hover >= 4.5, "{mode:?} text.on_strong on accent.strong_hover below AA: {on_strong_hover:.2}:1");
            assert!(on_strong_pressed >= 4.5, "{mode:?} text.on_strong on accent.strong_pressed below AA: {on_strong_pressed:.2}:1");
            assert!(on_accent >= 4.5, "{mode:?} text.on_accent on accent.solid below AA: {on_accent:.2}:1");

            // Control borders >= 3.0:1 against panel/background.
            let edge_bg = contrast_ratio(c.line.control_edge, c.surface.background);
            let edge_panel = contrast_ratio(c.line.control_edge, c.surface.panel);
            assert!(edge_bg >= 3.0, "{mode:?} line.control_edge on background below 3:1: {edge_bg:.2}:1");
            assert!(edge_panel >= 3.0, "{mode:?} line.control_edge on panel below 3:1: {edge_panel:.2}:1");
        }
    }

    #[test]
    fn dark_theme_uses_spotify_matte_charcoal_and_pwds_strike_orange() {
        let theme = wordstrike_theme();
        let resolved = resolve(
            &theme,
            Appearance { mode: Mode::Dark, contrast: Contrast::Standard, size: Size::Compact, text_size: TextSize::Small, reduced_motion: false },
            None,
        );
        let c = &resolved.tokens.color;

        // Exact Spotify Matte Neutral Charcoal surface & ink anchors.
        assert_eq!(c.surface.canvas, Rgba::rgb(0x00, 0x00, 0x00));
        assert_eq!(c.surface.background, Rgba::rgb(0x12, 0x12, 0x12));
        assert_eq!(c.surface.panel, Rgba::rgb(0x18, 0x18, 0x18));
        assert_eq!(c.surface.raised, Rgba::rgb(0x24, 0x24, 0x24));
        assert_eq!(c.surface.sunken, Rgba::rgb(0x24, 0x24, 0x24));
        assert_eq!(c.state.hover, Rgba::rgb(0x28, 0x28, 0x28));
        assert_eq!(c.text.normal, Rgba::rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(c.text.muted, Rgba::rgb(0xB3, 0xB3, 0xB3));

        // Zero navy, slate-blue, or purple tint across all neutral charcoal tokens.
        for (name, color) in [
            ("surface.canvas", c.surface.canvas),
            ("surface.chrome", c.surface.chrome),
            ("surface.background", c.surface.background),
            ("surface.panel", c.surface.panel),
            ("surface.raised", c.surface.raised),
            ("surface.sunken", c.surface.sunken),
            ("surface.title", c.surface.title),
            ("text.normal", c.text.normal),
            ("text.muted", c.text.muted),
            ("text.faint", c.text.faint),
            ("text.disabled", c.text.disabled),
            ("line.border", c.line.border),
            ("line.divider", c.line.divider),
            ("line.control_edge", c.line.control_edge),
            ("state.hover", c.state.hover),
            ("state.pressed", c.state.pressed),
            ("state.selected", c.state.selected),
            ("state.selected_hover", c.state.selected_hover),
        ] {
            assert_achromatic(name, color);
        }

        // Exact PWDS Strike Orange accent & black ink on filled orange CTAs.
        assert_eq!(c.accent.solid, Rgba::rgb(0xF9, 0x73, 0x16));
        assert_eq!(c.accent.hover, Rgba::rgb(0xFB, 0x92, 0x3C));
        assert_eq!(c.accent.pressed, Rgba::rgb(0xEA, 0x58, 0x0C));
        assert_eq!(c.accent.strong, Rgba::rgb(0xF9, 0x73, 0x16));
        assert_eq!(c.accent.strong_hover, Rgba::rgb(0xFB, 0x92, 0x3C));
        assert_eq!(c.accent.strong_pressed, Rgba::rgb(0xEA, 0x58, 0x0C));
        assert_eq!(c.text.on_strong, Rgba::rgb(0x00, 0x00, 0x00));
        assert_eq!(c.text.on_accent, Rgba::rgb(0x00, 0x00, 0x00));
    }
}
