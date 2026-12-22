//! Interaction, accessibility and contrast contracts, in every built-in theme.
//!
//! These run without a GPU: they drive widgets through `AccessKit`, the way a screen reader or a
//! keyboard user would, and never look at pixels.

#![allow(missing_docs)]

use egui::accesskit::{Role, Toggled};
use egui::{Color32, Key, Ui, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_prismglass::{
    AccentPalette, CommandPalette, Density, GlassBanner, GlassButton, GlassCard, GlassCheckbox,
    GlassChoiceCard, GlassFader, GlassGroup, GlassMeter, GlassNumberField, GlassProgress,
    GlassSegmented, GlassSelect, GlassSlider, GlassTable, GlassTabs, GlassToggle, LiveBeam,
    LivePill, LiveState, PaletteCommand, PrismContextExt, PrismPreset, PrismTheme, SpectrumButton,
    TableColumn, ToastVariant, contrast_ratio,
};

fn harness<S: 'static>(
    theme: PrismTheme,
    state: S,
    mut draw: impl FnMut(&mut Ui, &mut S) + 'static,
) -> Harness<'static, S> {
    let mut themed = false;
    Harness::builder()
        .with_size(vec2(420.0, 640.0))
        .build_ui_state(
            move |ui, state| {
                if !themed {
                    egui_prismglass::install_fonts(ui.ctx());
                    ui.ctx()
                        .set_prism_theme(theme.clone().with_reduced_motion(true));
                    themed = true;
                }
                draw(ui, state);
            },
            state,
        )
}

#[test]
fn tabs_move_with_the_mouse_and_the_arrow_keys() {
    let mut h = harness(PrismTheme::spectrum_dark(), 0_usize, |ui, tab| {
        ui.add(GlassTabs::new(tab, &["Output", "Sources", "Audio"]));
        ui.add(GlassButton::secondary("After"));
    });
    h.get_by_role_and_label(Role::Tab, "Sources").click();
    h.run();
    assert_eq!(*h.state(), 1);
    h.get_by_role_and_label(Role::Tab, "Sources").focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(*h.state(), 2);
    h.key_press(Key::ArrowLeft);
    h.run();
    assert_eq!(*h.state(), 1);
    assert!(
        !h.get_by_label("After").is_focused(),
        "arrows stay in the tab bar"
    );
}

#[test]
fn select_opens_picks_and_steps() {
    let mut h = harness(PrismTheme::prism_dark(), 0_usize, |ui, value| {
        ui.add(
            GlassSelect::new("codec", value, &["H.264", "HEVC", "AV1"]).accessible_label("Codec"),
        );
    });
    assert!(h.query_by_label("AV1").is_none(), "starts closed");
    h.get_by_role(Role::ComboBox).click();
    h.run();
    h.get_by_label("AV1").click();
    h.run();
    assert_eq!(*h.state(), 2);
    assert!(h.query_by_label("HEVC").is_none(), "a choice closes it");

    // Closed, the arrows step through the options without wrapping.
    h.get_by_role(Role::ComboBox).focus();
    h.run();
    for _ in 0..4 {
        h.key_press(Key::ArrowUp);
        h.run();
    }
    assert_eq!(*h.state(), 0);
}

#[test]
fn select_survives_an_out_of_range_value_and_no_options() {
    let mut h = harness(PrismTheme::prism_light(), 9_usize, |ui, value| {
        ui.add(GlassSelect::new("a", value, &["One"]).accessible_label("A"));
        ui.add(GlassSelect::new("b", value, &[] as &[&str]).accessible_label("B"));
    });
    h.run();
    assert_eq!(*h.state(), 9, "drawing never edits the value");
}

#[test]
fn number_field_clamps_to_its_range() {
    let mut h = harness(PrismTheme::prism_dark(), 95_i32, |ui, value| {
        ui.add(
            GlassNumberField::new(value)
                .label("Opacity")
                .suffix("%")
                .range(0..=100),
        );
    });
    h.get_by_role(Role::SpinButton).focus();
    h.run();
    for _ in 0..12 {
        h.key_press(Key::ArrowUp);
        h.run();
    }
    assert_eq!(*h.state(), 100);
}

#[test]
fn banner_reports_close_and_actions() {
    let mut h = harness(
        PrismTheme::spectrum_light(),
        (0, 0),
        |ui, (closed, acted)| {
            let banner = GlassBanner::new(ToastVariant::Danger, "Connection lost")
                .body("Trying again.")
                .closable(true)
                .show(ui, |ui| ui.add(GlassButton::secondary("Retry")).clicked());
            *closed += i32::from(banner.closed);
            *acted += i32::from(banner.inner);
        },
    );
    h.get_by_label("Retry").click();
    h.run();
    h.get_by_label("Close").click();
    h.run();
    assert_eq!(*h.state(), (1, 1));
    h.get_by_label("Connection lost. Trying again.");
}

#[test]
fn group_rows_name_their_controls() {
    let mut h = harness(PrismTheme::prism_dark(), false, |ui, on| {
        GlassGroup::new().title("Video").show(ui, |rows| {
            rows.row_with("HDR", "Needs a 10-bit display.", |ui| {
                ui.add(GlassToggle::new(on))
            });
        });
    });
    h.run();
    let switch = h.get_by_role_and_label(Role::Switch, "HDR");
    assert_eq!(switch.accesskit_node().toggled(), Some(Toggled::False));
    switch.click();
    h.run();
    assert!(*h.state());
}

#[test]
fn choice_cards_are_radio_buttons() {
    let mut h = harness(PrismTheme::spectrum_dark(), 0, |ui, mode| {
        for (i, title) in ["Fast", "Safe"].into_iter().enumerate() {
            if ui.add(GlassChoiceCard::new(*mode == i, title)).clicked() {
                *mode = i;
            }
        }
    });
    h.get_by_role_and_label(Role::RadioButton, "Safe").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn table_shows_its_rows_inside_a_container_that_grows() {
    let mut h = harness(PrismTheme::prism_light(), None, |ui, picked| {
        // What `ui.columns`, cards and nested columns do: start with no height at all.
        let layout = egui::Layout::top_down(egui::Align::Min);
        ui.allocate_ui_with_layout(vec2(300.0, 0.0), layout, |ui| {
            let table = GlassTable::new("t")
                .column(TableColumn::new("Name"))
                .show(ui, 5, |row| row.text(format!("Row {}", row.index())));
            if table.clicked.is_some() {
                *picked = table.clicked;
            }
        });
    });
    h.run();
    h.get_by_role_and_label(Role::Row, "Row 4").click();
    h.run();
    assert_eq!(*h.state(), Some(4));
}

#[test]
fn an_interactive_card_is_a_button_for_the_keyboard() {
    let mut h = harness(PrismTheme::prism_dark(), false, |ui, opened| {
        let card = GlassCard::new()
            .interactive(true)
            .accessible_label("Open project")
            .show(ui, |ui| ui.label("Coastline"));
        *opened |= card.response.clicked();
    });
    h.run();
    h.get_by_role_and_label(Role::Button, "Open project")
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(*h.state());
}

#[test]
fn palette_runs_the_best_match_from_the_keyboard() {
    let state = (CommandPalette::new(), None);
    let mut h = harness(PrismTheme::prism_dark(), state, |ui, (palette, ran)| {
        let commands = [
            PaletteCommand::new("Open settings"),
            PaletteCommand::new("Start recording").group("Stream"),
        ];
        if let Some(i) = palette.show(ui.ctx(), &commands) {
            *ran = Some(i);
        }
    });
    h.state_mut().0.open();
    h.run();
    h.state_mut().0.set_query("rec");
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().1, Some(1));
    assert!(!h.state().0.is_open(), "running a command closes it");
}

/// Everything at once, in every preset, density and pointer state: no panics, no missing
/// accessible names, no text or fill that depends on one particular theme.
#[test]
fn every_component_works_in_every_preset() {
    for preset in PrismPreset::ALL {
        for density in [Density::Compact, Density::Comfortable, Density::Spacious] {
            let theme = preset.into_theme().with_density(density);
            let mut h = harness(theme, (0_usize, true, 0.5_f32), |ui, (i, on, value)| {
                ui.add(GlassTabs::new(i, &["One", "Two"]));
                ui.add(GlassSegmented::new(i, &["Day", "Week"]));
                ui.add(GlassSelect::new("s", i, &["A", "B"]).accessible_label("Select"));
                ui.add(GlassCheckbox::new(on).label("Check"));
                ui.add(GlassSlider::new(value, 0.0..=1.0).label("Slider"));
                ui.add(GlassNumberField::new(value).label("Number"));
                ui.add(GlassProgress::new(*value));
                ui.add(GlassMeter::new(-12.0).label("Level"));
                ui.add(GlassFader::new(value, 0.0..=1.0).height(60.0).label("Gain"));
                ui.add(LivePill::new(LiveState::Live, "LIVE"));
                ui.add(LiveBeam::new(*on));
                ui.add(SpectrumButton::new("Go live"));
                ui.add_enabled(false, GlassButton::primary("Disabled"));
                let _ = GlassTable::new("t")
                    .column(TableColumn::new("Name"))
                    .show(ui, 2, |row| row.text("cell"));
            });
            h.run();
            h.get_by_label("Go live").hover();
            h.run();
            h.get_by_role_and_label(Role::Tab, "Two").click();
            h.run();
            assert_eq!(h.state().0, 1, "{} / {density:?}", preset.label());
        }
    }
}

/// `top` composited over an opaque `bottom`.
fn over(bottom: Color32, top: Color32) -> Color32 {
    bottom.blend(top)
}

/// WCAG 2.1 AA for text (4.5:1) and for the parts of controls that carry meaning (3:1).
#[test]
fn text_and_controls_meet_wcag_aa() {
    let mut failures = Vec::new();
    for preset in PrismPreset::ALL {
        let theme = preset.into_theme();
        if !theme.surface_style.is_prism() {
            continue; // The classic glass presets keep their original colors.
        }
        let (p, n) = (&theme.palette, &theme.neutrals);
        let surface = over(p.canvas, n.surface);
        let raised = over(surface, n.raised);
        let mut check = |what: &str, fg: Color32, bg: Color32, min: f32| {
            let ratio = contrast_ratio(over(bg, fg), bg);
            if ratio < min {
                failures.push(format!("{}: {what} {ratio:.2} < {min}", preset.label()));
            }
        };
        for (name, bg) in [
            ("canvas", p.canvas),
            ("surface", surface),
            ("raised", raised),
        ] {
            check(&format!("primary on {name}"), p.text_primary, bg, 7.0);
            check(&format!("secondary on {name}"), p.text_secondary, bg, 4.5);
            check(&format!("muted on {name}"), p.text_muted, bg, 4.5);
        }
        let selected = over(surface, n.selected);
        check("primary on selected row", p.text_primary, selected, 7.0);
        check("secondary on selected row", p.text_secondary, selected, 4.5);
        for (name, color) in [
            ("success", p.success),
            ("warning", p.warning),
            ("danger", p.danger),
        ] {
            // Status colors are also text: field errors, deltas, table cells.
            check(name, color, surface, 4.5);
        }
        check("focus ring", theme.focus_color(), surface, 3.0);
        for accent in AccentPalette::ALL {
            let theme = theme.clone().with_accent_palette(accent);
            check(
                &format!("label on {} accent", accent.label()),
                theme.on_accent(),
                theme.palette.accent,
                4.5,
            );
            check(
                &format!("{} accent on surface", accent.label()),
                theme.palette.accent,
                surface,
                3.0,
            );
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
