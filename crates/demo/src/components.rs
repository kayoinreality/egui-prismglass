//! The **Components** page of Prism Studio: every widget of the library, in five tabs.

use egui::{Align, Layout, Margin, Rect, RichText, ScrollArea, Ui, UiBuilder, vec2};
use egui_prismglass::{
    BadgeVariant, FontWeight, GlassBadge, GlassBanner, GlassButton, GlassCard, GlassCheckbox,
    GlassChip, GlassChoiceCard, GlassElevation, GlassEmptyState, GlassFader, GlassGroup, GlassIcon,
    GlassKbd, GlassListRow, GlassMenu, GlassMeter, GlassModal, GlassNumberField, GlassPopover,
    GlassProgress, GlassSegmented, GlassSelect, GlassSlider, GlassTable, GlassTabs, GlassTextField,
    GlassToasts, GlassToggle, GlassTooltip, Icon, LiveBeam, LivePill, LiveState, MenuItem,
    PrismTheme, SectionHeader, SpectrumButton, TableColumn, TableSort, Toast, ToastAnchor,
    ToastVariant, prism_font,
};

/// A tab of the gallery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GallerySection {
    /// Buttons, selection controls and settings groups.
    #[default]
    Controls,
    /// Text and number input.
    Inputs,
    /// Tables, lists and small display pieces.
    Data,
    /// Menus, popovers, dialogs, banners and toasts.
    Overlays,
    /// Broadcast components: the Spectrum signals and audio meters.
    Live,
}

impl GallerySection {
    const ALL: [Self; 5] = [
        Self::Controls,
        Self::Inputs,
        Self::Data,
        Self::Overlays,
        Self::Live,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Controls => "Controls",
            Self::Inputs => "Inputs",
            Self::Data => "Data",
            Self::Overlays => "Overlays",
            Self::Live => "Live",
        }
    }
}

struct FileRow {
    name: &'static str,
    kind: &'static str,
    megabytes: u32,
}

const fn file(name: &'static str, kind: &'static str, megabytes: u32) -> FileRow {
    FileRow {
        name,
        kind,
        megabytes,
    }
}

/// State of the components gallery.
#[allow(clippy::struct_excessive_bools)]
pub struct ComponentsPage {
    pub section: GallerySection,
    files: Vec<FileRow>,
    file: Option<usize>,
    file_sort: Option<TableSort>,
    encoder: usize,
    latency: usize,
    position: [f32; 2],
    opacity: u8,
    gain: f32,
    on_air: bool,
    banner: bool,
    sync: bool,
    pub query: String,
    pub name: String,
    pub stream_key: String,
    pub server: String,
    pub notes: String,
    pub tab: usize,
    pub selected_row: usize,
    pub filters: [bool; 3],
    pub modal_open: bool,
    pub modal_confirm: String,
    pub snap: bool,
    pub hdr: bool,
    pub bitrate: f32,
    pub anchor: usize,
    pub icon_filter: String,
    pub last_action: String,
}

impl Default for ComponentsPage {
    fn default() -> Self {
        Self {
            section: GallerySection::default(),
            files: vec![
                file("Opening titles.mov", "Video", 1204),
                file("Interview, second take, wide angle.mov", "Video", 980),
                file("Interview.wav", "Audio", 310),
                file("Theme song.flac", "Audio", 42),
                file("Lower third.png", "Image", 2),
            ],
            file: Some(2),
            file_sort: Some(TableSort {
                column: 2,
                descending: true,
            }),
            encoder: 0,
            latency: 0,
            position: [128.0, 72.0],
            opacity: 80,
            gain: -6.0,
            on_air: true,
            banner: true,
            sync: true,
            query: String::new(),
            name: "Main camera".to_owned(),
            stream_key: "abc".to_owned(),
            server: "rtmp://live.example.com/app".to_owned(),
            notes: String::new(),
            tab: 0,
            selected_row: 0,
            filters: [true, false, true],
            modal_open: false,
            modal_confirm: String::new(),
            snap: true,
            hdr: false,
            bitrate: 6000.0,
            anchor: 0,
            icon_filter: String::new(),
            last_action: "—".to_owned(),
        }
    }
}

const ANCHORS: [ToastAnchor; 3] = [
    ToastAnchor::BottomRight,
    ToastAnchor::TopRight,
    ToastAnchor::BottomCenter,
];

fn title(ui: &Ui, text: &str, theme: &PrismTheme) -> RichText {
    RichText::new(text)
        .font(prism_font(ui.ctx(), 14.0, FontWeight::Semibold))
        .color(theme.palette.text_primary)
}

fn caption(ui: &Ui, text: &str, theme: &PrismTheme) -> RichText {
    RichText::new(text)
        .font(prism_font(ui.ctx(), 12.0, FontWeight::Regular))
        .color(theme.palette.text_muted)
}

/// A titled card in the gallery grid.
fn card(ui: &mut Ui, theme: &PrismTheme, heading: &str, sub: &str, add: impl FnOnce(&mut Ui)) {
    GlassCard::new()
        .elevation(GlassElevation::Subtle)
        .padding(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.label(title(ui, heading, theme));
            ui.label(caption(ui, sub, theme));
            ui.add_space(4.0);
            add(ui);
        });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

/// Two equal columns, or one after the other when the page is narrow.
fn two_columns<S>(ui: &mut Ui, state: &mut S, mut add: impl FnMut(&mut S, &mut Ui, Side)) {
    const GAP: f32 = 16.0;
    let width = ui.available_width();
    if width <= 620.0 {
        add(state, ui, Side::Left);
        ui.add_space(GAP);
        add(state, ui, Side::Right);
        return;
    }
    let column = ((width - GAP) * 0.5).floor();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        for side in [Side::Left, Side::Right] {
            let layout = Layout::top_down(Align::Min);
            ui.allocate_ui_with_layout(vec2(column, 0.0), layout, |ui| {
                ui.set_width(column);
                ui.spacing_mut().item_spacing.y = 0.0;
                add(state, ui, side);
            });
        }
    });
}

impl ComponentsPage {
    /// Renders the gallery into `rect`; toasts are pushed into the app-wide queue.
    pub fn show(&mut self, ui: &mut Ui, rect: Rect, theme: &PrismTheme, toasts: &mut GlassToasts) {
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            ui.set_clip_rect(rect);
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(20.0);
                    ui.horizontal(|ui| {
                        let pad_x = if rect.width() < 520.0 { 12.0 } else { 24.0 };
                        ui.add_space(pad_x);
                        ui.vertical(|ui| {
                            ui.set_width((rect.width() - pad_x * 2.0).max(160.0));
                            self.contents(ui, theme, toasts);
                        });
                    });
                    ui.add_space(24.0);
                });
        });

        self.modal(ui, theme, toasts);
    }

    fn contents(&mut self, ui: &mut Ui, theme: &PrismTheme, toasts: &mut GlassToasts) {
        ui.label(
            RichText::new("Components")
                .font(prism_font(ui.ctx(), 20.0, FontWeight::Semibold))
                .color(theme.palette.text_primary),
        );
        ui.label(caption(
            ui,
            "Every widget, in the current theme. Switch mode, material, accent and density in the \
             sidebar.",
            theme,
        ));
        ui.add_space(10.0);
        let mut index = GallerySection::ALL
            .iter()
            .position(|s| *s == self.section)
            .unwrap_or(0);
        ui.add(GlassTabs::new(
            &mut index,
            &GallerySection::ALL.map(GallerySection::label),
        ));
        self.section = GallerySection::ALL[index];
        ui.add_space(20.0);

        match self.section {
            GallerySection::Controls => {
                two_columns(ui, self, |page, ui, side| match side {
                    Side::Left => {
                        Self::buttons(ui, theme, toasts);
                        ui.add_space(16.0);
                        page.choices(ui, theme);
                    }
                    Side::Right => page.settings(ui),
                });
            }
            GallerySection::Inputs => {
                two_columns(ui, self, |page, ui, side| match side {
                    Side::Left => page.inputs(ui, theme),
                    Side::Right => page.numbers(ui, theme),
                });
            }
            GallerySection::Data => {
                two_columns(ui, self, |page, ui, side| match side {
                    Side::Left => {
                        page.table(ui, theme);
                        ui.add_space(16.0);
                        Self::display(ui, theme);
                    }
                    Side::Right => page.kit(ui, theme),
                });
                ui.add_space(16.0);
                self.icons(ui, theme);
            }
            GallerySection::Overlays => {
                two_columns(ui, self, |page, ui, side| match side {
                    Side::Left => page.overlays(ui, theme, toasts),
                    Side::Right => page.feedback(ui, theme),
                });
            }
            GallerySection::Live => {
                two_columns(ui, self, |page, ui, side| match side {
                    Side::Left => page.signals(ui, theme),
                    Side::Right => page.audio(ui, theme),
                });
            }
        }
    }

    fn choices(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "Choosing",
            "Segments for a few short options, cards when each one needs explaining.",
            |ui| {
                ui.add(
                    GlassSegmented::new(&mut self.tab, &["All", "Errors", "Warnings"])
                        .optional_counts(&[Some(24), None, Some(3)]),
                );
                for (i, (icon, title, text)) in [
                    (
                        Icon::Bolt,
                        "Low latency",
                        "Under one second, for live chat.",
                    ),
                    (
                        Icon::CheckCircle,
                        "Quality",
                        "Two seconds of buffer, fewer drops.",
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    let card = GlassChoiceCard::new(self.latency == i, title)
                        .icon(icon)
                        .description(text);
                    if ui.add(card).clicked() {
                        self.latency = i;
                    }
                }
            },
        );
    }

    fn settings(&mut self, ui: &mut Ui) {
        GlassGroup::new()
            .title("Settings group")
            .footer(
                "GlassGroup lines up labels, hints and controls, and names each control for \
                     screen readers.",
            )
            .show(ui, |rows| {
                rows.row("Encoder", |ui| {
                    ui.add(GlassSelect::new(
                        "encoder",
                        &mut self.encoder,
                        &["NVENC H.264", "NVENC HEVC", "x264", "SVT-AV1"],
                    ))
                });
                rows.row_with("HDR", "Needs a display with 10-bit color.", |ui| {
                    ui.add(GlassToggle::new(&mut self.hdr))
                });
                rows.row("Snap to grid", |ui| {
                    ui.add(GlassToggle::new(&mut self.snap))
                });
                rows.custom(|ui| {
                    ui.add(
                        GlassSlider::new(&mut self.bitrate, 1000.0..=20000.0)
                            .label("Bitrate (kb/s)")
                            .decimals(0),
                    );
                });
                rows.disclosure("advanced", "Advanced", |rows| {
                    rows.row("Keyframes", |ui| ui.label("2 s"));
                    rows.row("Profile", |ui| ui.label("High"));
                });
            });
    }

    fn numbers(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "GlassNumberField & GlassSelect",
            "Drag to scrub, click to type, arrow keys to step.",
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (label, value) in ["X", "Y"].into_iter().zip(&mut self.position) {
                        ui.add(
                            GlassNumberField::new(value)
                                .label(label)
                                .suffix(" px")
                                .decimals(0),
                        );
                    }
                    ui.add(
                        GlassNumberField::new(&mut self.opacity)
                            .label("Opacity")
                            .suffix("%")
                            .range(0..=100)
                            .width(124.0),
                    );
                });
                ui.add(
                    GlassSelect::new(
                        "encoder-input",
                        &mut self.encoder,
                        &["NVENC H.264", "NVENC HEVC", "x264", "SVT-AV1"],
                    )
                    .icon(Icon::Sliders)
                    .accessible_label("Encoder")
                    .width(ui.available_width()),
                );
                ui.add(GlassCheckbox::new(&mut self.sync).label("Keep audio in sync"));
            },
        );
    }

    fn table(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "GlassTable",
            "Sorting, selection, arrow keys, and only visible rows are laid out.",
            |ui| {
                let table = GlassTable::new("files")
                    .column(TableColumn::new("Name").flex(2.0).sortable())
                    .column(TableColumn::new("Kind").width(72.0))
                    .column(TableColumn::new("MB").width(76.0).right().sortable())
                    .selected(self.file)
                    .sort(&mut self.file_sort)
                    .show(ui, self.files.len(), |row| {
                        let file = &self.files[row.index()];
                        row.text(file.name);
                        row.muted(file.kind);
                        row.number(file.megabytes.to_string());
                    });
                if table.clicked.is_some() {
                    self.file = table.clicked;
                }
                if table.sort_changed
                    && let Some(sort) = self.file_sort
                {
                    let selected = self.file.map(|i| self.files[i].name);
                    self.files.sort_by(|a, b| {
                        sort.order(if sort.column == 0 {
                            a.name.cmp(b.name)
                        } else {
                            a.megabytes.cmp(&b.megabytes)
                        })
                    });
                    self.file = self.files.iter().position(|f| Some(f.name) == selected);
                }
            },
        );
    }

    fn display(ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "Badges & progress",
            "Status always has a word, never only a color.",
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(GlassBadge::new("Ready").variant(BadgeVariant::Success));
                    ui.add(GlassBadge::new("Draft").variant(BadgeVariant::Neutral));
                    ui.add(GlassBadge::new("Beta").variant(BadgeVariant::Accent));
                });
                ui.add(GlassProgress::new(0.64));
            },
        );
    }

    fn feedback(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "GlassBanner",
            "For a condition that stays true, next to what it affects.",
            |ui| {
                if self.banner {
                    let banner = GlassBanner::new(ToastVariant::Warning, "Disk almost full")
                        .body("12 minutes left.")
                        .closable(true)
                        .show(ui, |ui| ui.add(GlassButton::secondary("Free up")));
                    self.banner = !banner.closed;
                }
                let _ = GlassBanner::new(ToastVariant::Danger, "YouTube refused the key").show(
                    ui,
                    |ui| {
                        ui.add(GlassButton::secondary("Edit key"));
                    },
                );
                let _ = GlassBanner::new(ToastVariant::Success, "Backup finished")
                    .body("1,204 files.")
                    .show(ui, |_| {});
                if !self.banner && ui.add(GlassButton::ghost("Show it again")).clicked() {
                    self.banner = true;
                }
            },
        );
        ui.add_space(16.0);
        card(
            ui,
            theme,
            "GlassTooltip",
            "A name, an optional sentence, and the shortcut.",
            |ui| {
                ui.horizontal(|ui| {
                    for (icon, name, detail, key) in [
                        (Icon::Undo, "Undo", "Reverts the last edit.", "Ctrl"),
                        (Icon::Record, "Record", "Saves to the Videos folder.", "F9"),
                        (Icon::Lock, "Lock", "Prevents accidental moves.", "L"),
                    ] {
                        let button = ui.add(GlassButton::icon_only(icon)).accessible_name(name);
                        GlassTooltip::new(name)
                            .detail(detail)
                            .shortcut(if key == "Ctrl" {
                                vec!["Ctrl", "Z"]
                            } else {
                                vec![key]
                            })
                            .show(&button);
                    }
                    ui.label(caption(ui, "Hover them.", theme));
                });
            },
        );
    }

    fn signals(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "The spectrum is the signal",
            "Full color only while something is on air. Everything else stays quiet.",
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(LivePill::new(LiveState::Live, "LIVE").time("01:24:07"));
                    ui.add(LivePill::new(LiveState::Pending, "Reconnecting"));
                    ui.add(LivePill::new(LiveState::Ready, "Preview"));
                    ui.add(LivePill::new(LiveState::Offline, "Offline"));
                });
                ui.add_space(4.0);
                ui.add(LiveBeam::new(self.on_air));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(SpectrumButton::new("Go live").icon(Icon::Broadcast))
                        .clicked()
                    {
                        self.on_air = true;
                    }
                    if ui
                        .add(GlassButton::secondary("End stream").enabled(self.on_air))
                        .clicked()
                    {
                        self.on_air = false;
                    }
                });
            },
        );
    }

    fn audio(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "GlassMeter & GlassFader",
            "dBFS scale with peak hold. Double-click a fader to reset it.",
            |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    ui.add(
                        GlassFader::new(&mut self.gain, -60.0..=6.0)
                            .label("Gain")
                            .suffix(" dB")
                            .height(150.0),
                    );
                    for (name, levels) in [
                        ("Mic", [-6.0, -8.0]),
                        ("Guest", [-18.0, -21.0]),
                        ("Clipping", [-0.5, -2.0]),
                    ] {
                        ui.add(
                            GlassMeter::channels(&levels)
                                .label(name)
                                .id_salt(name)
                                .vertical(150.0),
                        );
                    }
                });
                ui.add(GlassMeter::new(-12.0).label("Program"));
            },
        );
    }

    fn inputs(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "GlassTextField",
            "Placeholder, leading icon, focus / error / disabled, password, multiline.",
            |ui| {
                ui.add(
                    GlassTextField::new(&mut self.query)
                        .placeholder("Search sources")
                        .icon(Icon::Search),
                );
                ui.add(
                    GlassTextField::new(&mut self.name)
                        .label("Source name")
                        .icon(Icon::Camera)
                        .help("Shown in the scene list."),
                );
                let invalid = self.stream_key.len() < 8;
                ui.add(
                    GlassTextField::new(&mut self.stream_key)
                        .label("Stream key")
                        .icon(Icon::Key)
                        .password(true)
                        .error(invalid.then_some("At least 8 characters")),
                );
                ui.add(
                    GlassTextField::new(&mut self.server)
                        .label("Server (managed)")
                        .icon(Icon::Globe)
                        .enabled(false),
                );
                ui.add(
                    GlassTextField::multiline(&mut self.notes)
                        .label("Notes")
                        .placeholder("Anything the crew should know…")
                        .rows(3),
                );
            },
        );
    }

    fn overlays(&mut self, ui: &mut Ui, theme: &PrismTheme, toasts: &mut GlassToasts) {
        card(
            ui,
            theme,
            "Menus, popovers, modal & toasts",
            "Floating glass layers on egui::Popup / egui::Modal. Right-click the row below.",
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    let file = ui.add(GlassButton::secondary("File").icon(Icon::Folder));
                    let _ = GlassMenu::new(&file).show(|ui| {
                        if ui
                            .add(
                                MenuItem::new("New scene")
                                    .icon(Icon::Plus)
                                    .shortcut("Ctrl+N"),
                            )
                            .clicked()
                        {
                            "New scene".clone_into(&mut self.last_action);
                        }
                        if ui
                            .add(
                                MenuItem::new("Duplicate")
                                    .icon(Icon::Copy)
                                    .shortcut("Ctrl+D"),
                            )
                            .clicked()
                        {
                            "Duplicate".clone_into(&mut self.last_action);
                        }
                        if ui
                            .add(MenuItem::new("Snap to grid").checked(self.snap))
                            .clicked()
                        {
                            self.snap = !self.snap;
                        }
                        GlassMenu::submenu(
                            ui,
                            MenuItem::new("Export").icon(Icon::Download),
                            |ui| {
                                for format in ["PNG", "MP4", "ProRes"] {
                                    if ui.add(MenuItem::new(format)).clicked() {
                                        self.last_action = format!("Export {format}");
                                    }
                                }
                            },
                        );
                        GlassMenu::separator(ui);
                        ui.add(MenuItem::new("Locked").icon(Icon::Lock).enabled(false));
                        if ui
                            .add(MenuItem::new("Delete").icon(Icon::Trash).danger(true))
                            .clicked()
                        {
                            self.modal_open = true;
                        }
                    });

                    let display = ui.add(GlassButton::secondary("Display").icon(Icon::Sliders));
                    let _ = GlassPopover::new(&display).width(240.0).show(|ui| {
                        ui.spacing_mut().item_spacing.y = 10.0;
                        ui.add(SectionHeader::new("Output"));
                        ui.add(GlassToggle::new(&mut self.hdr).label("HDR"));
                        ui.add(
                            GlassSlider::new(&mut self.bitrate, 1000.0..=20000.0)
                                .label("Bitrate (kbps)")
                                .decimals(0),
                        );
                    });

                    if ui
                        .add(GlassButton::danger("Delete scene").icon(Icon::Trash))
                        .clicked()
                    {
                        self.modal_open = true;
                    }
                });
                let row = GlassListRow::new()
                    .icon(Icon::Image)
                    .title("Lower third.png")
                    .subtitle("Right-click for a context menu")
                    .trailing("1.2 MB");
                let response = ui.add(row);
                let _ = GlassMenu::context(&response).show(|ui| {
                    ui.add(MenuItem::new("Rename").icon(Icon::Edit).shortcut("F2"));
                    ui.add(MenuItem::new("Reveal in folder").icon(Icon::Folder));
                    GlassMenu::separator(ui);
                    ui.add(MenuItem::new("Remove").icon(Icon::Trash).danger(true));
                });
                ui.label(caption(
                    ui,
                    &format!("Last menu action: {}", self.last_action),
                    theme,
                ));

                ui.add_space(4.0);
                ui.add(SectionHeader::new("Toasts"));
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(GlassButton::secondary("Success").icon(Icon::CheckCircle))
                        .clicked()
                    {
                        toasts.add(Toast::success("Scene saved").body("Intro · 4 sources"));
                    }
                    if ui
                        .add(GlassButton::secondary("Info").icon(Icon::Info))
                        .clicked()
                    {
                        toasts.add(Toast::info("Update available").body("PrismCast 3.3 is ready."));
                    }
                    if ui
                        .add(GlassButton::secondary("Warning").icon(Icon::Warning))
                        .clicked()
                    {
                        toasts.add(
                            Toast::warning("Dropped frames").body("2.4 % in the last minute."),
                        );
                    }
                    if ui
                        .add(GlassButton::secondary("Danger").icon(Icon::AlertCircle))
                        .clicked()
                    {
                        toasts.add(
                            Toast::danger("Stream disconnected")
                                .body("Reconnecting in 5 s…")
                                .sticky(),
                        );
                    }
                });
                let before = self.anchor;
                ui.add(
                    GlassSegmented::new(&mut self.anchor, &["Bottom right", "Top right", "Bottom"])
                        .fill_width(true),
                );
                if before != self.anchor {
                    *toasts = std::mem::take(toasts).anchor(ANCHORS[self.anchor]);
                }
            },
        );
    }

    fn modal(&mut self, ui: &mut Ui, theme: &PrismTheme, toasts: &mut GlassToasts) {
        let mut deleted = false;
        let resp = GlassModal::new("components-delete")
            .title("Delete scene?")
            .description("“Intro” and its 4 sources will be removed. This can't be undone.")
            .icon_colored(Icon::Trash, theme.palette.danger)
            .show(ui.ctx(), &mut self.modal_open, |ui| {
                ui.add(
                    GlassTextField::new(&mut self.modal_confirm)
                        .placeholder("Type scene name to confirm (Tab stays inside)")
                        .icon(Icon::Lock),
                );
                GlassModal::footer(ui, |ui| {
                    if ui.add(GlassButton::danger("Delete")).clicked() {
                        deleted = true;
                        ui.close();
                    }
                    if ui.add(GlassButton::secondary("Cancel")).clicked() {
                        ui.close();
                    }
                });
            });
        if resp.is_some_and(|r| r.closed) {
            self.modal_confirm.clear();
        }
        if deleted {
            toasts.add(Toast::success("Scene deleted").duration(3.0));
        }
    }

    fn kit(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "Kit components",
            "List rows, chips, key caps, section headers and an empty state.",
            |ui| {
                SectionHeader::new("Scenes").count(3).show(ui, |ui| {
                    ui.add(GlassButton::icon_only(Icon::Plus))
                        .on_hover_text("Add scene");
                });
                for (i, (icon, name, meta)) in [
                    (Icon::Camera, "Main camera", "1080p"),
                    (Icon::Monitor, "Display 2", "1440p"),
                    (Icon::Image, "Overlay", "PNG"),
                ]
                .into_iter()
                .enumerate()
                {
                    let row = GlassListRow::new()
                        .icon(icon)
                        .title(name)
                        .trailing(meta)
                        .selected(self.selected_row == i);
                    if ui.add(row).clicked() {
                        self.selected_row = i;
                    }
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add(GlassChip::new("rtmp"));
                    ui.add(GlassChip::new("Live").color(theme.palette.danger));
                    ui.add(GlassChip::new("4K · 60").color(theme.palette.success));
                    for (i, label) in ["Video", "Audio", "Images"].into_iter().enumerate() {
                        if ui
                            .add(
                                GlassChip::new(label)
                                    .uppercase(false)
                                    .selected(self.filters[i]),
                            )
                            .clicked()
                        {
                            self.filters[i] = !self.filters[i];
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(caption(ui, "Command palette", theme));
                    ui.add(GlassKbd::combo(["Ctrl", "K"]));
                    ui.label(caption(ui, "Close", theme));
                    ui.add(GlassKbd::new("Esc"));
                });
                GlassEmptyState::new(Icon::Layers, "No sources yet")
                    .description("Add a camera, a window or an image.")
                    .show(ui, |ui| {
                        ui.add(GlassButton::primary("Add source").icon(Icon::Plus));
                    });
            },
        );
    }

    fn buttons(ui: &mut Ui, theme: &PrismTheme, toasts: &mut GlassToasts) {
        card(
            ui,
            theme,
            "Buttons",
            "One primary action per view; everything else is secondary or ghost.",
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(GlassButton::primary("Go live").icon(Icon::Broadcast))
                        .clicked()
                    {
                        toasts
                            .add(Toast::info("You are live").body("Streaming to 2 destinations."));
                    }
                    ui.add(GlassButton::secondary("Record").icon(Icon::Record));
                    ui.add(GlassButton::danger("Delete").icon(Icon::Trash));
                    ui.add(GlassButton::ghost("Settings").icon(Icon::Settings));
                    ui.add(GlassButton::secondary("Glyph").icon("★"));
                });
                ui.horizontal(|ui| {
                    for (icon, tip) in [
                        (Icon::Undo, "Undo"),
                        (Icon::Refresh, "Refresh"),
                        (Icon::Eye, "Show"),
                        (Icon::Lock, "Lock"),
                        (Icon::More, "More"),
                    ] {
                        ui.add(GlassButton::icon_only(icon)).on_hover_text(tip);
                    }
                });
            },
        );
    }

    fn icons(&mut self, ui: &mut Ui, theme: &PrismTheme) {
        card(
            ui,
            theme,
            "Icon set",
            &format!(
                "{} vector icons painted on a 16 pt grid with a 1.5 pt stroke. Hover for names.",
                Icon::ALL.len()
            ),
            |ui| {
                ui.add(
                    GlassTextField::new(&mut self.icon_filter)
                        .placeholder("Filter icons")
                        .icon(Icon::Search)
                        .width(240.0),
                );
                let filter = self.icon_filter.to_lowercase();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    for icon in Icon::ALL.iter().filter(|i| i.name().contains(&filter)) {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(36.0, 36.0), egui::Sense::hover());
                        if response.hovered() {
                            ui.painter().rect_filled(rect, 8.0, theme.neutrals.hover);
                        }
                        icon.paint(
                            ui.painter(),
                            Rect::from_center_size(rect.center(), vec2(18.0, 18.0)),
                            theme.palette.text_secondary,
                        );
                        response.on_hover_text(icon.name());
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(
                        GlassIcon::new(Icon::Prism)
                            .size(20.0)
                            .color(theme.palette.accent),
                    );
                    ui.label(caption(ui, "GlassIcon::new(Icon::Prism).size(20.0)", theme));
                });
            },
        );
    }
}
