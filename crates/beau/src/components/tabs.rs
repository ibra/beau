use egui::{
    Color32, CornerRadius, FontId, Rect, Response, Sense, Ui, UiBuilder, Widget, WidgetInfo,
    accesskit::Role, pos2, vec2,
};

use crate::{
    behavior::ListNav,
    motion, paint, theme,
    tokens::{Level, Weight},
    typography,
};

/// A segmented row of tabs for switching between views. A raised indicator
/// slides to the selected tab.
///
/// **Keyboard:** the row is one tab stop, on the selected tab. Left and
/// Right select the previous and next tab, and Home and End the first and
/// last.
///
/// `ui.add(Tabs::new(..))` returns a response for the whole row, which is
/// [`Response::changed`] on the pass another tab is selected.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use beau::Tabs;
/// let mut view = 0;
/// ui.add(
///     Tabs::new("view", &mut view)
///         .tab(0, "All")
///         .tab(1, "Active")
///         .tab(2, "Done"),
/// );
/// # });
/// ```
#[must_use = "add it with `ui.add(...)`"]
pub struct Tabs<'v, T> {
    id_salt: egui::IdSalt,
    value: &'v mut T,
    tabs: Vec<(T, String)>,
}

impl<'v, T: PartialEq + Clone> Tabs<'v, T> {
    /// Tabs selecting `value`. `id_salt` must be unique within the parent
    /// `Ui`.
    pub fn new(id_salt: impl egui::AsIdSalt, value: &'v mut T) -> Self {
        Self {
            id_salt: egui::IdSalt::new(id_salt),
            value,
            tabs: Vec::new(),
        }
    }

    /// Add a tab.
    pub fn tab(mut self, value: T, label: impl Into<String>) -> Self {
        self.tabs.push((value, label.into()));
        self
    }
}

/// Space between the track's edge and the indicator.
const INSET: f32 = 2.0;

impl<T: PartialEq + Clone> Widget for Tabs<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = theme(ui);
        let c = &t.colors;
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(self.id_salt);
        let font = FontId::new(t.type_scale.body.size, typography::family(Weight::Medium));
        let pad = t.space.lg;

        let galleys: Vec<_> = self
            .tabs
            .iter()
            .map(|(_, label)| {
                ui.painter()
                    .layout_no_wrap(label.clone(), font.clone(), Color32::PLACEHOLDER)
            })
            .collect();
        let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 2.0 * pad).collect();
        let width = widths.iter().sum::<f32>() + 2.0 * INSET;
        let (rect, mut response) =
            ui.allocate_exact_size(vec2(width, t.controls.md), Sense::hover());
        let tab_id = |i: usize| id.with(("beau.tab", i));

        // Selection follows focus: a tab focused by the arrow keys is selected.
        let mut selected = self.tabs.iter().position(|(v, _)| v == self.value);
        if let Some(i) = (0..self.tabs.len()).find(|&i| ctx.memory(|m| m.has_focus(tab_id(i)))) {
            selected = Some(i);
        }

        let child = ui.new_child(UiBuilder::new().max_rect(rect).id_salt("beau.tablist"));
        let mut nav = ListNav::new(&ctx, id.with("beau.nav"))
            .horizontal(true)
            .roles(Role::TabList, Role::Tab);
        if let Some(i) = selected {
            nav = nav.tab_stop(i);
        }
        let mut x = rect.left() + INSET;
        let mut segments = Vec::with_capacity(self.tabs.len());
        let mut any_focus = false;
        for (i, ((_, label), w)) in self.tabs.iter().zip(&widths).enumerate() {
            let seg = Rect::from_min_size(
                pos2(x, rect.top() + INSET),
                vec2(*w, rect.height() - 2.0 * INSET),
            );
            x += w;
            let sense = nav.sense(i);
            let tab = child.interact(seg, tab_id(i), sense);
            let is_selected = selected == Some(i);
            tab.widget_info(|| WidgetInfo::selected(Role::Tab, true, is_selected, label));
            any_focus |= nav.item(&child, i, &tab);
            // ListNav marks the focused item selected; a tab is selected
            // whether or not it has focus.
            ctx.accesskit_node_builder(tab.id, |node| node.set_selected(is_selected));
            if tab.clicked() {
                selected = Some(i);
            }
            segments.push((seg, tab.hovered()));
        }
        nav.finish(&child);

        if let Some(i) = selected
            && *self.value != self.tabs[i].0
        {
            *self.value = self.tabs[i].0.clone();
            response.mark_changed();
        }

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same(t.radius.md), c.bg);
            if let Some(i) = selected {
                // Animate relative to the row, so moving the row doesn't.
                let (seg, _) = segments[i];
                let left = motion::value(
                    &ctx,
                    id.with("beau.x"),
                    seg.left() - rect.left(),
                    t.motion.base,
                );
                let w = motion::value(&ctx, id.with("beau.w"), seg.width(), t.motion.base);
                let indicator =
                    Rect::from_min_size(pos2(rect.left() + left, seg.top()), vec2(w, seg.height()));
                let radius = CornerRadius::same(t.radius.sm);
                p.extend(paint::layered_shadow(
                    indicator,
                    radius,
                    t.elevation.get(Level::Raised),
                ));
                p.add(paint::surface(
                    indicator,
                    radius,
                    c.surface_overlay,
                    t.divider(&ctx),
                ));
                let focus = motion::toggle(&ctx, id.with("beau.focus"), any_focus, t.motion.base);
                p.add(paint::focus_ring(indicator, radius, c.focus_ring, focus));
            }
            for (i, (galley, (seg, hovered))) in galleys.into_iter().zip(&segments).enumerate() {
                let on = motion::toggle(
                    &ctx,
                    tab_id(i).with("beau.ink"),
                    selected == Some(i) || *hovered,
                    t.motion.fast,
                );
                let ink = c.text_muted.lerp_to_gamma(c.text, on);
                p.galley(seg.center() - galley.size() / 2.0, galley, ink);
            }
        }
        response
    }
}
