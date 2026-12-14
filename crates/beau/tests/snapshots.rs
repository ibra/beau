//! Visual snapshot tests: every component, in light and dark mode.
//!
//! Each test renders a small scene headlessly with `egui_kittest` (wgpu),
//! lets motion settle, and compares the result with the PNG committed in
//! `tests/snapshots/`. On a mismatch the test fails and writes
//! `<name>.new.png` and `<name>.diff.png` next to it.
//!
//! Update the committed images after an intended visual change with
//! `UPDATE_SNAPSHOTS=1 cargo test -p beau --test snapshots`, then review the
//! diff in git. See CONTRIBUTING.md › Snapshot tests.

use beau::{
    Button, Card, Dialog, Menu, MenuItem, Popover, Select, Size, Tabs, TextInput, Tooltip,
    components::Kbd, tokens::TextRole,
};
use egui::{Color32, Theme, Ui, Vec2, accesskit::Role, vec2};
use egui_kittest::{Harness, SnapshotOptions, SnapshotResults, kittest::Queryable};

/// beau clamps `dt` to 1/30s, so step at that rate for motion to advance.
const STEP_DT: f32 = 1.0 / 30.0;
/// Enough frames at [`STEP_DT`] for the slowest spring (0.28s) to settle.
const MAX_STEPS: u64 = 120;
/// Render at 2x, so physical-pixel hairlines differ from 1pt strokes.
const PIXELS_PER_POINT: f32 = 2.0;
/// Per-pixel tolerance for scenes with large soft shadows (see [`dialog`]).
const DIALOG_THRESHOLD: f32 = 5.0;

/// Build a harness that draws `scene` on the `surface` colour with `xl`
/// padding. `size: None` fits the viewport to the scene.
fn harness<'a>(
    theme: Theme,
    size: Option<Vec2>,
    mut scene: impl FnMut(&mut Ui) + 'a,
) -> Harness<'a> {
    let mut builder = Harness::builder()
        .with_pixels_per_point(PIXELS_PER_POINT)
        .with_theme(theme)
        .with_step_dt(STEP_DT)
        .with_max_steps(MAX_STEPS)
        .with_context_setup(beau::install)
        .wgpu();
    builder = match size {
        Some(size) => builder.with_size(size),
        None => builder.with_fit_contents(),
    };
    builder.build_ui(move |ui| {
        let t = beau::theme(ui);
        // The harness paints no background of its own.
        ui.painter()
            .rect_filled(ui.ctx().content_rect(), 0.0, t.colors.surface);
        egui::Frame::new()
            .inner_margin(t.space.xl)
            .show(ui, |ui| scene(ui));
    })
}

fn suffix(theme: Theme) -> &'static str {
    match theme {
        Theme::Light => "light",
        Theme::Dark => "dark",
    }
}

/// Render `scene` in light and dark mode and snapshot each as `<name>-<mode>`.
/// `interact` runs after the first frame (e.g. to focus a widget).
fn snapshot_both(
    name: &str,
    size: Option<Vec2>,
    scene: impl FnMut(&mut Ui) + Clone,
    interact: impl Fn(&mut Harness<'_>),
) {
    snapshot_both_with(name, size, &SnapshotOptions::default(), scene, interact);
}

/// [`snapshot_both`] with explicit comparison options.
fn snapshot_both_with(
    name: &str,
    size: Option<Vec2>,
    options: &SnapshotOptions,
    scene: impl FnMut(&mut Ui) + Clone,
    interact: impl Fn(&mut Harness<'_>),
) {
    // One renderer at a time: creating wgpu devices from several test threads
    // at once segfaults Mesa's lavapipe, the software renderer CI uses.
    static RENDERER: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _renderer = RENDERER
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);

    // kittest requires the results of several harnesses in one test to be
    // merged, so a light failure still reports (or updates) dark too.
    let mut results = SnapshotResults::new();
    for theme in [Theme::Light, Theme::Dark] {
        let mut h = harness(theme, size, scene.clone());
        h.step();
        interact(&mut h);
        h.run();
        h.snapshot_options(format!("{name}-{}", suffix(theme)), options);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn button_variants() {
    snapshot_both(
        "button_variants",
        None,
        |ui| {
            for size in [Size::Sm, Size::Md, Size::Lg] {
                ui.horizontal(|ui| {
                    ui.add(Button::new("Primary").primary().size(size));
                    ui.add(Button::new("Secondary").secondary().size(size));
                    ui.add(Button::new("Ghost").ghost().size(size));
                    ui.add(Button::new("Danger").danger().size(size));
                });
            }
        },
        |_| {},
    );
}

#[test]
fn button_states() {
    snapshot_both(
        "button_states",
        None,
        |ui| {
            ui.horizontal(|ui| {
                ui.add(Button::new("Focused").secondary());
                ui.add(Button::new("Selected").ghost().selected(true));
                ui.add_enabled(false, Button::new("Disabled").primary());
                ui.add_enabled(false, Button::new("Disabled").secondary());
            });
            ui.horizontal(|ui| {
                ui.add(Button::new("New task").secondary().trailing("N"));
                ui.add(
                    Button::new("Urgent")
                        .ghost()
                        .dot(Color32::from_rgb(0xE5, 0x48, 0x4D)),
                );
            });
        },
        |h| h.get_by_label("Focused").focus(),
    );
}

#[test]
fn text_input() {
    snapshot_both(
        "text_input",
        None,
        |ui| {
            ui.set_width(280.0);
            let mut empty = String::new();
            let mut filled = String::from("Ship the snapshot tests");
            let mut focused = String::from("Focused");
            ui.add(
                TextInput::new(&mut empty)
                    .label("Empty")
                    .placeholder("Task title")
                    .id_salt("empty"),
            );
            ui.add(
                TextInput::new(&mut filled)
                    .label("Filled")
                    .id_salt("filled"),
            );
            ui.add(
                TextInput::new(&mut focused)
                    .label("Autofocus")
                    .autofocus()
                    .id_salt("focused"),
            );
        },
        |_| {},
    );
}

#[test]
fn card() {
    snapshot_both(
        "card",
        None,
        |ui| {
            Card::new().show(ui, |ui| {
                let t = beau::theme(ui);
                ui.label(t.text("No tasks yet", TextRole::Title));
                ui.label(
                    t.text("Create a task to get started.", TextRole::Body)
                        .color(t.colors.text_muted),
                );
                ui.add_space(t.space.lg);
                ui.add(Button::new("New task").secondary().trailing("N"));
            });
        },
        |_| {},
    );
}

#[test]
fn kbd() {
    snapshot_both(
        "kbd",
        None,
        |ui| {
            ui.horizontal(|ui| {
                ui.add(Kbd::new("esc"));
                ui.add(Kbd::new("N"));
                ui.add(Kbd::new("⌘K"));
            });
        },
        |_| {},
    );
}

#[test]
fn dialog() {
    snapshot_both_with(
        // A fixed viewport: the dialog is an Area centred on the screen,
        // which fitting to contents can't see.
        "dialog",
        Some(vec2(560.0, 340.0)),
        // The layered modal shadow's soft edges rasterize a few levels apart
        // on different GPUs (macOS Metal vs lavapipe in CI: ~1.7k pixels
        // over the default threshold, none over 5). Content changes are far
        // above this.
        &SnapshotOptions::new().threshold(DIALOG_THRESHOLD),
        |ui| {
            ui.label("Content behind the backdrop");
            let mut open = true;
            Dialog::new("snapshot-dialog")
                .title("Delete task?")
                .description("This can't be undone.")
                .open(&mut open)
                .show(ui.ctx(), |ui| {
                    Dialog::footer(ui, |ui| {
                        ui.add(Button::new("Delete").danger());
                        ui.add(Button::new("Cancel").ghost());
                    });
                });
        },
        |_| {},
    );
}

#[test]
fn stock_controls() {
    snapshot_both(
        "stock_controls",
        None,
        |ui| {
            let (mut on, mut off, mut view, mut pts, mut lead) = (true, false, 0, 3, 15.0);
            let mut name = String::from("Weekly planning");
            ui.checkbox(&mut on, "Checked");
            ui.checkbox(&mut off, "Unchecked");
            ui.horizontal(|ui| {
                ui.radio_value(&mut view, 0, "List");
                ui.radio_value(&mut view, 1, "Board");
            });
            ui.add(
                egui::Slider::new(&mut lead, 0.0..=60.0)
                    .fixed_decimals(0)
                    .text("Slider"),
            );
            ui.horizontal(|ui| {
                egui::ComboBox::from_label("Combo")
                    .selected_text("Medium")
                    .icon(beau::paint::select_chevrons)
                    .show_ui(ui, |_| {});
                let label = ui.label("Drag");
                ui.add(egui::DragValue::new(&mut pts).suffix(" pts"))
                    .labelled_by(label.id);
            });
            ui.horizontal(|ui| {
                let label = ui.label("Name");
                ui.text_edit_singleline(&mut name).labelled_by(label.id);
            });
            ui.horizontal(|ui| {
                let _ = ui.button("Button");
                let _ = ui.selectable_label(true, "Selected");
                let _ = ui.selectable_label(false, "Unselected");
                let _ = ui.small_button("Small");
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.add_enabled(false, egui::Checkbox::new(&mut on, "Disabled"));
                ui.add_enabled(false, egui::Button::new("Disabled"));
            });
        },
        |_| {},
    );
}

#[test]
fn stock_states() {
    snapshot_both(
        "stock_states",
        None,
        |ui| {
            let mut a = String::from("Weekly planning");
            let mut b = String::from("Beau Core");
            let mut on = true;
            for (label, text) in [("Focused", &mut a), ("Hovered", &mut b)] {
                ui.horizontal(|ui| {
                    let label = ui.label(label);
                    ui.text_edit_singleline(text).labelled_by(label.id);
                });
            }
            ui.horizontal(|ui| {
                let _ = ui.button("Hovered button");
                ui.checkbox(&mut on, "Checkbox");
            });
        },
        |h| {
            // One focus per scene: the button's is in `stock_button_focus`.
            h.get_by_role_and_label(Role::TextInput, "Focused").focus();
            h.get_by_label("Hovered button").hover();
        },
    );
}

#[test]
fn stock_button_focus() {
    snapshot_both(
        "stock_button_focus",
        None,
        |ui| {
            ui.horizontal(|ui| {
                let _ = ui.button("Focused button");
                let mut on = true;
                ui.checkbox(&mut on, "Checkbox");
            });
        },
        |h| h.get_by_label("Focused button").focus(),
    );
}

#[test]
fn stock_popups() {
    snapshot_both_with(
        // A fixed viewport: popups are Areas, which fitting can't see.
        "stock_popups",
        Some(vec2(360.0, 220.0)),
        // Soft shadows, like the dialog.
        &SnapshotOptions::new().threshold(DIALOG_THRESHOLD),
        |ui| {
            ui.horizontal(|ui| {
                let menu = ui.menu_button("Actions", |ui| {
                    let _ = ui.button("Duplicate");
                    let _ = ui.button("Export…");
                    ui.separator();
                    let _ = ui.button("Archive");
                });
                if ui.ctx().cumulative_pass_nr() == 0 {
                    egui::Popup::open_id(
                        ui.ctx(),
                        egui::Popup::default_response_id(&menu.response),
                    );
                }
                ui.add_space(96.0);
                let reset = ui.button("Reset");
                egui::Tooltip::for_widget(&reset).show(|ui| ui.label("Restore defaults"));
            });
        },
        |h| {
            // The menu opens on the next pass; then hover one of its rows.
            h.step();
            h.get_by_label("Export…").hover();
        },
    );
}

#[test]
fn icons() {
    snapshot_both(
        "icons",
        Some(vec2(420.0, 250.0)),
        |ui| {
            let t = beau::theme(ui);
            // The whole set at the default size, then one icon across sizes.
            ui.spacing_mut().item_spacing = Vec2::splat(t.space.md);
            for row in beau::icons::ALL.chunks(15) {
                ui.horizontal(|ui| {
                    for (_, icon) in row {
                        ui.add(*icon);
                    }
                });
            }
            ui.add_space(t.space.md);
            ui.horizontal(|ui| {
                for size in [12.0, 14.0, 16.0, 20.0, 24.0, 32.0] {
                    ui.add(beau::icons::SETTINGS.size(size));
                    ui.add(beau::icons::CIRCLE_ALERT.size(size).color(t.colors.danger));
                }
            });
        },
        |_| {},
    );
}

#[test]
fn button_icons() {
    snapshot_both(
        "button_icons",
        None,
        |ui| {
            use beau::icons;
            for size in [Size::Sm, Size::Md, Size::Lg] {
                ui.horizontal(|ui| {
                    ui.add(
                        Button::new("New task")
                            .primary()
                            .icon(icons::PLUS)
                            .size(size),
                    );
                    ui.add(
                        Button::new("Filter")
                            .secondary()
                            .icon(icons::FUNNEL)
                            .size(size),
                    );
                    ui.add(Button::new("Inbox").ghost().icon(icons::INBOX).size(size));
                    ui.add(
                        Button::new("Delete")
                            .danger()
                            .icon(icons::TRASH_2)
                            .size(size),
                    );
                    ui.add(Button::icon_only(icons::SEARCH, "Search").size(size));
                    ui.add(
                        Button::icon_only(icons::ELLIPSIS, "More")
                            .ghost()
                            .size(size),
                    );
                    ui.add_enabled(
                        false,
                        Button::new("Export").icon(icons::DOWNLOAD).size(size),
                    );
                });
            }
        },
        |_| {},
    );
}

#[test]
fn checkbox_switch() {
    snapshot_both(
        "checkbox_switch",
        Some(vec2(440.0, 250.0)),
        |ui| {
            use beau::{Checkbox, Switch};
            let t = beau::theme(ui);
            ui.spacing_mut().item_spacing = vec2(t.space.xl, t.space.md);
            ui.horizontal(|ui| {
                ui.add(Checkbox::new(&mut false).label("Unchecked"));
                ui.add(Checkbox::new(&mut true).label("Checked"));
                ui.add(Checkbox::new(&mut false).label("Mixed").indeterminate(true));
                ui.add(Checkbox::new(&mut true).label("Focused"));
                ui.add(Checkbox::new(&mut true).accessible_name("No label"));
            });
            ui.horizontal(|ui| {
                ui.add_enabled(false, Checkbox::new(&mut false).label("Disabled"));
                ui.add_enabled(false, Checkbox::new(&mut true).label("Disabled"));
            });
            ui.add_space(t.space.md);
            ui.horizontal(|ui| {
                ui.add(Switch::new(&mut false).label("Off"));
                ui.add(Switch::new(&mut true).label("On"));
                ui.add(Switch::new(&mut true).accessible_name("No label"));
            });
            ui.horizontal(|ui| {
                ui.add_enabled(false, Switch::new(&mut false).label("Disabled"));
                ui.add_enabled(false, Switch::new(&mut true).label("Disabled"));
            });
            // On a raised surface, where the off track has least contrast.
            Card::new().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(Checkbox::new(&mut false).label("On a card"));
                    ui.add(Switch::new(&mut false).label("On a card"));
                });
            });
        },
        |h| {
            h.get_by_label("Focused").focus();
        },
    );
}

#[test]
fn slider() {
    snapshot_both(
        "slider",
        Some(vec2(440.0, 250.0)),
        |ui| {
            use beau::Slider;
            let t = beau::theme(ui);
            ui.spacing_mut().item_spacing = vec2(t.space.xl, t.space.md);
            ui.horizontal(|ui| {
                ui.add(Slider::new(&mut 0.0_f32, 0.0..=1.0).accessible_name("Empty"));
                ui.add(Slider::new(&mut 0.4_f32, 0.0..=1.0).accessible_name("Focused"));
            });
            ui.horizontal(|ui| {
                ui.add(Slider::new(&mut 1.0_f32, 0.0..=1.0).accessible_name("Full"));
                ui.add_enabled(
                    false,
                    Slider::new(&mut 0.6_f32, 0.0..=1.0).accessible_name("Disabled"),
                );
            });
            ui.add(
                Slider::new(&mut 15_u32, 0..=60)
                    .show_value(true)
                    .accessible_name("Minutes"),
            );
            // On a raised surface, where the rail has least contrast.
            Card::new().show(ui, |ui| {
                ui.add(
                    Slider::new(&mut 0.25_f32, 0.0..=1.0)
                        .width(240.0)
                        .accessible_name("On a card"),
                );
            });
        },
        |h| h.get_by_label("Focused").focus(),
    );
}

#[test]
fn popover() {
    snapshot_both_with(
        // A fixed viewport: popovers are Areas, which fitting can't see.
        "popover",
        Some(vec2(360.0, 220.0)),
        // Soft shadows, like the dialog.
        &SnapshotOptions::new().threshold(DIALOG_THRESHOLD),
        |ui| {
            let t = beau::theme(ui);
            let trigger = ui.add(Button::new("Share").icon(beau::icons::LINK));
            if ui.ctx().cumulative_pass_nr() == 0 {
                Popover::set_open(ui.ctx(), trigger.id.with("beau.popover"), true);
            }
            Popover::new(&trigger).width(260.0).show(ui.ctx(), |ui| {
                ui.label(t.text("Share task", TextRole::BodyStrong));
                ui.label(
                    t.text("Anyone with the link can view it.", TextRole::Body)
                        .color(t.colors.text_muted),
                );
                ui.add_space(t.space.md);
                ui.add(Button::new("Copy link").size(Size::Sm));
            });
        },
        |_| {},
    );
}

#[test]
fn tooltip() {
    snapshot_both_with(
        "tooltip",
        Some(vec2(280.0, 120.0)),
        &SnapshotOptions::default(),
        |ui| {
            ui.add_space(40.0);
            ui.horizontal(|ui| {
                ui.add_space(80.0);
                let delete = ui.add(Button::icon_only(beau::icons::TRASH_2, "Delete").ghost());
                Tooltip::new("Delete task")
                    .shortcut("Del")
                    .show(ui, &delete);
            });
        },
        |h| {
            h.get_by_label("Delete").hover();
            // Rest on the button past the tooltip delay.
            for _ in 0..30 {
                h.step();
            }
        },
    );
}

#[test]
fn select() {
    snapshot_both_with(
        // A fixed viewport: the open list is an Area.
        "select",
        Some(vec2(420.0, 260.0)),
        &SnapshotOptions::new().threshold(DIALOG_THRESHOLD),
        |ui| {
            let t = beau::theme(ui);
            let mut project = 1;
            let mut empty: Option<u8> = None;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = t.space.lg;
                ui.vertical(|ui| {
                    ui.set_width(180.0);
                    let select = ui.add(
                        Select::new("project", &mut project)
                            .label("Project")
                            .option_dot(0, "Backend", Color32::from_rgb(0x3B, 0x82, 0xF6))
                            .option_dot(1, "Design", Color32::from_rgb(0xE5, 0x48, 0x4D))
                            .option_dot(2, "Frontend", Color32::from_rgb(0x30, 0xA4, 0x6C)),
                    );
                    if ui.ctx().cumulative_pass_nr() == 0 {
                        Popover::set_open(ui.ctx(), select.id.with("beau.popover"), true);
                    }
                });
                ui.vertical(|ui| {
                    ui.set_width(180.0);
                    ui.add(
                        Select::new("assignee", &mut empty)
                            .label("Assignee")
                            .placeholder("Unassigned")
                            .option(Some(1), "Ibrahim"),
                    );
                    ui.add_space(t.space.md);
                    ui.add_enabled(
                        false,
                        Select::new("disabled", &mut project)
                            .label("Disabled")
                            .option(1, "Design"),
                    );
                });
            });
        },
        |_| {},
    );
}

#[test]
fn menu() {
    snapshot_both_with(
        // A fixed viewport: the open menu is an Area.
        "menu",
        Some(vec2(320.0, 300.0)),
        &SnapshotOptions::new().threshold(DIALOG_THRESHOLD),
        |ui| {
            let trigger = ui.add(Button::icon_only(beau::icons::ELLIPSIS, "Actions").ghost());
            let menu = Menu::new(&trigger);
            if ui.ctx().cumulative_pass_nr() == 0 {
                Popover::set_open(ui.ctx(), menu.id(), true);
            }
            menu.show(ui.ctx(), |menu| {
                let _ = menu.add(
                    MenuItem::new("Edit")
                        .icon(beau::icons::PENCIL)
                        .shortcut("Enter"),
                );
                let _ = menu.add(
                    MenuItem::new("Duplicate")
                        .icon(beau::icons::COPY)
                        .shortcut("Cmd+D"),
                );
                let _ = menu.add(MenuItem::new("Show completed").checked(true));
                menu.separator();
                menu.label("Move to");
                let _ = menu.add(MenuItem::new("Archive").icon(beau::icons::ARCHIVE));
                menu.separator();
                let _ = menu.add(
                    MenuItem::new("Delete")
                        .icon(beau::icons::TRASH_2)
                        .shortcut("Del")
                        .destructive(),
                );
            });
        },
        |_| {},
    );
}

#[test]
fn tabs() {
    snapshot_both(
        "tabs",
        None,
        |ui| {
            let mut view = 1;
            ui.add(
                Tabs::new("view", &mut view)
                    .tab(0, "All")
                    .tab(1, "Active")
                    .tab(2, "Done"),
            );
        },
        |_| {},
    );
}
