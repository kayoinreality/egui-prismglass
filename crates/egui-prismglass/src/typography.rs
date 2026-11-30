//! Typography for `egui-prismglass`: the bundled [Inter] typeface in three weights plus
//! tabular (fixed-width) figures for numbers that must line up.
//!
//! `egui` has no notion of font weight, so this module registers the bundled Inter variable
//! font several times — once per weight (via the `wght` variation axis) — under named
//! [`FontFamily`]s. Widgets ask for a weight with [`prism_font`] and transparently fall back to
//! the regular proportional font when the bundled fonts are not installed (or when the `inter`
//! cargo feature is disabled), so nothing ever panics on a missing family.
//!
//! ```no_run
//! # fn setup(ctx: &egui::Context) {
//! // Once during setup (e.g. in your `eframe` creation closure):
//! egui_prismglass::install_fonts(ctx);
//! # }
//! ```
//!
//! [Inter]: https://rsms.me/inter/

use egui::{Context, FontFamily, FontId, Id};

#[cfg(feature = "inter")]
use egui::epaint::text::VariationCoords;
#[cfg(feature = "inter")]
use egui::{FontData, FontInsert, FontPriority, FontTweak, InsertFontFamily};

const FONTS_INSTALLED_ID: &str = "egui_prismglass_fonts_installed";

#[cfg(feature = "inter")]
const INTER_VARIABLE: &[u8] = include_bytes!("../fonts/InterVariable.ttf");
#[cfg(feature = "inter")]
const INTER_TABULAR_DIGITS: &[u8] = include_bytes!("../fonts/InterTabularDigits.ttf");

/// Font weight used by `PrismGlass` widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FontWeight {
    /// Body copy (`400`).
    #[default]
    Regular,
    /// Labels, buttons and navigation (`500`).
    Medium,
    /// Headings and key figures (`600`).
    Semibold,
}

impl FontWeight {
    /// All weights registered by [`install_fonts`].
    pub const ALL: [Self; 3] = [Self::Regular, Self::Medium, Self::Semibold];

    /// Numeric CSS-style weight (`400`, `500`, `600`).
    pub fn value(self) -> u16 {
        match self {
            Self::Regular => 400,
            Self::Medium => 500,
            Self::Semibold => 600,
        }
    }

    fn family_name(self) -> &'static str {
        match self {
            Self::Regular => "prism-400",
            Self::Medium => "prism-500",
            Self::Semibold => "prism-600",
        }
    }

    fn numeric_family_name(self) -> &'static str {
        match self {
            Self::Regular => "prism-num-400",
            Self::Medium => "prism-num-500",
            Self::Semibold => "prism-num-600",
        }
    }
}

#[cfg(feature = "inter")]
fn is_prism_font_key(name: &str) -> bool {
    name.starts_with("prism-inter-")
}

#[cfg(feature = "inter")]
fn prism_families_present(defs: &egui::FontDefinitions) -> bool {
    FontWeight::ALL.iter().all(|w| {
        defs.families
            .get(&FontFamily::Name(w.family_name().into()))
            .is_some_and(|list| !list.is_empty())
            && defs
                .families
                .get(&FontFamily::Name(w.numeric_family_name().into()))
                .is_some_and(|list| !list.is_empty())
    })
}

#[cfg(feature = "inter")]
fn prism_family_keys() -> [FontFamily; 6] {
    [
        FontFamily::Name(FontWeight::Regular.family_name().into()),
        FontFamily::Name(FontWeight::Medium.family_name().into()),
        FontFamily::Name(FontWeight::Semibold.family_name().into()),
        FontFamily::Name(FontWeight::Regular.numeric_family_name().into()),
        FontFamily::Name(FontWeight::Medium.numeric_family_name().into()),
        FontFamily::Name(FontWeight::Semibold.numeric_family_name().into()),
    ]
}

/// Ensures every `prism-*` and `prism-num-*` family inherits the non-Inter fallback fonts
/// from [`FontFamily::Proportional`] (emoji, icon, and user-added CJK fonts), and detects
/// if host code later overwrote fonts via [`Context::set_fonts`].
#[cfg(feature = "inter")]
struct PrismFontsPlugin;

#[cfg(feature = "inter")]
impl egui::Plugin for PrismFontsPlugin {
    fn debug_name(&self) -> &'static str {
        "egui_prismglass::PrismFontsPlugin"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        let was_flagged = ctx
            .data(|d| d.get_temp::<bool>(Id::NULL.with(FONTS_INSTALLED_ID)))
            .unwrap_or(false);

        let (present, needs_sync) = ctx.fonts(|fonts| {
            let defs = fonts.definitions();
            if !prism_families_present(defs) {
                return (false, false);
            }
            let prop_fallbacks: Vec<&str> = defs
                .families
                .get(&FontFamily::Proportional)
                .map(|list| {
                    list.iter()
                        .map(String::as_str)
                        .filter(|name| !is_prism_font_key(name))
                        .collect()
                })
                .unwrap_or_default();
            if prop_fallbacks.is_empty() {
                return (true, false);
            }
            let missing_any = prism_family_keys().iter().any(|family| {
                defs.families.get(family).is_some_and(|list| {
                    prop_fallbacks
                        .iter()
                        .any(|fb| !list.iter().any(|existing| existing == fb))
                })
            });
            (true, missing_any)
        });

        if !present {
            if was_flagged {
                ctx.data_mut(|d| d.insert_temp(Id::NULL.with(FONTS_INSTALLED_ID), false));
                crate::prism::refresh_prism_text_styles_if_active(ctx);
            }
            return;
        }

        if !was_flagged {
            ctx.data_mut(|d| d.insert_temp(Id::NULL.with(FONTS_INSTALLED_ID), true));
        }

        if needs_sync {
            let mut defs = ctx.fonts(|fonts| fonts.definitions().clone());
            let prop_fallbacks: Vec<String> = defs
                .families
                .get(&FontFamily::Proportional)
                .map(|list| {
                    list.iter()
                        .filter(|name| !is_prism_font_key(name))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            for family in prism_family_keys() {
                if let Some(list) = defs.families.get_mut(&family) {
                    for fb in &prop_fallbacks {
                        if !list.iter().any(|existing| existing == fb) {
                            list.push(fb.clone());
                        }
                    }
                }
            }
            ctx.set_fonts(defs);
        }
    }
}

/// Installs the bundled Inter typeface (three weights + tabular figures) into `ctx`.
///
/// Inter becomes the primary proportional font, so plain `egui` labels pick it up too. Existing
/// proportional fonts (including built-in emoji/icon fonts and any user-added CJK fonts) are
/// automatically appended as fallbacks to every `prism-*` weight family. Calling this more than
/// once is cheap and has no effect.
///
/// Without the `inter` cargo feature this is a no-op and widgets keep using `egui`'s fonts.
pub fn install_fonts(ctx: &Context) {
    #[cfg(feature = "inter")]
    {
        if fonts_installed(ctx) {
            return;
        }
        for weight in FontWeight::ALL {
            let wght = f32::from(weight.value());
            let tweak = || FontTweak {
                coords: VariationCoords::new([(b"wght", wght)]),
                ..FontTweak::default()
            };

            let mut families = vec![
                InsertFontFamily {
                    family: FontFamily::Name(weight.family_name().into()),
                    priority: FontPriority::Highest,
                },
                InsertFontFamily {
                    family: FontFamily::Name(weight.numeric_family_name().into()),
                    priority: FontPriority::Lowest,
                },
            ];
            if weight == FontWeight::Regular {
                families.push(InsertFontFamily {
                    family: FontFamily::Proportional,
                    priority: FontPriority::Highest,
                });
            }
            ctx.add_font(FontInsert::new(
                &format!("prism-inter-{}", weight.value()),
                FontData::from_static(INTER_VARIABLE).tweak(tweak()),
                families,
            ));
            ctx.add_font(FontInsert::new(
                &format!("prism-inter-tnum-{}", weight.value()),
                FontData::from_static(INTER_TABULAR_DIGITS).tweak(tweak()),
                vec![InsertFontFamily {
                    family: FontFamily::Name(weight.numeric_family_name().into()),
                    priority: FontPriority::Highest,
                }],
            ));
        }
        ctx.data_mut(|d| d.insert_temp(Id::NULL.with(FONTS_INSTALLED_ID), true));
        ctx.add_plugin(PrismFontsPlugin);
        crate::prism::refresh_prism_text_styles_if_active(ctx);
    }
    #[cfg(not(feature = "inter"))]
    {
        let _ = ctx;
    }
}

/// Returns `true` when [`install_fonts`] has registered the bundled Inter weights in `ctx`
/// and they have not been removed by a subsequent [`Context::set_fonts`] call.
pub fn fonts_installed(ctx: &Context) -> bool {
    let flagged = ctx
        .data(|d| d.get_temp::<bool>(Id::NULL.with(FONTS_INSTALLED_ID)))
        .unwrap_or(false);
    if !flagged {
        return false;
    }
    #[cfg(feature = "inter")]
    if ctx.cumulative_pass_nr() > 0 {
        let present = ctx.fonts(|fonts| prism_families_present(fonts.definitions()));
        if !present {
            ctx.data_mut(|d| d.insert_temp(Id::NULL.with(FONTS_INSTALLED_ID), false));
            return false;
        }
    }
    true
}

/// Returns a [`FontId`] for Inter at `size` and `weight`, or the default proportional font
/// when the bundled fonts are not installed.
pub fn prism_font(ctx: &Context, size: f32, weight: FontWeight) -> FontId {
    if fonts_installed(ctx) {
        FontId::new(size, FontFamily::Name(weight.family_name().into()))
    } else {
        FontId::proportional(size)
    }
}

/// Like [`prism_font`], but with tabular (equal-width) digits so numbers line up in columns,
/// counters and live readouts. Non-digit characters use regular Inter.
pub fn prism_numeric_font(ctx: &Context, size: f32, weight: FontWeight) -> FontId {
    if fonts_installed(ctx) {
        FontId::new(size, FontFamily::Name(weight.numeric_family_name().into()))
    } else {
        FontId::proportional(size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prism_font_falls_back_until_installed() {
        let ctx = Context::default();
        assert_eq!(
            prism_font(&ctx, 13.0, FontWeight::Medium),
            FontId::proportional(13.0)
        );
        install_fonts(&ctx);
        #[cfg(feature = "inter")]
        {
            assert!(fonts_installed(&ctx));
            assert_eq!(
                prism_font(&ctx, 13.0, FontWeight::Medium).family,
                FontFamily::Name("prism-500".into())
            );
            assert_eq!(
                prism_numeric_font(&ctx, 12.0, FontWeight::Regular).family,
                FontFamily::Name("prism-num-400".into())
            );
        }
    }

    #[test]
    fn installed_fonts_lay_out_text() {
        let ctx = Context::default();
        install_fonts(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for weight in FontWeight::ALL {
                ui.label(egui::RichText::new("Render queue 1234").font(prism_font(
                    ui.ctx(),
                    13.0,
                    weight,
                )));
                ui.label(egui::RichText::new("74 / 240").font(prism_numeric_font(
                    ui.ctx(),
                    12.0,
                    weight,
                )));
            }
        });
        output.textures_delta.clear();
    }

    #[cfg(feature = "inter")]
    #[test]
    fn prism_families_inherit_proportional_fallbacks_and_detect_set_fonts_overwrite() {
        let ctx = Context::default();
        // Simulate an app (or `eframe`'s `default_fonts`) installing a fallback font (e.g. CJK/emoji)
        // into `FontFamily::Proportional`.
        ctx.add_font(FontInsert::new(
            "app-fallback",
            FontData::from_static(INTER_VARIABLE),
            vec![InsertFontFamily {
                family: FontFamily::Proportional,
                priority: FontPriority::Lowest,
            }],
        ));
        crate::PrismTheme::prism_dark().apply(&ctx);
        install_fonts(&ctx);

        // Installing fonts after applying a Prism theme should refresh Body to prism-400.
        assert_eq!(
            ctx.style_of(egui::Theme::Dark).text_styles[&egui::TextStyle::Body].family,
            FontFamily::Name("prism-400".into())
        );

        ctx.run_ui(egui::RawInput::default(), |ui| {
            let defs = ui.ctx().fonts(|f| f.definitions().clone());
            let prop_fallbacks: Vec<&String> = defs.families[&FontFamily::Proportional]
                .iter()
                .filter(|name| !is_prism_font_key(name))
                .collect();
            assert!(
                prop_fallbacks
                    .iter()
                    .any(|name| name.as_str() == "app-fallback"),
                "custom proportional fallback should exist: {prop_fallbacks:?}"
            );
            for family in prism_family_keys() {
                let list = &defs.families[&family];
                for fb in &prop_fallbacks {
                    assert!(
                        list.contains(fb),
                        "family {family:?} missing fallback font {fb:?}: {list:?}"
                    );
                }
            }
        })
        .drop_without_applying_deltas();

        // Host code replacing FontDefinitions wipes custom `prism-*` families; PrismGlass must
        // detect this cleanly and fall back to Proportional instead of rendering invisible glyphs.
        ctx.set_fonts(egui::FontDefinitions::default());
        ctx.run_ui(egui::RawInput::default(), |ui| {
            assert!(!fonts_installed(ui.ctx()));
            assert_eq!(
                prism_font(ui.ctx(), 13.0, FontWeight::Medium).family,
                FontFamily::Proportional
            );
            assert_eq!(
                ui.ctx().style_of(egui::Theme::Dark).text_styles[&egui::TextStyle::Body].family,
                FontFamily::Proportional
            );
        })
        .drop_without_applying_deltas();
    }
}
