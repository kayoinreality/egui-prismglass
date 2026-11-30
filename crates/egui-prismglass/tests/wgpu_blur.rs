//! Headless GPU integration test verifying real WGSL Dual-Kawase blur & Liquid Glass rendering.

#![cfg(feature = "blur-wgpu")]
#![allow(missing_docs, clippy::cast_precision_loss)]

use egui::{Area, Id, Margin, pos2, vec2};
use egui_kittest::Harness;
use egui_prismglass::blur_wgpu::wgpu::TextureFormat;
use egui_prismglass::{
    BackdropScene, BlurCapability, GlassCard, GlassElevation, PrismContextExt, PrismTheme,
    paint_prism_backdrop_ui,
};

fn build_high_contrast_checkerboard(width: u32, height: u32, cell: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height {
        for col in 0..width {
            let light = ((col / cell) + (row / cell)).is_multiple_of(2);
            if light {
                bytes.extend_from_slice(&[240, 245, 255, 255]);
            } else {
                bytes.extend_from_slice(&[14, 18, 28, 255]);
            }
        }
    }
    bytes
}

fn luma_variance(raw: &[u8], img_width: u32, x0: u32, y0: u32, w: u32, h: u32) -> f64 {
    let mut sum = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    let count = f64::from(w * h);
    for py in y0..y0 + h {
        for px in x0..x0 + w {
            let idx = ((py * img_width + px) * 4) as usize;
            let luma = 0.2126 * f64::from(raw[idx])
                + 0.7152 * f64::from(raw[idx + 1])
                + 0.0722 * f64::from(raw[idx + 2]);
            sum += luma;
            sum_sq += luma * luma;
        }
    }
    let mean = sum / count;
    (sum_sq / count) - (mean * mean)
}

#[test]
fn wgpu_dual_kawase_actually_blurs_high_contrast_backdrop() {
    let width = 320u32;
    let height = 240u32;
    let checker = build_high_contrast_checkerboard(width, height, 8);

    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(vec2(width as f32, height as f32))
        .with_pixels_per_point(1.0)
        .build_ui(move |ui| {
            let theme = PrismTheme::onyx();
            ui.ctx().set_prism_theme(theme.clone());

            if !installed {
                let provider = egui_prismglass::blur_wgpu::install_with_format(
                    ui.ctx(),
                    TextureFormat::Rgba8Unorm,
                );
                provider.set_external_backdrop_rgba8(width, height, checker.clone());
                installed = true;
            }

            assert_eq!(
                ui.ctx().prism_blur_capability(),
                BlurCapability::RealBackdrop {
                    backend: "wgpu-dual-kawase"
                }
            );

            paint_prism_backdrop_ui(ui, ui.max_rect(), &theme, 0.0, 1.0);

            Area::new(Id::NULL.with("test_blur_card"))
                .fixed_pos(pos2(90.0, 60.0))
                .show(ui.ctx(), |ui| {
                    GlassCard::new()
                        .elevation(GlassElevation::Floating)
                        .padding(Margin::same(0))
                        .show(ui, |ui| {
                            ui.allocate_exact_size(vec2(140.0, 120.0), egui::Sense::hover());
                        });
                });
        });

    harness.step();
    harness.step();

    let image = harness
        .render()
        .expect("wgpu headless render should succeed with blur-wgpu shaders");
    let raw = image.as_raw();
    let img_w = image.width();

    // Outside region (sharp checkerboard): very high luminance variance.
    let outside_var = luma_variance(raw, img_w, 10, 10, 64, 64);
    // Inside GlassCard center (Dual-Kawase blurred): dramatically smoothed variance!
    let inside_var = luma_variance(raw, img_w, 120, 88, 80, 64);

    assert!(
        outside_var > 4000.0,
        "expected sharp checkerboard outside card (var={outside_var:.1})"
    );
    assert!(
        inside_var < outside_var * 0.08,
        "expected real GPU Dual-Kawase blur inside card to crush variance (inside={inside_var:.1}, outside={outside_var:.1})"
    );
}

#[test]
fn wgpu_procedural_scenes_render_without_validation_errors() {
    for scene in [
        BackdropScene::SculptedWaves,
        BackdropScene::LiquidPrism,
        BackdropScene::ArchitecturalGrid,
    ] {
        let mut installed = false;
        let mut harness = Harness::builder()
            .with_size(vec2(256.0, 192.0))
            .with_pixels_per_point(1.0)
            .build_ui(move |ui| {
                let mut theme = PrismTheme::glacial();
                theme.backdrop_scene = scene;
                ui.ctx().set_prism_theme(theme.clone());

                if !installed {
                    egui_prismglass::blur_wgpu::install_with_format(
                        ui.ctx(),
                        TextureFormat::Rgba8Unorm,
                    );
                    installed = true;
                }

                paint_prism_backdrop_ui(ui, ui.max_rect(), &theme, 0.25, 1.0);
                GlassCard::new().show(ui, |ui| {
                    ui.allocate_exact_size(vec2(120.0, 80.0), egui::Sense::hover());
                });
            });

        harness.step();
        let image = harness
            .render()
            .expect("procedural WGSL studio scene should render cleanly");
        assert_eq!(image.width(), 256);
        assert_eq!(image.height(), 192);
    }
}

fn mean_rgb(raw: &[u8], img_width: u32, x0: u32, y0: u32, w: u32, h: u32) -> [f64; 3] {
    let mut sum = [0.0_f64; 3];
    let count = f64::from(w * h);
    for py in y0..y0 + h {
        for px in x0..x0 + w {
            let idx = ((py * img_width + px) * 4) as usize;
            sum[0] += f64::from(raw[idx]);
            sum[1] += f64::from(raw[idx + 1]);
            sum[2] += f64::from(raw[idx + 2]);
        }
    }
    [sum[0] / count, sum[1] / count, sum[2] / count]
}

#[test]
fn wgpu_fractional_zoom_below_one_positions_card_accurately() {
    let logical_w = 320u32;
    let logical_h = 240u32;
    let ppp = 0.75_f32;
    let phys_w = (logical_w as f32 * ppp).round() as u32; // 240
    let phys_h = (logical_h as f32 * ppp).round() as u32; // 180
    let checker = build_high_contrast_checkerboard(phys_w, phys_h, 6);

    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(vec2(logical_w as f32, logical_h as f32))
        .with_pixels_per_point(ppp)
        .build_ui(move |ui| {
            let theme = PrismTheme::onyx();
            ui.ctx().set_prism_theme(theme.clone());
            if !installed {
                let provider = egui_prismglass::blur_wgpu::install_with_format(
                    ui.ctx(),
                    TextureFormat::Rgba8Unorm,
                );
                provider.set_external_backdrop_rgba8(phys_w, phys_h, checker.clone());
                installed = true;
            }
            paint_prism_backdrop_ui(ui, ui.ctx().content_rect(), &theme, 0.0, 1.0);
            // Logical [160..280, 60..180] -> physical [120..210, 45..135].
            Area::new(Id::NULL.with("zoom_below_one_card"))
                .fixed_pos(pos2(160.0, 60.0))
                .show(ui.ctx(), |ui| {
                    GlassCard::new()
                        .elevation(GlassElevation::Floating)
                        .padding(Margin::same(0))
                        .show(ui, |ui| {
                            ui.allocate_exact_size(vec2(120.0, 120.0), egui::Sense::hover());
                        });
                });
        });

    harness.step();
    harness.step();
    let image = harness.render().expect("0.75x fractional zoom render");
    let raw = image.as_raw();
    let img_w = image.width();

    let outside_var = luma_variance(raw, img_w, 12, 12, 60, 60);
    // Physical region x=130..158 is inside the 0.75x card (120..210) but would be OUTSIDE if ppp was clamped to 1.0 (160..280).
    let inside_left_band_var = luma_variance(raw, img_w, 132, 60, 26, 60);

    assert!(
        outside_var > 3000.0,
        "expected sharp checkerboard outside card (var={outside_var:.1})"
    );
    assert!(
        inside_left_band_var < outside_var * 0.15,
        "card should be blurred at 0.75x scaled coords (inside={inside_left_band_var:.1}, outside={outside_var:.1})"
    );
}

#[test]
fn wgpu_backdrop_sub_rect_respects_scissor() {
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(vec2(320.0, 200.0))
        .with_pixels_per_point(1.0)
        .build_ui(move |ui| {
            let theme = PrismTheme::frost();
            ui.ctx().set_prism_theme(theme.clone());
            if !installed {
                egui_prismglass::blur_wgpu::install_with_options(
                    ui.ctx(),
                    egui_prismglass::blur_wgpu::WgpuBlurOptions::new(TextureFormat::Rgba8Unorm),
                );
                installed = true;
            }
            let full = ui.ctx().content_rect();
            ui.painter()
                .rect_filled(full, 0.0, egui::Color32::from_rgb(12, 14, 18));
            let right_half = egui::Rect::from_min_max(pos2(160.0, 0.0), pos2(320.0, 200.0));
            paint_prism_backdrop_ui(ui, right_half, &theme, 0.0, 1.0);
        });

    harness.step();
    harness.step();
    let image = harness.render().expect("sub-rect backdrop render");
    let raw = image.as_raw();
    let img_w = image.width();

    let left = mean_rgb(raw, img_w, 20, 20, 100, 160);
    let right = mean_rgb(raw, img_w, 180, 20, 100, 160);
    assert!(
        left[0] < 24.0 && left[1] < 24.0 && left[2] < 28.0,
        "left half outside backdrop rect must stay dark: {left:?}"
    );
    assert!(
        right[0] > 160.0 && right[1] > 160.0 && right[2] > 180.0,
        "right half inside Frost backdrop rect must be bright: {right:?}"
    );
}

#[test]
fn wgpu_ui_opacity_fades_glass_surface() {
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(vec2(240.0, 180.0))
        .with_pixels_per_point(1.0)
        .build_ui(move |ui| {
            let theme = PrismTheme::glacial();
            ui.ctx().set_prism_theme(theme);
            if !installed {
                egui_prismglass::blur_wgpu::install_with_format(
                    ui.ctx(),
                    TextureFormat::Rgba8Unorm,
                );
                installed = true;
            }
            ui.painter().rect_filled(
                ui.ctx().content_rect(),
                0.0,
                egui::Color32::from_rgb(235, 30, 60),
            );
            Area::new(Id::NULL.with("zero_opacity_card"))
                .fixed_pos(pos2(40.0, 30.0))
                .show(ui.ctx(), |ui| {
                    ui.set_opacity(0.0);
                    GlassCard::new()
                        .elevation(GlassElevation::Floating)
                        .padding(Margin::same(0))
                        .show(ui, |ui| {
                            ui.allocate_exact_size(vec2(160.0, 120.0), egui::Sense::hover());
                        });
                });
        });

    harness.step();
    harness.step();
    let image = harness.render().expect("zero opacity glass render");
    let center = mean_rgb(image.as_raw(), image.width(), 60, 50, 120, 80);
    assert!(
        center[0] > 225.0 && center[1] < 40.0 && center[2] < 70.0,
        "zero-opacity glass surface must leave underlying crimson untouched: {center:?}"
    );
}
