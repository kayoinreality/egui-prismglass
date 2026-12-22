//! Golden snapshots of the v0.5 components, in the themes where they differ the most.
//!
//! Refresh with `PRISMGLASS_UPDATE_SNAPSHOTS=1 cargo test -p egui-prismglass
//! --features blur-wgpu,geist --test components -- --test-threads=1`, and look at every image
//! before committing it.

#![cfg(all(feature = "blur-wgpu", feature = "geist"))]
#![allow(missing_docs)]

use std::path::Path;

use egui::{Margin, Ui, vec2};
use egui_kittest::Harness;
use egui_prismglass::blur_wgpu::wgpu::TextureFormat;
use egui_prismglass::{
    BadgeVariant, CommandPalette, GlassBadge, GlassBanner, GlassButton, GlassCheckbox,
    GlassChoiceCard, GlassFader, GlassGroup, GlassMeter, GlassNumberField, GlassPanel,
    GlassSegmented, GlassSelect, GlassSlider, GlassTable, GlassTabs, GlassToggle, Icon, LiveBeam,
    LivePill, LiveState, PaletteCommand, PrismContextExt, PrismTheme, SpectrumButton, TableColumn,
    TableSort, ToastVariant, paint_prism_backdrop_ui,
};
use image::RgbaImage;

const PPP: f32 = 2.0;

fn render(
    size: egui::Vec2,
    theme: PrismTheme,
    mut draw: impl FnMut(&mut Ui) + 'static,
) -> RgbaImage {
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(PPP)
        .build_ui(move |ui| {
            if !installed {
                egui_prismglass::blur_wgpu::install_with_format(
                    ui.ctx(),
                    TextureFormat::Rgba8Unorm,
                );
                egui_prismglass::install_fonts(ui.ctx());
                // Goldens show resting states: no transition may be caught half way.
                ui.ctx()
                    .set_prism_theme(theme.clone().with_reduced_motion(true));
                installed = true;
            }
            paint_prism_backdrop_ui(ui, ui.ctx().content_rect(), &theme, 0.0, 1.0);
            draw(ui);
        });
    for _ in 0..4 {
        harness.step();
    }
    harness.render().expect("headless wgpu should render")
}

fn check(name: &str, actual: &RgbaImage) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(format!("{name}.png"));
    if std::env::var("PRISMGLASS_UPDATE_SNAPSHOTS").is_ok_and(|v| v == "1") {
        actual.save(&path).expect("write golden snapshot");
        return;
    }
    let expected = image::open(&path)
        .unwrap_or_else(|e| panic!("missing golden snapshot {}: {e}", path.display()))
        .to_rgba8();
    assert_eq!(actual.dimensions(), expected.dimensions(), "{name}");
    let mut sum = 0_u64;
    let mut over = 0_usize;
    for (a, e) in actual.pixels().zip(expected.pixels()) {
        let deltas = a.0.iter().zip(e.0).map(|(a, e)| a.abs_diff(e));
        sum += deltas.clone().map(u64::from).sum::<u64>();
        over += usize::from(deltas.max() > Some(4));
    }
    let pixels = f64::from(actual.width() * actual.height());
    let (mae, over) = (sum as f64 / (pixels * 4.0), over as f64 * 100.0 / pixels);
    assert!(
        mae <= 1.5 && over <= 0.5,
        "golden snapshot `{name}` diverged: MAE={mae:.3}, pixels over tolerance={over:.3}%"
    );
}

fn controls(theme: PrismTheme) -> RgbaImage {
    let (mut tab, mut encoder, mut preset, mut mode) = (0, 0, 9, 0);
    let (mut x, mut opacity, mut volume) = (128.0_f32, 80_u8, 0.6_f32);
    let (mut hdr, mut low, mut sync, mut seg) = (true, false, true, 1);
    render(vec2(480.0, 640.0), theme, move |ui| {
        egui::Frame::NONE.inner_margin(16).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 12.0);
            ui.add(
                GlassTabs::new(&mut tab, &["Output", "Sources", "Audio"]).counts(&[
                    None,
                    Some(4),
                    None,
                ]),
            );
            let _ = GlassBanner::new(ToastVariant::Warning, "Disk almost full")
                .body("About 12 minutes of recording left.")
                .closable(true)
                .show(ui, |ui| ui.add(GlassButton::secondary("Free up space")));
            ui.horizontal(|ui| {
                ui.add(GlassButton::primary("Save"));
                ui.add(GlassButton::secondary("Cancel"));
                ui.add(GlassButton::ghost("Reset"));
                ui.add(GlassButton::danger("Delete"));
                ui.add(GlassSegmented::new(&mut seg, &["Day", "Week"]));
            });
            GlassGroup::new()
                .title("Video")
                .footer("Changes apply to the next recording.")
                .show(ui, |rows| {
                    rows.row("Encoder", |ui| {
                        ui.add(GlassSelect::new(
                            "encoder",
                            &mut encoder,
                            &["NVENC H.264", "x264"],
                        ))
                    });
                    rows.row_with("HDR", "Needs a display with 10-bit color.", |ui| {
                        ui.add(GlassToggle::new(&mut hdr))
                    });
                    rows.row("Preset", |ui| {
                        let select = ui.add(
                            GlassSelect::new("preset", &mut preset, &["Fast"])
                                .placeholder("Choose…")
                                .width(110.0),
                        );
                        ui.add(GlassToggle::new(&mut low))
                            .accessible_name("Low latency preset");
                        select
                    });
                    rows.custom(|ui| {
                        ui.add(GlassSlider::new(&mut volume, 0.0..=1.0).label("Sharpness"));
                    });
                });
            ui.horizontal(|ui| {
                ui.add(GlassNumberField::new(&mut x).label("X").suffix(" px"));
                ui.add(
                    GlassNumberField::new(&mut opacity)
                        .label("Opacity")
                        .suffix("%")
                        .width(120.0),
                );
                ui.add(GlassCheckbox::new(&mut sync).label("Sync"));
                ui.add(GlassBadge::new("Ready").variant(BadgeVariant::Success));
            });
            ui.columns(2, |columns| {
                for (i, (icon, title, text)) in [
                    (Icon::Bolt, "Low latency", "Under one second."),
                    (Icon::CheckCircle, "Quality", "Two seconds of buffer."),
                ]
                .into_iter()
                .enumerate()
                {
                    let card = GlassChoiceCard::new(mode == i, title)
                        .icon(icon)
                        .description(text);
                    if columns[i].add(card).clicked() {
                        mode = i;
                    }
                }
            });
        });
    })
}

fn console(theme: PrismTheme) -> RgbaImage {
    let mut gains = [0.0_f32, -12.0, -30.0];
    let mut sort = Some(TableSort {
        column: 2,
        descending: true,
    });
    render(vec2(560.0, 280.0), theme, move |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::Frame::NONE.inner_margin(12).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(LivePill::new(LiveState::Live, "LIVE").time("01:24:07"));
                ui.add(LivePill::new(LiveState::Pending, "Reconnecting"));
                ui.add(LivePill::new(LiveState::Ready, "Preview"));
                ui.add(LivePill::new(LiveState::Offline, "Offline"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(SpectrumButton::new("Go live").icon(Icon::Broadcast));
                });
            });
        });
        ui.add(LiveBeam::new(true));
        egui::Frame::NONE.inner_margin(12).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                GlassPanel::new()
                    .fill_width(false)
                    .padding(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(150.0);
                        ui.horizontal(|ui| {
                            for (i, gain) in gains.iter_mut().enumerate() {
                                let level = [-4.0, -20.0, -14.0][i];
                                ui.add(GlassFader::new(gain, -60.0..=6.0).muted(i == 2));
                                ui.add(
                                    GlassMeter::channels(&[level, level - 4.0])
                                        .vertical(140.0)
                                        .thickness(4.0)
                                        .muted(i == 2),
                                );
                            }
                        });
                        ui.add_space(12.0);
                        ui.add(GlassMeter::new(-1.0));
                    });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    let rows = [
                        ("Opening titles with a long name.mov", "Video", "1,204"),
                        ("Interview.wav", "Audio", "310"),
                        ("Lower third.png", "Image", "2"),
                    ];
                    let _ = GlassTable::new("files")
                        .column(TableColumn::new("Name").flex(2.0).sortable())
                        .column(TableColumn::new("Kind").width(80.0))
                        .column(TableColumn::new("MB").width(80.0).right().sortable())
                        .selected(Some(1))
                        .sort(&mut sort)
                        .show(ui, rows.len(), |row| {
                            let (name, kind, size) = rows[row.index()];
                            row.text(name);
                            row.muted(kind);
                            row.number(size);
                        });
                });
            });
        });
    })
}

fn palette(theme: PrismTheme) -> RgbaImage {
    let mut palette = CommandPalette::new();
    palette.open();
    palette.set_query("sta");
    let commands = [
        PaletteCommand::new("Start recording")
            .group("Stream")
            .icon(Icon::Record)
            .shortcut(["Ctrl", "R"]),
        PaletteCommand::new("Restart encoder")
            .group("Stream")
            .icon(Icon::Refresh),
        PaletteCommand::new("Show statistics")
            .group("View")
            .icon(Icon::Chart)
            .shortcut(["F9"]),
        PaletteCommand::new("Install update")
            .group("App")
            .icon(Icon::Download)
            .enabled(false),
    ];
    render(vec2(640.0, 540.0), theme, move |ui| {
        palette.show(ui.ctx(), &commands);
    })
}

#[test]
fn component_goldens() {
    check(
        "v05_controls_prism_dark",
        &controls(PrismTheme::prism_dark()),
    );
    check(
        "v05_controls_prism_light",
        &controls(PrismTheme::prism_light()),
    );
    check(
        "v05_controls_spectrum_dark",
        &controls(PrismTheme::spectrum_dark()),
    );
    check(
        "v05_controls_spectrum_light",
        &controls(PrismTheme::spectrum_light()),
    );
    check(
        "v05_console_spectrum_dark",
        &console(PrismTheme::spectrum_dark()),
    );
    check("v05_console_prism_dark", &console(PrismTheme::prism_dark()));
    check(
        "v05_palette_spectrum_dark",
        &palette(PrismTheme::spectrum_dark()),
    );
    check(
        "v05_palette_prism_glass_light",
        &palette(PrismTheme::prism_glass_light()),
    );
}
