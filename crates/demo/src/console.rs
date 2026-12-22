//! The **Live console** page: a broadcast control room built only from library components.
//!
//! It works in every theme, but it is the home of [`SurfaceStyle::Spectrum`]: black, white, and
//! color that appears only when something is really on air.
//!
//! [`SurfaceStyle::Spectrum`]: egui_prismglass::SurfaceStyle::Spectrum

use egui::{Align, Color32, Layout, Margin, Rect, ScrollArea, Sense, Stroke, Ui, UiBuilder, vec2};
use egui_prismglass::{
    FontWeight, GlassButton, GlassFader, GlassGroup, GlassKbd, GlassListRow, GlassMeter,
    GlassPanel, GlassSelect, GlassSlider, GlassTabs, GlassToasts, GlassToggle, GlassTooltip, Icon,
    LiveBeam, LivePill, LiveState, PrismTheme, SectionHeader, SpectrumButton, Toast,
    paint_gradient_rect, paint_radial_glow_orb, paint_spectrum_stroke, prism_font,
    prism_numeric_font, reduced_motion,
};

use crate::studio::styled;

struct Channel {
    name: &'static str,
    gain: f32,
    muted: bool,
    /// Average level and swing of the simulated signal, in dBFS.
    signal: (f32, f32),
}

/// State of the console page.
pub struct ConsolePage {
    pub live: bool,
    /// Seconds on air; starts at a believable value so the readout is never `00:00:00`.
    elapsed: f64,
    scene: usize,
    side_tab: usize,
    source: usize,
    visible: [bool; 4],
    channels: Vec<Channel>,
    destinations: [bool; 3],
    encoder: usize,
    bitrate: f32,
    replay: bool,
}

impl Default for ConsolePage {
    fn default() -> Self {
        let channel = |name, gain, muted, signal| Channel {
            name,
            gain,
            muted,
            signal,
        };
        Self {
            live: true,
            elapsed: 5047.0,
            scene: 1,
            side_tab: 0,
            source: 0,
            visible: [true, true, true, false],
            channels: vec![
                channel("Mic", -3.0, false, (-10.0, 6.0)),
                channel("Guest", -6.0, false, (-19.0, 8.0)),
                channel("Desktop", -12.0, false, (-26.0, 5.0)),
                channel("Music", -18.0, true, (-15.0, 3.0)),
            ],
            destinations: [true, true, false],
            encoder: 0,
            bitrate: 6000.0,
            replay: true,
        }
    }
}

const SCENES: [&str; 4] = ["Starting soon", "Interview", "Screen share", "Credits"];
const SOURCES: [(Icon, &str, &str); 4] = [
    (Icon::Camera, "Main camera", "1080p60"),
    (Icon::User, "Guest feed", "720p30"),
    (Icon::Text, "Lower third", "Text"),
    (Icon::Image, "Watermark", "PNG"),
];
const HEADER: f32 = 56.0;

fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

impl ConsolePage {
    /// Renders the console into `rect`.
    pub fn show(&mut self, ui: &mut Ui, rect: Rect, theme: &PrismTheme, toasts: &mut GlassToasts) {
        if self.live {
            self.elapsed += f64::from(ui.input(|i| i.stable_dt).min(0.1));
            // The clock needs one frame per second; the meters, one per screen refresh.
            let next = if reduced_motion(ui.ctx()) { 0.25 } else { 0.0 };
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f32(next));
        }
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            ui.set_clip_rect(rect);
            let header = Rect::from_min_size(rect.min, vec2(rect.width(), HEADER));
            self.header(ui, header, theme, toasts);
            let beam = Rect::from_min_size(header.left_bottom(), vec2(rect.width(), 2.0));
            ui.painter().hline(
                rect.x_range(),
                header.bottom() + 0.5,
                Stroke::new(1.0, theme.neutrals.border),
            );
            ui.place(beam, LiveBeam::new(self.live));

            let body = Rect::from_min_max(beam.left_bottom(), rect.max).shrink(20.0);
            let gap = 20.0;
            let left_w = if body.width() > 620.0 { 208.0 } else { 0.0 };
            let right_w = if body.width() > 880.0 { 264.0 } else { 0.0 };
            let mut center = body;
            if left_w > 0.0 {
                center.min.x += left_w + gap;
                let left = body.with_max_x(body.min.x + left_w);
                column(ui, left, "scenes", |ui| self.scenes(ui));
            }
            if right_w > 0.0 {
                center.max.x -= right_w + gap;
                let right = body.with_min_x(body.max.x - right_w);
                column(ui, right, "output", |ui| self.output(ui));
            }
            column(ui, center, "stage", |ui| {
                self.stage(ui, theme);
                ui.add_space(16.0);
                self.mixer(ui, theme);
            });
        });
    }

    fn header(&mut self, ui: &mut Ui, rect: Rect, theme: &PrismTheme, toasts: &mut GlassToasts) {
        let builder = UiBuilder::new()
            .max_rect(rect.shrink2(vec2(20.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center));
        ui.scope_builder(builder, |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            if self.live {
                ui.add(LivePill::new(LiveState::Live, "LIVE").time(clock(self.elapsed)));
            } else {
                ui.add(LivePill::new(LiveState::Ready, "Preview"));
            }
            if rect.width() > 560.0 {
                let health = if self.live {
                    format!("{:.0} kb/s   60 fps   0 dropped", self.bitrate)
                } else {
                    "Not transmitting".to_owned()
                };
                ui.label(
                    egui::RichText::new(health)
                        .font(prism_numeric_font(ui.ctx(), 12.0, FontWeight::Regular))
                        .color(theme.palette.text_secondary),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if self.live {
                    if ui.add(GlassButton::danger("End stream")).clicked() {
                        self.live = false;
                        toasts.add(
                            Toast::info("Stream ended")
                                .body(format!("On air for {}.", clock(self.elapsed))),
                        );
                    }
                } else if ui
                    .add(SpectrumButton::new("Go live").icon(Icon::Broadcast))
                    .clicked()
                {
                    self.live = true;
                    self.elapsed = 0.0;
                }
                let replay = ui.add(GlassButton::icon_only(Icon::Replay));
                GlassTooltip::new("Save replay")
                    .detail("Writes the last 30 seconds to disk.")
                    .shortcut(["F9"])
                    .show(&replay);
                if replay.clicked() {
                    toasts.add(Toast::success("Replay saved").body("30 s · 24 MB"));
                }
            });
        });
    }

    fn scenes(&mut self, ui: &mut Ui) {
        ui.add(SectionHeader::new("Scenes").count(SCENES.len() as u32));
        for (i, scene) in SCENES.into_iter().enumerate() {
            let row = GlassListRow::new()
                .title(scene)
                .trailing((i + 1).to_string())
                .selected(self.scene == i);
            if ui.add(row).clicked() {
                self.scene = i;
            }
        }
        ui.add_space(16.0);
        ui.add(SectionHeader::new("Sources").count(SOURCES.len() as u32));
        for (i, (icon, name, meta)) in SOURCES.into_iter().enumerate() {
            let row = GlassListRow::new()
                .icon(if self.visible[i] { icon } else { Icon::EyeOff })
                .title(name)
                .trailing(meta)
                .selected(self.source == i);
            let response = ui.add(row);
            if response.clicked() {
                self.source = i;
            }
            if response.double_clicked() {
                self.visible[i] = !self.visible[i];
            }
        }
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.add(GlassKbd::combo(["Ctrl", "K"]));
            let theme = PrismTheme::from_ctx(ui.ctx());
            ui.label(styled(
                ui.ctx(),
                "Search every action",
                12.0,
                FontWeight::Regular,
                theme.palette.text_muted,
            ));
        });
    }

    fn output(&mut self, ui: &mut Ui) {
        ui.add(GlassTabs::new(
            &mut self.side_tab,
            &["Output", "Destinations"],
        ));
        ui.add_space(14.0);
        if self.side_tab == 1 {
            GlassGroup::new()
                .footer("Changes apply to the next stream.")
                .show(ui, |rows| {
                    for (name, on) in ["YouTube", "Twitch", "Custom RTMP"]
                        .into_iter()
                        .zip(&mut self.destinations)
                    {
                        rows.row(name, |ui| ui.add(GlassToggle::new(on)));
                    }
                });
            return;
        }
        GlassGroup::new().title("Video").show(ui, |rows| {
            rows.row("Encoder", |ui| {
                ui.add(
                    GlassSelect::new("encoder", &mut self.encoder, &["NVENC", "x264", "AV1"])
                        .width(112.0),
                )
            });
            rows.custom(|ui| {
                ui.add(
                    GlassSlider::new(&mut self.bitrate, 1000.0..=12000.0)
                        .label("Bitrate (kb/s)")
                        .decimals(0),
                );
            });
        });
        ui.add_space(16.0);
        GlassGroup::new().title("Recording").show(ui, |rows| {
            rows.row_with("Replay buffer", "Keeps the last 30 s.", |ui| {
                ui.add(GlassToggle::new(&mut self.replay))
            });
            rows.disclosure("advanced", "Advanced", |rows| {
                rows.row("Container", |ui| ui.label("MKV"));
                rows.row("Audio tracks", |ui| ui.label("4"));
            });
        });
    }

    /// The program monitor. On air, its frame is the only spectrum on the page besides the beam.
    fn stage(&self, ui: &mut Ui, theme: &PrismTheme) {
        let width = ui.available_width();
        let height = (width * 9.0 / 16.0).min((ui.available_height() - 250.0).max(140.0));
        let (outer, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let rect = outer.shrink(3.0);
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let radius = 10.0;
        paint_gradient_rect(
            &painter,
            rect,
            radius,
            Color32::from_rgb(16, 18, 34),
            Color32::from_rgb(48, 30, 58),
        );
        let at = |x: f32, y: f32| rect.lerp_inside(vec2(x, y));
        paint_radial_glow_orb(
            &painter,
            at(0.5, 1.1),
            rect.width() * 0.45,
            Color32::from_rgba_unmultiplied(214, 118, 72, 170),
        );
        // Two people talking, as silhouettes.
        for (x, scale) in [(0.32, 1.0), (0.69, 0.92)] {
            let unit = rect.height() * 0.17 * scale;
            let head = at(x, 0.50);
            let ink = Color32::from_rgb(12, 12, 20);
            painter.circle_filled(head, unit, ink);
            let body =
                Rect::from_center_size(head + vec2(0.0, unit * 3.0), vec2(unit * 4.4, unit * 3.4));
            painter.rect_filled(body, unit * 1.5, ink);
        }
        if self.visible[2] {
            let font = prism_font(ui.ctx(), 13.0, FontWeight::Semibold);
            let text =
                painter.layout_no_wrap("The craft of small tools".to_owned(), font, Color32::WHITE);
            let pad = vec2(12.0, 7.0);
            let min = rect.left_bottom() + vec2(16.0, -16.0 - text.size().y - pad.y * 2.0);
            let plate = Rect::from_min_size(min, text.size() + pad * 2.0);
            painter.rect_filled(plate, 6.0, Color32::from_black_alpha(190));
            painter.galley(plate.min + pad, text, Color32::WHITE);
        }
        if self.live {
            let painter = ui.painter();
            let frame = outer.shrink(1.0);
            paint_spectrum_stroke(painter, frame, radius + 2.0, 2.0, &theme.spectrum, 0.0);
        } else {
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, theme.neutrals.border_strong),
                egui::StrokeKind::Outside,
            );
        }
    }

    fn mixer(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        let time = ui.input(|i| i.time) as f32;
        let ctx = ui.ctx().clone();
        // Whatever the stage leaves: longer faders are finer faders.
        let throw = (ui.available_height() - 112.0).clamp(120.0, 240.0);
        GlassPanel::new().padding(Margin::same(16)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let count = self.channels.len();
            ui.columns(count, |columns| {
                for (i, (ui, channel)) in columns.iter_mut().zip(&mut self.channels).enumerate() {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    let color = if channel.muted {
                        theme.palette.text_muted
                    } else {
                        theme.palette.text_primary
                    };
                    ui.label(styled(&ctx, channel.name, 12.0, FontWeight::Medium, color));
                    let phase = time * (2.1 + i as f32 * 0.7) + i as f32 * 1.9;
                    let wave = phase.sin() * 0.6 + (phase * 2.7).sin() * 0.4;
                    let (mean, swing) = channel.signal;
                    let level = mean + swing * wave + channel.gain * 0.5;
                    ui.horizontal(|ui| {
                        ui.add(
                            GlassFader::new(&mut channel.gain, -60.0..=6.0)
                                .label(channel.name)
                                .suffix(" dB")
                                .height(throw)
                                .muted(channel.muted),
                        );
                        ui.add(
                            GlassMeter::channels(&[level, level - 1.8])
                                .id_salt(channel.name)
                                .label(format!("{} level", channel.name))
                                .vertical(throw)
                                .thickness(5.0)
                                .muted(channel.muted),
                        );
                    });
                    ui.horizontal(|ui| {
                        let icon = if channel.muted {
                            Icon::VolumeMute
                        } else {
                            Icon::Volume
                        };
                        let mute = ui
                            .add(GlassButton::icon_only(icon).min_size(vec2(28.0, 28.0)))
                            .accessible_name(format!("Mute {}", channel.name));
                        if mute.clicked() {
                            channel.muted = !channel.muted;
                        }
                        ui.label(
                            egui::RichText::new(format!("{:.1} dB", channel.gain))
                                .font(prism_numeric_font(&ctx, 11.5, FontWeight::Regular))
                                .color(theme.palette.text_secondary),
                        );
                    });
                }
            });
        });
    }
}

fn column(ui: &mut Ui, rect: Rect, id: &str, contents: impl FnOnce(&mut Ui)) {
    ui.scope_builder(UiBuilder::new().max_rect(rect).id_salt(id), |ui| {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                contents(ui);
            });
    });
}
