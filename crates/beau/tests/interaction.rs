//! Interaction tests: components driven with pointer and keyboard input
//! through `egui_kittest`. They need no renderer.

use egui::{Key, pos2};
use egui_kittest::{
    Harness,
    kittest::{NodeT as _, Queryable as _},
};

/// A 200pt slider over 0..=100 in whole steps.
fn slider_harness() -> Harness<'static, u32> {
    let mut harness = Harness::builder()
        // Enough steps for the springs to settle after each input.
        .with_max_steps(64)
        .with_context_setup(beau::install)
        .build_ui_state(
            |ui, value: &mut u32| {
                ui.add(
                    beau::Slider::new(value, 0..=100)
                        .width(200.0)
                        .accessible_name("Volume"),
                );
            },
            50,
        );
    harness.run();
    harness
}

#[test]
fn slider_arrow_keys_step_and_home_end_jump() {
    let mut harness = slider_harness();
    harness.get_by_label("Volume").focus();
    harness.run();

    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(*harness.state(), 51);

    harness.key_press(Key::ArrowLeft);
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_eq!(*harness.state(), 49);

    harness.key_press(Key::End);
    harness.run();
    assert_eq!(*harness.state(), 100);
    // Clamped at the end.
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(*harness.state(), 100);

    harness.key_press(Key::Home);
    harness.run();
    assert_eq!(*harness.state(), 0);
}

#[test]
fn slider_drag_follows_the_pointer_and_clamps() {
    let mut harness = slider_harness();
    let rail = harness.get_by_label("Volume").rect();
    let y = rail.center().y;

    // Grab the knob in the middle and pull it a quarter of the rail right.
    harness.drag_at(pos2(rail.center().x, y));
    harness.run();
    harness.hover_at(pos2(rail.center().x + rail.width() / 4.0, y));
    harness.run();
    let dragged = *harness.state();
    assert!((70..=80).contains(&dragged), "dragged to {dragged}");

    // Past the right end: clamped to the maximum.
    harness.hover_at(pos2(rail.right() + 80.0, y));
    harness.run();
    assert_eq!(*harness.state(), 100);

    // Released: moving the pointer no longer changes the value.
    harness.drop_at(pos2(rail.right() + 80.0, y));
    harness.run();
    harness.hover_at(pos2(rail.left(), y));
    harness.run();
    assert_eq!(*harness.state(), 100);

    // A click on the rail jumps there.
    harness.drag_at(pos2(rail.left() + 1.0, y));
    harness.run();
    harness.drop_at(pos2(rail.left() + 1.0, y));
    harness.run();
    assert_eq!(*harness.state(), 0);
}

/// A page with a "Share" button that opens a popover, and a "Page" button
/// behind it. The state counts clicks on "Page".
fn popover_harness() -> Harness<'static, u32> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(480.0, 320.0))
        .with_max_steps(64)
        .with_context_setup(beau::install)
        .build_ui_state(
            |ui, page_clicks: &mut u32| {
                if ui.button("Page").clicked() {
                    *page_clicks += 1;
                }
                let trigger = ui.add(beau::Button::new("Share"));
                beau::Popover::new(&trigger).show(ui.ctx(), |ui| {
                    let _ = ui.button("Inside");
                    if ui.button("Done").clicked() {
                        ui.close();
                    }
                    let nested = ui.button("More");
                    beau::Popover::new(&nested).show(ui.ctx(), |ui| {
                        let _ = ui.button("Nested");
                    });
                });
            },
            0,
        );
    harness.run();
    harness
}

fn is_shown(harness: &Harness<'_, u32>, label: &str) -> bool {
    harness.query_by_label(label).is_some()
}

#[test]
fn popover_toggles_from_its_trigger_and_closes_on_escape() {
    let mut harness = popover_harness();
    assert!(!is_shown(&harness, "Inside"));

    harness.get_by_label("Share").click();
    harness.run();
    assert!(is_shown(&harness, "Inside"));

    harness.key_press(Key::Escape);
    harness.run();
    assert!(!is_shown(&harness, "Inside"), "Escape closes it");
}

#[test]
fn popover_closes_on_outside_click_without_clicking_the_page() {
    let mut harness = popover_harness();
    harness.get_by_label("Share").click();
    harness.run();

    // A click inside keeps it open.
    harness.get_by_label("Inside").click();
    harness.run();
    assert!(is_shown(&harness, "Inside"));

    // The first click outside only closes it: the page doesn't react.
    harness.get_by_label("Page").click();
    harness.run();
    assert!(!is_shown(&harness, "Inside"));
    assert_eq!(*harness.state(), 0);
    harness.get_by_label("Page").click();
    harness.run();
    assert_eq!(*harness.state(), 1);
}

#[test]
fn popover_content_closes_it_with_ui_close() {
    let mut harness = popover_harness();
    harness.get_by_label("Share").click();
    harness.run();
    harness.get_by_label("Done").click();
    harness.run();
    assert!(!is_shown(&harness, "Inside"));
}

#[test]
fn nested_popovers_close_innermost_first() {
    let mut harness = popover_harness();
    harness.get_by_label("Share").click();
    harness.run();
    harness.get_by_label("More").click();
    harness.run();
    assert!(is_shown(&harness, "Nested"));

    // A click in the outer popover closes only the nested one.
    harness.get_by_label("Inside").click();
    harness.run();
    assert!(!is_shown(&harness, "Nested"));
    assert!(is_shown(&harness, "Inside"));

    harness.get_by_label("More").click();
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!is_shown(&harness, "Nested"));
    assert!(is_shown(&harness, "Inside"), "one Escape closes one level");
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!is_shown(&harness, "Inside"));
}

#[test]
fn popover_returns_focus_to_its_trigger() {
    let mut harness = popover_harness();
    harness.get_by_label("Share").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(is_shown(&harness, "Inside"));

    // Tab stays inside the popover.
    for _ in 0..5 {
        harness.key_press(Key::Tab);
        harness.run();
        let focused = harness.get_by(|node| node.is_focused());
        let label = focused.accesskit_node().label().unwrap_or_default();
        assert!(
            ["Inside", "Done", "More"].contains(&label.as_str()),
            "focus escaped to {label:?}"
        );
    }

    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.get_by_label("Share").accesskit_node().is_focused());
}

#[test]
fn tooltip_shows_after_a_delay_and_hides_when_pressed() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 200.0))
        .with_context_setup(beau::install)
        .build_ui(|ui| {
            ui.add_space(60.0);
            let reset = ui.add(beau::Button::new("Reset"));
            beau::Tooltip::new("Restore defaults").show(ui, &reset);
        });
    harness.run();
    let tip = |h: &Harness<'_>| h.query_by_label("Restore defaults").is_some();

    harness.get_by_label("Reset").hover();
    harness.step();
    assert!(!tip(&harness), "not before the delay");
    for _ in 0..40 {
        harness.step();
    }
    assert!(tip(&harness), "shown after resting on the widget");

    harness.get_by_label("Reset").click();
    for _ in 0..30 {
        harness.step();
    }
    assert!(!tip(&harness), "pressing the widget hides it");
}

/// A "Priority" select over 1..=3, starting at 2 (Medium).
fn select_harness() -> Harness<'static, u32> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(360.0, 320.0))
        .with_max_steps(64)
        .with_context_setup(beau::install)
        .build_ui_state(
            |ui, value: &mut u32| {
                let _ = ui.button("Before");
                ui.add(
                    beau::Select::new("priority", value)
                        .label("Priority")
                        .width(160.0)
                        .option(1, "Low")
                        .option(2, "Medium")
                        .option(3, "High"),
                );
            },
            2,
        );
    harness.run();
    harness
}

fn focused_label(harness: &Harness<'_, u32>) -> String {
    harness
        .query_by(|node| node.is_focused())
        .map(|n| n.accesskit_node().label().unwrap_or_default())
        .unwrap_or_else(|| "<none>".to_owned())
}

#[test]
fn select_chooses_with_the_pointer() {
    let mut harness = select_harness();
    assert!(harness.query_by_label("High").is_none());

    harness.get_by_label("Priority").click();
    harness.run();
    harness.get_by_label("High").click();
    harness.run();
    assert_eq!(*harness.state(), 3);
    assert!(
        harness.query_by_label("Low").is_none(),
        "closes after a choice"
    );
}

#[test]
fn select_is_keyboard_operable_end_to_end() {
    let mut harness = select_harness();
    harness.get_by_label("Before").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert_eq!(focused_label(&harness), "Priority");

    // Down opens the list with the chosen option focused.
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(focused_label(&harness), "Medium");

    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(focused_label(&harness), "High");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*harness.state(), 3);
    assert!(harness.query_by_label("Low").is_none());
    assert_eq!(focused_label(&harness), "Priority", "focus returns");

    // Escape closes without choosing.
    harness.key_press(Key::Enter);
    harness.run();
    harness.key_press(Key::Home);
    harness.run();
    assert_eq!(focused_label(&harness), "Low");
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.query_by_label("Low").is_none());
    assert_eq!(*harness.state(), 3);
    assert_eq!(focused_label(&harness), "Priority");
}

#[test]
fn select_in_a_dialog_closes_before_the_dialog() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(640.0, 480.0))
        .with_max_steps(64)
        .with_context_setup(beau::install)
        .build_ui_state(
            |ui, (open, value): &mut (bool, u32)| {
                beau::Dialog::new("dialog")
                    .title("New task")
                    .open(open)
                    .show(ui.ctx(), |ui| {
                        ui.add(
                            beau::Select::new("status", value)
                                .label("Status")
                                .option(1, "Todo")
                                .option(2, "Done"),
                        );
                        let _ = ui.button("Elsewhere");
                    });
            },
            (true, 1),
        );
    harness.run();

    harness.get_by_label("Status").click();
    harness.run();
    assert!(harness.query_by_label("Done").is_some());
    harness.key_press(Key::Escape);
    harness.run();
    assert!(
        harness.query_by_label("Done").is_none(),
        "Escape closes the list"
    );
    assert!(harness.state().0, "but not the dialog");

    harness.get_by_label("Status").click();
    harness.run();
    harness.get_by_label("Elsewhere").click();
    harness.run();
    assert!(harness.query_by_label("Done").is_none());
    assert!(
        harness.state().0,
        "a click in the dialog only closes the list"
    );

    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().0, "then Escape closes the dialog");
}

/// A focusable "Row" with a context menu: Edit, Duplicate, Delete. The
/// state records the last item activated.
fn menu_harness() -> Harness<'static, String> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(360.0, 320.0))
        .with_max_steps(64)
        .with_context_setup(beau::install)
        .build_ui_state(
            |ui, last: &mut String| {
                let _ = ui.button("Before");
                let row = ui.button("Row");
                beau::Menu::context(&row).show(ui.ctx(), |menu| {
                    for label in ["Edit", "Duplicate"] {
                        if menu.add(beau::MenuItem::new(label)).clicked() {
                            *last = label.to_owned();
                        }
                    }
                    menu.separator();
                    let delete = beau::MenuItem::new("Delete").shortcut("Del").destructive();
                    if menu.add(delete).clicked() {
                        *last = "Delete".to_owned();
                    }
                });
            },
            String::new(),
        );
    harness.run();
    harness
}

fn focused(harness: &Harness<'_, String>) -> String {
    harness
        .query_by(|node| node.is_focused())
        .map(|n| n.accesskit_node().label().unwrap_or_default())
        .unwrap_or_else(|| "<none>".to_owned())
}

#[test]
fn menu_opens_on_right_click_and_activates_with_the_pointer() {
    let mut harness = menu_harness();
    assert!(harness.query_by_label("Edit").is_none());

    harness.get_by_label("Row").click_secondary();
    harness.run();
    assert!(
        harness.query_by_label("Edit").is_some(),
        "right-click opens"
    );
    assert_eq!(focused(&harness), "Edit", "the first item has focus");

    harness.get_by_label("Duplicate").click();
    harness.run();
    assert_eq!(harness.state(), "Duplicate");
    assert!(
        harness.query_by_label("Edit").is_none(),
        "closes after a click"
    );
    assert_eq!(focused(&harness), "Row", "focus returns to the row");
}

#[test]
fn menu_is_keyboard_operable_end_to_end() {
    let mut harness = menu_harness();
    harness.get_by_label("Row").focus();
    harness.run();

    harness.key_press_modifiers(egui::Modifiers::SHIFT, Key::F10);
    harness.run();
    assert_eq!(focused(&harness), "Edit", "Shift+F10 opens it");

    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(focused(&harness), "Duplicate");
    harness.key_press(Key::End);
    harness.run();
    assert_eq!(focused(&harness), "Delete", "the separator is skipped");
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(focused(&harness), "Edit", "wraps around");

    // Type-ahead.
    harness.event(egui::Event::Text("d".to_owned()));
    harness.run();
    assert_eq!(focused(&harness), "Duplicate");
    harness.event(egui::Event::Text("d".to_owned()));
    harness.run();
    assert_eq!(focused(&harness), "Delete", "the same letter cycles");

    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state(), "Delete");
    assert!(harness.query_by_label("Edit").is_none());
    assert_eq!(focused(&harness), "Row");

    // The Menu key opens it too, and Escape closes without activating.
    harness.key_press(Key::Menu);
    harness.run();
    assert_eq!(focused(&harness), "Edit");
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.query_by_label("Edit").is_none());
    assert_eq!(harness.state(), "Delete");
    assert_eq!(focused(&harness), "Row");
}

/// Tabs over 0..3 (All, Active, Done), starting at Active.
fn tabs_harness() -> Harness<'static, u32> {
    let mut harness = Harness::builder()
        .with_max_steps(64)
        .with_context_setup(beau::install)
        .build_ui_state(
            |ui, view: &mut u32| {
                let _ = ui.button("Before");
                ui.add(
                    beau::Tabs::new("view", view)
                        .tab(0, "All")
                        .tab(1, "Active")
                        .tab(2, "Done"),
                );
            },
            1,
        );
    harness.run();
    harness
}

#[test]
fn tabs_select_with_the_pointer_and_report_roles() {
    let mut harness = tabs_harness();
    let done = harness.get_by_label("Done");
    assert_eq!(done.accesskit_node().role(), egui::accesskit::Role::Tab);
    assert!(!done.accesskit_node().is_selected().unwrap_or(false));
    assert!(
        harness
            .get_by_label("Active")
            .accesskit_node()
            .is_selected()
            .unwrap_or(false)
    );
    assert!(
        harness
            .query_by(|n| n.role() == egui::accesskit::Role::TabList)
            .is_some()
    );

    harness.get_by_label("Done").click();
    harness.run();
    assert_eq!(*harness.state(), 2);
    assert!(
        harness
            .get_by_label("Done")
            .accesskit_node()
            .is_selected()
            .unwrap_or(false)
    );
}

#[test]
fn tabs_are_one_tab_stop_with_arrow_keys() {
    let mut harness = tabs_harness();
    harness.get_by_label("Before").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert_eq!(
        focused_label(&harness),
        "Active",
        "Tab enters at the selected tab"
    );

    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(focused_label(&harness), "Done");
    assert_eq!(*harness.state(), 2, "focus selects");
    harness.key_press(Key::Home);
    harness.run();
    assert_eq!(*harness.state(), 0);
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_eq!(*harness.state(), 0, "no wrap");
    harness.key_press(Key::End);
    harness.run();
    assert_eq!(*harness.state(), 2);

    harness.key_press(Key::Tab);
    harness.run();
    assert_ne!(focused_label(&harness), "All", "Tab leaves the row");
}
