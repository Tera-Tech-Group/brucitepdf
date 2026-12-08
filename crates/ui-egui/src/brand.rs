//! Norite suite and BrucitePDF brand assets and theme definition (Norite brand guide v3).
//!
//! All SVGs in `docs/brand/` and `assets/app-icon/` are used unchanged as supplied by the
//! Norite brand kit.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use craft::theme::{ColorToken, ContrastIntent, ModePins, ModeSeeds, Pins, Rgba, Seeds, Status, ThemeDef, ThemeId, Variants};

/// BrucitePDF app icon SVG (flat solid mineral green `#3F7550`, Bone `#F2EEE6` glyph).
pub(crate) const ICON_SVG: &[u8] = include_bytes!("../../../assets/app-icon/brucitepdf.svg");
/// Norite horizontal lockup for light grounds (Ink `#141414` on Bone `#F2EEE6`).
pub(crate) const NORITE_LOCKUP_LIGHT: &[u8] = include_bytes!("../../../docs/brand/norite-lockup-light.svg");
/// Norite horizontal lockup for dark grounds (Bone `#F2EEE6` on Ink `#141414`).
pub(crate) const NORITE_LOCKUP_DARK: &[u8] = include_bytes!("../../../docs/brand/norite-lockup-dark.svg");

/// BrucitePDF flat badge colour (`#3F7550`).
pub const ACCENT_RGB: [u8; 3] = [0x3F, 0x75, 0x50];

/// Norite palette constants (Norite brand guide v3).
pub mod palette {
    use craft::theme::Rgba;

    /// Primary light ground (`#F2EEE6`).
    pub const BONE: Rgba = Rgba::rgb(0xF2, 0xEE, 0xE6);
    /// Raised light surfaces (`#FAF8F4`).
    pub const PAPER: Rgba = Rgba::rgb(0xFA, 0xF8, 0xF4);
    /// Dark ground, light-mode primary ink (`#141414`).
    pub const INK: Rgba = Rgba::rgb(0x14, 0x14, 0x14);
    /// Raised dark surfaces (`#2A2A2D`).
    pub const SLATE: Rgba = Rgba::rgb(0x2A, 0x2A, 0x2D);
    /// Secondary text on light grounds (`#6F6A62`).
    pub const STONE: Rgba = Rgba::rgb(0x6F, 0x6A, 0x62);
    /// Hairlines and borders on light grounds (`#D9D3C7`).
    pub const RULE: Rgba = Rgba::rgb(0xD9, 0xD3, 0xC7);
    /// BrucitePDF flat badge mineral green (`#3F7550`).
    pub const BRUCITE_BADGE: Rgba = Rgba::rgb(0x3F, 0x75, 0x50);
    /// BrucitePDF light tint for dark grounds (`#9FC7A8`).
    pub const BRUCITE_TINT: Rgba = Rgba::rgb(0x9F, 0xC7, 0xA8);
}

/// The Norite BrucitePDF theme: Bone/Paper light grounds, Ink/Slate dark grounds, and
/// BrucitePDF mineral green (`#3F7550` light / `#9FC7A8` dark) as the single product accent.
pub(crate) fn theme() -> Arc<ThemeDef> {
    static THEME: OnceLock<Arc<ThemeDef>> = OnceLock::new();
    Arc::clone(THEME.get_or_init(build_theme))
}

fn build_theme() -> Arc<ThemeDef> {
    use ColorToken as T;
    use palette::{BONE, BRUCITE_BADGE, BRUCITE_TINT, INK, PAPER, RULE, SLATE, STONE};

    let light: Pins = [
        (T::AccentSolid, BRUCITE_BADGE),
        (T::AccentStrong, BRUCITE_BADGE),
        (T::AccentSoft, Rgba::rgb(0xE1, 0xED, 0xE4)),
        (T::AccentText, Rgba::rgb(0x2E, 0x59, 0x3C)),
        (T::LineBorder, RULE),
        (T::LineDivider, Rgba::rgb(0xE4, 0xDF, 0xD5)),
        (T::LineFocus, BRUCITE_BADGE),
        (T::StateHover, Rgba::rgb(0xEA, 0xE5, 0xDB)),
        (T::StatePressed, Rgba::rgb(0xE0, 0xD9, 0xCD)),
        (T::StateSelected, Rgba::rgb(0xDF, 0xEC, 0xE2)),
        (T::SurfaceBackground, BONE),
        (T::SurfaceCanvas, BONE),
        (T::SurfaceChrome, PAPER),
        (T::SurfacePanel, PAPER),
        (T::SurfaceRaised, PAPER),
        (T::SurfaceSunken, Rgba::rgb(0xFD, 0xFC, 0xF9)),
        (T::TextNormal, INK),
        (T::TextMuted, STONE),
        (T::TextFaint, Rgba::rgb(0x5E, 0x59, 0x52)),
        (T::TextOnAccent, BONE),
        (T::TextOnStrong, BONE),
    ]
    .into_iter()
    .collect();

    let dark: Pins = [
        (T::AccentSolid, BRUCITE_TINT),
        (T::AccentStrong, BRUCITE_BADGE),
        (T::AccentSoft, Rgba::rgb(0x21, 0x38, 0x29)),
        (T::AccentText, BRUCITE_TINT),
        (T::LineBorder, Rgba::rgb(0x3C, 0x3C, 0x40)),
        (T::LineDivider, Rgba::rgb(0x32, 0x32, 0x36)),
        (T::LineFocus, BRUCITE_TINT),
        (T::StateHover, Rgba::rgb(0x34, 0x34, 0x38)),
        (T::StatePressed, Rgba::rgb(0x3F, 0x3F, 0x44)),
        (T::StateSelected, Rgba::rgb(0x1F, 0x36, 0x28)),
        (T::SurfaceBackground, INK),
        (T::SurfaceCanvas, INK),
        (T::SurfaceChrome, SLATE),
        (T::SurfacePanel, SLATE),
        (T::SurfaceRaised, SLATE),
        (T::SurfaceSunken, Rgba::rgb(0x1B, 0x1B, 0x1D)),
        (T::TextNormal, BONE),
        (T::TextMuted, Rgba::rgb(0xB9, 0xB4, 0xAA)),
        (T::TextFaint, Rgba::rgb(0x9E, 0x99, 0x90)),
        (T::TextOnAccent, INK),
        (T::TextOnStrong, BONE),
    ]
    .into_iter()
    .collect();

    let high_contrast_dark: Pins = [(T::SurfaceRaised, SLATE)].into_iter().collect();

    let id = ThemeId::parse("norite.brucite").unwrap_or_else(|_| ThemeId::suite_default());
    Arc::new(ThemeDef {
        id,
        name: "Norite BrucitePDF".to_owned(),
        version: 1,
        seeds: Seeds {
            neutral: SLATE,
            accent: BRUCITE_BADGE,
            status: Status {
                good: BRUCITE_BADGE,
                warn: Rgba::rgb(0xD3, 0xA0, 0x43),
                bad: Rgba::rgb(0xC9, 0x4A, 0x38),
                info: Rgba::rgb(0x28, 0x7A, 0xA9),
            },
        },
        mode_seeds: ModeSeeds::default(),
        shape: None,
        variants: Variants::Both,
        pins: ModePins { light, dark },
        high_contrast: ModePins { light: Pins::default(), dark: high_contrast_dark },
        contrast_intent: ContrastIntent::Standard,
        icon_pack: None,
        apps: BTreeMap::new(),
    })
}

#[cfg(test)]
mod tests {
    use craft::theme::{Appearance, Contrast, Mode, Size, TextSize, resolve};

    use super::{palette, theme};

    #[test]
    fn norite_theme_resolves_brand_palette_in_light_and_dark() {
        let def = theme();
        let light = resolve(
            &def,
            Appearance {
                mode: Mode::Light,
                contrast: Contrast::Standard,
                size: Size::Comfortable,
                text_size: TextSize::default(),
                reduced_motion: false,
            },
            None,
        );
        assert_eq!(light.tokens.color.surface.background, palette::BONE);
        assert_eq!(light.tokens.color.surface.panel, palette::PAPER);
        assert_eq!(light.tokens.color.text.normal, palette::INK);
        assert_eq!(light.tokens.color.accent.solid, palette::BRUCITE_BADGE);

        let dark = resolve(
            &def,
            Appearance {
                mode: Mode::Dark,
                contrast: Contrast::Standard,
                size: Size::Comfortable,
                text_size: TextSize::default(),
                reduced_motion: false,
            },
            None,
        );
        assert_eq!(dark.tokens.color.surface.background, palette::INK);
        assert_eq!(dark.tokens.color.surface.panel, palette::SLATE);
        assert_eq!(dark.tokens.color.text.normal, palette::BONE);
        assert_eq!(dark.tokens.color.accent.solid, palette::BRUCITE_TINT);
    }
}
