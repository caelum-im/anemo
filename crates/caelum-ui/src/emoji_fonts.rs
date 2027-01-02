// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The emoji font: Twemoji, so that emojis look the same on every device, or
//! the system's own if the user prefers that. Native builds bring Twemoji, and
//! the web build serves it.
//!
//! New emojis come every year, and the font follows later. Those it lacks are
//! not offered. In messages the system's own font stands in for them.

use emojis::{Emoji, EmojiVersion};
use gpui::{App, FontFallbacks, Global};

/// Written by `scripts/twemoji-font.py`.
#[cfg(any(test, not(target_family = "wasm")))]
pub(crate) const TWEMOJI: &[u8] = include_bytes!("../assets/twemoji/Twemoji.ttf");

/// Keep the licence with the embedded font in native builds.
#[cfg(not(target_family = "wasm"))]
#[used]
static TWEMOJI_LICENSE: &str = include_str!("../assets/twemoji/LICENSE.txt");

/// The color emoji fonts, in the order they are tried: ours, then those of
/// the platforms the apps run on.
const FAMILIES: [&str; 4] = [
    "Twemoji COLRv0",
    "Noto Color Emoji",
    "Apple Color Emoji",
    "Segoe UI Emoji",
];

/// The fonts that emojis are drawn in, the first that has one.
struct Chosen(FontFallbacks);

impl Global for Chosen {}

/// Draws emojis in the system's own font, or in Twemoji.
pub(crate) fn choose(system: bool, cx: &mut App) {
    let families = if system {
        system_families(cx)
    } else {
        FAMILIES.map(String::from).to_vec()
    };
    cx.set_global(Chosen(FontFallbacks::from_fonts(families)));
    cx.refresh_windows();
}

/// The fonts to try for what the interface's font lacks.
pub(crate) fn fallbacks(cx: &App) -> FontFallbacks {
    match cx.try_global::<Chosen>() {
        Some(chosen) => chosen.0.clone(),
        None => twemoji(),
    }
}

/// Twemoji before any other, whichever the user prefers.
pub(crate) fn twemoji() -> FontFallbacks {
    FontFallbacks::from_fonts(FAMILIES.map(String::from).to_vec())
}

/// The system's emoji fonts. Without Twemoji: these systems leave no emoji
/// undrawn, and the platform code prefers a font that the app brings wherever
/// it is among the fallbacks.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "windows"))]
fn system_families(_: &App) -> Vec<String> {
    FAMILIES[2..].iter().copied().map(String::from).collect()
}

/// Has the browser draw them (see `patches/gpui_platform_web`).
#[cfg(target_family = "wasm")]
fn system_families(_: &App) -> Vec<String> {
    vec!["emoji".to_owned()]
}

/// The system's emoji fonts, then Twemoji for what they lack or if there are
/// none.
#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "windows",
    target_family = "wasm"
)))]
fn system_families(cx: &App) -> Vec<String> {
    let preferred = crate::theme::desktop_font("emoji");
    in_system_order(preferred, cx.text_system().all_font_names())
}

/// The emoji font the desktop prefers, those of `installed` that others made,
/// such as a phone's maker, and then the well-known ones.
#[cfg(any(
    test,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "windows",
        target_family = "wasm"
    ))
))]
fn in_system_order(preferred: Option<String>, installed: Vec<String>) -> Vec<String> {
    let [ours, known @ ..] = FAMILIES;
    let others = installed.iter().filter(|name| {
        let lower = name.to_lowercase();
        lower.contains("emoji") && lower.contains("color") && !known.contains(&name.as_str())
    });
    let mut families: Vec<String> = Vec::new();
    for family in preferred
        .iter()
        .filter(|name| installed.contains(name))
        .chain(others)
        .map(String::as_str)
        .chain(known)
    {
        if family != ours && !families.iter().any(|known| known == family) {
            families.push(family.to_owned());
        }
    }
    families.push(ours.to_owned());
    families
}

/// The newest emojis that the font has.
const NEWEST: EmojiVersion = EmojiVersion::new(17, 0);

/// Whether the font has `emoji`. Its tones may be newer than the emoji.
pub(crate) fn has(emoji: &Emoji) -> bool {
    emoji.emoji_version() <= NEWEST
}

#[cfg(test)]
mod tests {
    use emojis::SkinTone;
    use gpui::{Font, FontFallbacks, FontRun, PlatformTextSystem, RenderGlyphParams, point, px};
    use gpui_wgpu::CosmicTextSystem;

    use super::*;

    /// Inter, with `families` for what it lacks.
    fn inter(families: &[&str]) -> Font {
        let families = families.iter().map(|&family| family.to_owned());
        Font {
            fallbacks: Some(FontFallbacks::from_fonts(families.collect())),
            ..gpui::font("Inter")
        }
    }

    fn add_inter(fonts: &CosmicTextSystem) -> anyhow::Result<()> {
        let inter = include_bytes!("../assets/inter/Inter-Regular.ttf");
        fonts.add_fonts(vec![inter.as_slice().into()])
    }

    #[test]
    fn the_system_fonts_come_before_ours() {
        let order = |preferred: Option<&str>, installed: &[&str]| {
            let installed = installed.iter().map(|&name| name.to_owned()).collect();
            in_system_order(preferred.map(String::from), installed)
        };
        let known = ["Noto Color Emoji", "Apple Color Emoji", "Segoe UI Emoji"];
        let ours = "Twemoji COLRv0";
        let installed = ["Inter", "Noto Color Emoji", "Noto Emoji", ours];
        let plain = [known.as_slice(), &[ours]].concat();
        assert_eq!(order(None, &installed), plain);
        assert_eq!(order(Some("Noto Color Emoji"), &installed), plain);
        assert_eq!(order(Some("Gone"), &installed), plain);
        assert_eq!(
            order(None, &["Samsung Color Emoji", ours]),
            [&["Samsung Color Emoji"], plain.as_slice()].concat()
        );
        assert_eq!(
            order(Some("JoyPixels"), &["JoyPixels", ours]),
            [&["JoyPixels"], plain.as_slice()].concat()
        );
    }

    /// Every emoji that is offered is one picture of the font, and each that
    /// is not would be none.
    #[test]
    fn the_font_has_the_emojis_that_are_offered() -> anyhow::Result<()> {
        let fonts = CosmicTextSystem::new_without_system_fonts("Inter");
        add_inter(&fonts)?;
        fonts.add_fonts(vec![TWEMOJI.into()])?;
        let font_id = fonts.font_id(&inter(&FAMILIES))?;
        let toned = |emoji: &'static Emoji| {
            let tones = [
                SkinTone::Light,
                SkinTone::MediumLight,
                SkinTone::Medium,
                SkinTone::MediumDark,
                SkinTone::Dark,
            ];
            let tones = tones.into_iter();
            tones.filter_map(move |tone| emoji.with_skin_tone(tone))
        };
        for emoji in emojis::iter().flat_map(|e| std::iter::once(e).chain(toned(e))) {
            let len = emoji.as_str().len();
            let line = fonts.layout_line(emoji.as_str(), px(20.), &[FontRun { len, font_id }]);
            let glyphs: Vec<_> = line.runs.iter().flat_map(|run| run.glyphs.iter()).collect();
            // The selector U+FE0F may stay behind as a glyph without width.
            let one_picture = glyphs.iter().all(|glyph| glyph.is_emoji && glyph.id.0 != 0)
                && line.width > px(20.)
                && line.width < px(30.);
            assert_eq!(one_picture, has(emoji), "{emoji} {}", emoji.name());
        }
        Ok(())
    }

    /// The face is a disc, 2160 of 2048 units across. The renderer once left
    /// out up to a pixel at its edges.
    #[test]
    fn emojis_are_drawn_whole() -> anyhow::Result<()> {
        let fonts = CosmicTextSystem::new_without_system_fonts("Inter");
        add_inter(&fonts)?;
        fonts.add_fonts(vec![TWEMOJI.into()])?;
        let font_id = fonts.font_id(&inter(&FAMILIES))?;
        let len = "😀".len();
        for size in 12..48u8 {
            let font_size = px(size.into());
            let line = fonts.layout_line("😀", font_size, &[FontRun { len, font_id }]);
            for variant in 0..4 {
                let params = RenderGlyphParams {
                    font_id: line.runs[0].font_id,
                    glyph_id: line.runs[0].glyphs[0].id,
                    font_size,
                    subpixel_variant: point(variant, 0),
                    scale_factor: 1.,
                    is_emoji: true,
                    subpixel_rendering: false,
                    dilation: 0,
                };
                let bounds = fonts.glyph_raster_bounds(&params)?;
                let (_, pixels) = fonts.rasterize_glyph(&params, bounds)?;
                let (pixels, _) = pixels.as_chunks::<4>();
                let drawn: f32 = pixels.iter().map(|[.., a]| f32::from(*a) / 255.).sum();
                let radius = f32::from(size) * 2160. / 2048. / 2.;
                let whole = drawn / (std::f32::consts::PI * radius * radius);
                assert!((0.98..1.01).contains(&whole), "{size} px: {whole}");
            }
        }
        Ok(())
    }

    /// Says something where the system has one, COLR version 1 on Fedora.
    #[cfg(target_os = "linux")]
    #[test]
    fn emoji_fonts_leave_a_mark() -> anyhow::Result<()> {
        let fonts = CosmicTextSystem::new("Inter");
        add_inter(&fonts)?;
        fonts.add_fonts(vec![TWEMOJI.into()])?;
        let installed = fonts.all_font_names();
        assert!(installed.iter().any(|name| name == FAMILIES[0]));
        for family in installed.iter().filter(|name| name.contains("moji")) {
            let font_id = fonts.font_id(&inter(&[family]))?;
            let len = "😀".len();
            let line = fonts.layout_line("😀", px(20.), &[FontRun { len, font_id }]);
            let run = &line.runs[0];
            let bounds = fonts.glyph_raster_bounds(&RenderGlyphParams {
                font_id: run.font_id,
                glyph_id: run.glyphs[0].id,
                font_size: px(20.),
                subpixel_variant: point(0, 0),
                scale_factor: 1.,
                is_emoji: run.glyphs[0].is_emoji,
                subpixel_rendering: false,
                dilation: 0,
            })?;
            assert!(bounds.size.width.0 > 0, "{family}");
        }
        Ok(())
    }
}
