# egui-prismglass

<div align="center">

**A design system and component kit for [`egui`](https://github.com/emilk/egui): tokens, themes, typography, motion and 30+ components that belong together.**

Three materials share one API: calm **Layered** surfaces, real GPU **frosted glass**, and **Spectrum**, a monochrome language where color is only ever a signal. A pure-`egui` fallback works on **every** backend, and there is no `unsafe`.

[![CI](https://github.com/kayoinreality/egui-prismglass/actions/workflows/ci.yml/badge.svg)](https://github.com/kayoinreality/egui-prismglass/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/egui-prismglass.svg)](https://crates.io/crates/egui-prismglass)
[![Docs.rs](https://docs.rs/egui-prismglass/badge.svg)](https://docs.rs/egui-prismglass)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![egui 0.37](https://img.shields.io/badge/egui-0.37.0-9CA7DE.svg)](https://crates.io/crates/egui/0.37.0)
[![Live demo](https://img.shields.io/badge/demo-live%20in%20your%20browser-6E56CF.svg)](https://kayoinreality.github.io/egui-prismglass/)

![Spectrum Dark — the live console in the Prism Studio demo](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/spectrum-dark.png)

[Try it in your browser](https://kayoinreality.github.io/egui-prismglass/) · [Quick start](#quick-start) · [Components](#components) · [Design guide](docs/DESIGN.md) · [API docs](https://docs.rs/egui-prismglass)

</div>

---

## Three materials, one design system

Six presets: each material in dark and light. Every component works in all of them, and switching is one line at run time.

| **Layered**: solid content, glass only on what floats | **Spectrum**: black, white, and color as a signal |
| :---: | :---: |
| ![Prism Dark](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/prism-dark.png) | ![Spectrum Dark](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/spectrum-queue-dark.png) |
| ![Prism Light](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/prism-light.png) | ![Spectrum Light](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/spectrum-light.png) |
| **All glass**, dark | **All glass**, light |
| ![Prism Glass Dark](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/prism-glass-dark.png) | ![Prism Glass Light](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/prism-glass-light.png) |

- **Layered** (`SurfaceStyle::Layered`): content is solid and flat; frosted glass is reserved for layers that float: sidebars, popovers, menus and floating toolbars. Glass stays special, and content stays easy to read.
- **All glass** (`SurfaceStyle::Frosted`): the same language with every container (panels, cards, sidebars) made of frosted glass over the backdrop. It is a more expressive option for kits, launchers and media apps.
- **Spectrum** (`SurfaceStyle::Spectrum`): the language designed for the PrismCast streaming studio. Pure black or white, the text color as the accent, Geist and Geist Mono (feature `geist`), and six signal colors with one meaning each. The full spectrum appears only while something is on air.

Layered and All glass use the **Aurora** backdrop and the bundled **Inter** typeface. Every `AccentPalette` works in every material, calibrated so that labels on accent buttons keep at least 4.5:1 contrast. The [design guide](docs/DESIGN.md) explains how to choose, and the rules behind each one.

```rust
use egui_prismglass::{AccentPalette, Density, PrismTheme, SurfaceStyle};

let theme = PrismTheme::prism_dark();                     // Layered, dark
let theme = PrismTheme::prism_glass_light();              // All glass, light
let theme = PrismTheme::spectrum_dark();                  // Spectrum, dark
let theme = PrismTheme::prism_dark()
    .with_material(SurfaceStyle::Frosted)                 // switch material, keep the rest
    .with_accent_palette(AccentPalette::Emerald)
    .with_density(Density::Compact)                       // 28 pt controls
    .with_reduced_motion(true);                           // no animation at all
```

Without a GPU blur provider, glass falls back to a denser frosted film, so it stays legible on every backend:

![All glass, CPU fallback](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/prism-glass-dark-fallback.png)

---

## Try the demo

**In your browser:** [kayoinreality.github.io/egui-prismglass](https://kayoinreality.github.io/egui-prismglass/) (WebAssembly, pure-`egui` glass fallback, any WebGL 2 browser).

```bash
# Prism Studio: real WGSL Dual-Kawase blur on eframe + wgpu
cargo run -p demo

# OpenGL live-framebuffer grab-pass blur on eframe + glow
cargo run -p demo --example glow_blur --no-default-features --features blur-glow
```

**Prism Studio** has three pages: a **render queue** (filters, a stats strip, a job table, an inspector, menus, a modal and toasts), a **live console** (meters, faders, a stage and the on-air spectrum) and **Components**, a gallery of every widget. The sidebar switches mode, material, accent, density and motion, and `Ctrl+K` opens the command palette. **Classic showcase** opens the original v0.2 demo.

| Controls | Data |
| :---: | :---: |
| ![Controls](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/components-controls.png) | ![Data](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/components-data.png) |
| **Overlays** | **Command palette** |
| ![Overlays](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/components-overlays.png) | ![Command palette](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/prism-command-palette.png) |

To build the web demo yourself:

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
cd crates/demo && trunk serve   # or: trunk build --release
```

---

## Quick Start

### 1. Add `egui-prismglass` to `Cargo.toml`

```toml
[dependencies]
egui = "0.37.0"
# `blur-wgpu` enables real GPU frosted glass on eframe's default wgpu backend:
egui-prismglass = { version = "0.5", features = ["blur-wgpu"] }
# Or `features = ["blur-glow"]` for eframe+glow, or no features for the pure-egui fallback.
# Add "geist" to bundle the typeface of the Spectrum presets.
```

### 2. Install fonts and the blur provider once during setup (`eframe`)

```rust
// Inside eframe::run_native(..., Box::new(|cc| { ... })):
egui_prismglass::install_fonts(&cc.egui_ctx); // Inter (default), and Geist with `geist`

#[cfg(feature = "blur-wgpu")]
if let Some(render_state) = cc.wgpu_render_state.as_ref() {
    egui_prismglass::blur_wgpu::install(&cc.egui_ctx, render_state);
}
```

*(For `eframe` + `glow`, call `egui_prismglass::blur_glow::install(&cc.egui_ctx, gl)` and call `provider.destroy(gl)` inside `eframe::App::on_exit`.)*

### 3. Build the UI

```rust
use egui_prismglass::{
    BadgeVariant, GlassBadge, GlassButton, GlassCard, GlassCheckbox, GlassElevation,
    GlassProgress, GlassSegmented, GlassSlider, GlassToggle, PrismContextExt, PrismTheme,
    paint_prism_backdrop_ui,
};

struct State { filter: usize, samples: f32, denoise: bool, motion_blur: bool }

fn render_ui(ui: &mut egui::Ui, state: &mut State) {
    let theme = PrismTheme::prism_dark();
    ui.ctx().set_prism_theme(theme.clone());

    // The Aurora backdrop: what glass surfaces frost (GPU-accelerated with `blur-wgpu`).
    paint_prism_backdrop_ui(ui, ui.max_rect(), &theme, 0.0, 1.0);

    GlassCard::new().elevation(GlassElevation::Elevated).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.heading("Render queue");
            ui.add(GlassBadge::new("Rendering").variant(BadgeVariant::Accent));
        });
        ui.add(GlassSegmented::new(&mut state.filter, &["All", "Active", "Done"]).counts(&[10, 4, 5]));
        ui.add(GlassProgress::new(0.31));
        ui.add(GlassSlider::new(&mut state.samples, 0.0..=1024.0).label("Samples").decimals(0));
        ui.add(GlassToggle::new(&mut state.denoise).label("Denoise"));
        ui.add(GlassCheckbox::new(&mut state.motion_blur).label("Motion blur"));
        ui.horizontal(|ui| {
            ui.add(GlassButton::secondary("Cancel"));
            ui.add(GlassButton::primary("Start render"));
        });
    });
}
```

## Components

| | Components |
| :--- | :--- |
| **Containers** | `GlassCard`, `GlassPanel`, `GlassSidebar` with `SidebarItem`, `GlassGroup` (settings rows with dividers, hints and disclosure) |
| **Actions** | `GlassButton` (`primary`, `secondary`, `ghost`, `danger`, `icon_only`), `GlassMenu` with `MenuItem` (dropdown, context, submenus), `CommandPalette` (fuzzy search, groups, shortcuts) |
| **Choice** | `GlassTabs`, `GlassSegmented`, `GlassSelect`, `GlassChoiceCard`, `GlassToggle`, `GlassCheckbox` |
| **Input** | `GlassTextField` (single and multiline, error, password), `GlassNumberField` (scrub, type, step), `GlassSlider` |
| **Data** | `GlassTable` (sorting, selection, arrow keys, only visible rows laid out), `GlassListRow`, `GlassBadge`, `GlassChip`, `GlassProgress`, `GlassEmptyState`, `SectionHeader` |
| **Feedback** | `GlassBanner`, `GlassToasts`, `GlassModal`, `GlassPopover`, `GlassTooltip` |
| **Live & audio** | `LivePill`, `LiveBeam`, `SpectrumButton`, `GlassMeter` (dBFS, peak hold), `GlassFader` |
| **Foundations** | `Icon` (65 vector icons), `GlassKbd`, `prism_font`, `paint_glass_surface_ui`, `paint_focus_ring`, `anim` (springs, tweens, reduced motion) |

Not sure which one to use? See [Choosing a component](docs/DESIGN.md#choosing-a-component).

### Settings, data and commands

```rust
use egui_prismglass::{
    CommandPalette, GlassGroup, GlassSelect, GlassTable, GlassTabs, GlassToggle, Icon,
    PaletteCommand, TableColumn,
};

struct App { tab: usize, encoder: usize, replay: bool, row: Option<usize>, palette: CommandPalette }

fn ui(app: &mut App, ui: &mut egui::Ui, files: &[(String, u64)]) {
    ui.add(GlassTabs::new(&mut app.tab, &["Output", "Files"]));

    GlassGroup::new().title("Video").show(ui, |rows| {
        rows.row("Encoder", |ui| {
            ui.add(GlassSelect::new("encoder", &mut app.encoder, &["NVENC", "x264"]).width(140.0))
        });
        rows.row_with("Replay buffer", "Keeps the last 30 s.", |ui| {
            ui.add(GlassToggle::new(&mut app.replay))
        });
    });

    let table = GlassTable::new("files")
        .column(TableColumn::new("Name").flex(2.0))
        .column(TableColumn::new("MB").width(80.0).right())
        .selected(app.row)
        .show(ui, files.len(), |row| {
            let (name, bytes) = &files[row.index()];
            row.text(name);
            row.number((bytes / 1_000_000).to_string());
        });
    app.row = table.clicked.or(app.row);

    if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
        app.palette.toggle();
    }
    let commands = [
        PaletteCommand::new("Toggle replay buffer").group("Video").icon(Icon::Clock),
        PaletteCommand::new("Show files").group("Navigate").shortcut(["Ctrl", "2"]),
    ];
    match app.palette.show(ui.ctx(), &commands) {
        Some(0) => app.replay = !app.replay,
        Some(1) => app.tab = 1,
        _ => {}
    }
}
```

### Inputs, overlays and icons

```rust
use egui_prismglass::{
    GlassButton, GlassMenu, GlassModal, GlassTextField, GlassToasts, Icon, MenuItem, Toast,
};

struct App { query: String, confirm: bool, toasts: GlassToasts }

fn ui(app: &mut App, ui: &mut egui::Ui) {
    ui.add(GlassTextField::new(&mut app.query).placeholder("Search").icon(Icon::Search));

    let more = ui.add(GlassButton::icon_only(Icon::More));
    let _ = GlassMenu::new(&more).show(|ui| {
        ui.add(MenuItem::new("Duplicate").icon(Icon::Copy).shortcut("Ctrl+D"));
        GlassMenu::separator(ui);
        if ui.add(MenuItem::new("Delete").icon(Icon::Trash).danger(true)).clicked() {
            app.confirm = true;
        }
    });

    let mut deleted = false;
    let _ = GlassModal::new("delete")
        .title("Delete scene?")
        .icon(Icon::Trash)
        .show(ui.ctx(), &mut app.confirm, |ui| {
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
    if deleted {
        app.toasts.add(Toast::success("Scene deleted"));
    }
    app.toasts.show(ui.ctx()); // once per frame, after the rest of the UI
}
```

![v0.4 overlays: menu, modal and toasts](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/crates/egui-prismglass/tests/snapshots/v04_overlays_prism_glass_dark.png)

---

## Classic presets (v0.2)

The original 3D Liquid Glass and Neumorphic presets ship unchanged (`Frost`, `Onyx`, `Glacial`, `MinimalLight`, `MinimalDark`, see `PrismPreset::CLASSIC`). Their golden snapshots are byte-for-byte enforced in CI.

| **Apple Liquid Glass Optics (Snell Refraction & Tinted Pills)** | **Glacial Glass — Liquid Prism (Real GPU)** |
| :---: | :---: |
| ![Apple Liquid Glass Studio](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/showcase-liquid-studio.png) | ![Glacial Liquid Prism](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/showcase-liquid-prism.png) |

| **Frost Light (Real GPU Dual-Kawase)** | **Onyx Dark (Real GPU Dual-Kawase)** |
| :---: | :---: |
| ![Frost Light Theme](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/showcase-frost.png) | ![Onyx Dark Theme](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/showcase-onyx.png) |

| **Minimal Light (Neumorphic Flat)** | **Minimal Dark (Neumorphic Flat + Violet)** |
| :---: | :---: |
| ![Minimal Light Neumorphic](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/showcase-minimal-light.png) | ![Minimal Dark Neumorphic](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/showcase-minimal-dark.png) |

<div align="center">

**Tactile Neumorphism (Light & Dark) + 8 Curated Vibrant Color Palettes Across Every Theme**

![Neumorphic Light & Dark Vibrant Palettes](https://raw.githubusercontent.com/kayoinreality/egui-prismglass/main/assets/showcase-neumorphic-palettes.png)

</div>

---

## Feature Flags

| Feature | Default | Description |
| :--- | :---: | :--- |
| `inter` | Yes | Bundles the Inter typeface (SIL OFL 1.1, ~0.9 MB) used by the Prism presets; install with `install_fonts(ctx)` |
| `geist` | No | Bundles Geist and Geist Mono (SIL OFL 1.1, ~0.4 MB) used by the Spectrum presets; without it they are set in Inter |
| *(no blur feature)* | — | Zero-dependency fallback renderer with frosted film, micro-grain, shadows and hairlines |
| `blur-wgpu` | No | Pure-WGSL 4-level linear Dual-Kawase blur + Apple Liquid Glass optics on `wgpu 30` / `egui-wgpu 0.37.0` |
| `blur-glow` | No | Live-framebuffer OpenGL 3.3 / GLES 3.0 / WebGL 2.0 grab-pass blur on `glow 0.17` / `egui_glow 0.37.0` |
| `serde` | No | `Serialize` / `Deserialize` support for all tokens, scenes, and themes |

---

## `egui` Compatibility Table

`egui-prismglass` pins its `egui` version explicitly and documents every supported pairing below:

**Upgrading from 0.4 to 0.5**: calls to widgets and presets compile as before. You only need changes if you

- build `PrismTheme` or `GlassSurfaceTokens` field by field (new fields: `typeface`, `density`, `motion`, `spectrum`; `edge`). Start from a preset and use `..` instead;
- `match` on `SurfaceStyle` or `PrismPreset` without a wildcard (new variants: `Spectrum`; `SpectrumDark`, `SpectrumLight`).

The Prism presets look different (see the [changelog](CHANGELOG.md)). The classic presets are unchanged. Themes saved with `serde` by 0.4 still load. The library also builds for `wasm32-unknown-unknown` (checked in CI).

| `egui-prismglass` | `egui` / `eframe` | `wgpu` / `glow` | MSRV | Status |
| :---: | :---: | :---: | :---: | :---: |
| `0.5.x` | `0.37.0` | `wgpu 30.0` / `glow 0.17` | `1.95` | Supported (current) |
| `0.4.x` | `0.37.0` | `wgpu 30.0` / `glow 0.17` | `1.95` | Maintenance |
| `0.3.x` | `0.37.0` | `wgpu 30.0` / `glow 0.17` | `1.95` | Maintenance |
| `0.2.x` | `0.37.0` | `wgpu 30.0` / `glow 0.17` | `1.95` | Maintenance |
| `0.1.x` | `0.37.0` | — (fallback only) | `1.95` | Maintenance |

---

## Visual Regression Matrix & Reproducible Benchmarks

`egui-prismglass` ships with an **18-test automated GPU visual regression matrix** (executed in CI on every push) and **reproducible CPU + GPU benchmarks**. See [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) for the complete methodology, JSON export, and integrated GPU (Intel Iris Xe / AMD Radeon 780M / Apple Silicon UMA) bandwidth analysis.

### Automated Visual & Shader Test Matrix

| Domain | Verified Invariants (`visual_regression.rs`) |
| :--- | :--- |
| **Golden Snapshots & Determinism** | Bit-exact frame determinism + 11 golden PNG baselines (`Glacial`, `Onyx`, `Frost`, `Tinted Pills`, `Minimal Light`, `Minimal Dark`, `Prism Dark (Layered)`, `Prism Glass Light (All glass)`, and the v0.4 widgets: controls in Prism Dark / Light, overlays in Prism Glass Dark) with `PRISMGLASS_UPDATE_SNAPSHOTS=1` refresh workflow |
| **Components & Behavior** (`components.rs`, `behavior.rs`) | 8 golden boards at 2x (controls, live console, palette) across Prism and Spectrum; keyboard and pointer behavior through AccessKit; every preset at every density; WCAG AA text contrast in every Prism and Spectrum preset |
| **v0.4 Widgets** | Text fields in every state, kit components and icons, an open menu with a submenu row, a modal over its scrim (scrim dims the screen) and a stack of toasts with progress bars |
| **Prism Materials** | Layered content cards stay opaque and identical over any backdrop; All-glass cards pick up the backdrop beneath them |
| **Clipping & Rounding** | Zero pixel bleed outside `ui.set_clip_rect(...)` / `ScrollArea`; analytic SDF corner masking at `0 pt`, `24 pt`, and `999 pt` clamped pill |
| **DPI & Resolution Matrix** | `1.0x`, `1.5x`, `2.0x`, `2.5x` DPI scaling + dynamic runtime resize (`320×240 → 640×360 → 800×600 → 1280×720`) with exact 6-texture VRAM accounting |
| **Edge Artifacts** | 4 viewport-overhanging cards at max refraction & dispersion — zero UV wrap-around, zero NaNs, opaque alpha `255` everywhere |
| **Shader Optics & Cache Reuse** | Blur monotonicity (`0.5 → 10 → 32 pt`), convex-bezel Snell refraction, RGB chromatic dispersion `\|R − B\|`, Beer-Lambert tint transmission, GPU↔Fallback parity, and zero-reallocation pyramid + static backdrop cache hits |

### Performance & Memory Highlights

- **6-texture in-place `Rgba16Float` Dual-Kawase pyramid**: reuses `down3`, `down2`, and `down1_or_deep` during upsampling (**~17% less VRAM** than 9 separate targets) and runs **once per frame (`O(1)` in widget count)**.
- **Static Backdrop Cache (`BackdropCacheKey`)**: skips all 9 GPU blur passes (`0.00 ms` blur cost, `0.00 GB/s` blur bandwidth) whenever the backdrop is unchanged between frames.
- **CPU Surface Preparation (`cargo bench -p egui-prismglass --bench surface_bench`)**: `PrismTheme::surface` **124 ns** · `BackdropRequest` **62.6 ns** · `glass_surface_shapes` **12.4–13.3 µs** · 1,000 springs/frame **9.44 µs**.

| Resolution | Pyramid VRAM (6 × `Rgba16Float`) | Animated Blur Delta (`llvmpipe` CI baseline) | Static Cached Frame Reduction | Allocations |
| :--- | ---: | ---: | ---: | ---: |
| `1280×720` (720p) | **11.12 MiB** | 47.74 ms | **−52%** (`0` blur passes) | `1` |
| `1440×900` (900p) | **15.64 MiB** | 67.27 ms | **−56%** (`0` blur passes) | `1` |
| `1920×1080` (1080p) | **25.03 MiB** | 102.06 ms | **−56%** (`0` blur passes) | `1` |
| `2560×1440` (1440p) | **44.49 MiB** | 191.73 ms | **−59%** (`0` blur passes) | `1` |

*(Baseline measured in headless software Vulkan `llvmpipe` — 50×–200× slower than hardware GPUs, while preserving exact `O(W·H)` scaling and VRAM/cache counts. At `16–64` simultaneous cards, cached GPU Liquid Glass (`1.706 ms/surf`) also outperforms pure-`egui` fallback (`2.548 ms/surf`).)*

```bash
# Run the 18-test GPU visual regression & shader invariant matrix:
cargo test -p egui-prismglass --features blur-wgpu --test visual_regression

# Run reproducible CPU micro-benchmarks:
cargo bench -p egui-prismglass --bench surface_bench

# Run reproducible GPU resolution scaling (720p..1440p), 1..64 surface scaling & VRAM/cache audit on your GPU:
cargo run --release -p egui-prismglass --features blur-wgpu --example gpu_benchmark
```

---

## Roadmap

- [x] **v0.1.0**: Design tokens, 5 built-in presets across 3D Apple Glass & Minimal Solid, directional 3D bevel glass painter, spring & easing animation kit (`anim`), 7 core widgets, interactive `demo`, CI across Linux/Windows/macOS.
- [x] **v0.2.0**: Real GPU backdrop blur & Apple Liquid Glass rendering (`blur-wgpu` WGSL Dual-Kawase + SDF bevel refraction/dispersion/vibrancy, `blur-glow` live OpenGL grab-pass, optical material tokens, 3 procedural studio scenes, upgraded fallback micro-grain & dual shadows).
- [x] **v0.3.0**: Prism design language: four Prism presets (Layered & All glass, dark & light), bundled Inter typography, Aurora backdrop, `GlassSegmented`, `GlassProgress`, `GlassCheckbox`, a `danger` button and the Prism Studio demo.
- [x] **v0.4.0**: `GlassTextField`, `GlassModal`, `GlassToasts`, `GlassMenu` / `GlassPopover` on `egui::Popup`, the shared `Icon` set (ported from PrismCast Studio), kit components (`GlassListRow`, `GlassChip`, `GlassKbd`, `GlassEmptyState`, `SectionHeader`), `GlassSegmented::optional_counts`, and the live WebAssembly demo on GitHub Pages.
- [x] **v0.5.0**: the Spectrum design language, density / motion / signal-color tokens, visible keyboard focus, reduced motion, 14 new components (tabs, select, number field, choice card, table, group, command palette, banner, tooltip, meter, fader, live pill, live beam and spectrum button), the live console demo and a [design guide](docs/DESIGN.md).
- [ ] **Next**: date and color pickers, a tree view, resizable split panes, and GPU backdrop blur on the web (WebGPU).

---

## Contributing

Contributions are warmly welcomed! See [CONTRIBUTING.md](CONTRIBUTING.md) for local setup, design guidelines, and issues tagged [`good first issue`](https://github.com/kayoinreality/egui-prismglass/labels/good%20first%20issue).

## License

Licensed under the [MIT License](LICENSE).

The bundled [Inter](https://rsms.me/inter/) typeface (`crates/egui-prismglass/fonts/`, feature `inter`) is © The Inter Project Authors and licensed under the [SIL Open Font License 1.1](crates/egui-prismglass/fonts/OFL.txt). `InterTabularDigits.ttf` is a subset of Inter with its tabular figures (`tnum`) mapped as the default digits.

The bundled [Geist](https://vercel.com/font) and Geist Mono typefaces (feature `geist`) are © The Geist Project Authors and licensed under the [SIL Open Font License 1.1](crates/egui-prismglass/fonts/OFL-Geist.txt).
