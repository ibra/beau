use egui::{
    Context, FontId, Id, Key, Modifiers, Pos2, Rect, Response, Sense, Ui, Vec2, WidgetInfo,
    accesskit::{Role, Toggled},
    pos2, vec2,
};

use super::{
    Popover,
    list_row::{Lead, ListRow, Trailing},
};
use crate::{
    Icon,
    behavior::{self, ListNav},
    theme,
    tokens::Weight,
    typography,
};

/// A list of actions in a popover: items with an optional icon, shortcut
/// or check, separators and group labels.
///
/// * [`Menu::new`] opens it from a trigger, such as a `⋯` button.
/// * [`Menu::context`] opens it as a context menu for any widget: on a
///   right-click at the pointer, or on the Menu key or Shift+F10 while
///   the widget has keyboard focus.
///
/// **Keyboard:** the first item has focus when it opens. Up, Down, Home
/// and End move (wrapping around); typing a letter jumps to the next item
/// that starts with it; Enter or Space activates; Escape closes. Focus
/// then returns to the trigger.
///
/// Clicking an item closes the menu. Shortcuts are only hints: handle the
/// keys themselves elsewhere.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use beau::{Menu, MenuItem, icons};
/// let row = ui.label("Right-click me");
/// Menu::context(&row).show(ui.ctx(), |menu| {
///     if menu.add(MenuItem::new("Edit").icon(icons::PENCIL).shortcut("Enter")).clicked() {
///         // …
///     }
///     menu.separator();
///     if menu.add(MenuItem::new("Delete").icon(icons::TRASH_2).shortcut("Del").destructive()).clicked() {
///         // …
///     }
/// });
/// # });
/// ```
#[must_use = "call `.show(ctx, |menu| ...)`"]
pub struct Menu {
    popover: Popover<'static>,
}

/// Width and lead slot measured on the previous pass, so every row is as
/// wide as the widest and labels line up.
#[derive(Clone, Copy, Default)]
struct Measured {
    width: f32,
    lead_slot: bool,
}

impl Menu {
    /// A menu that `trigger` opens and closes when clicked.
    pub fn new(trigger: &Response) -> Self {
        Self {
            popover: Popover::new(trigger),
        }
    }

    /// A context menu for `target`. It opens at the pointer on a
    /// right-click, or below the widget on the Menu key or Shift+F10 while
    /// the widget has keyboard focus.
    pub fn context(target: &Response) -> Self {
        let ctx = &target.ctx;
        let id = target.id.with("beau.menu");
        let anchor_id = id.with("beau.anchor");
        let mut opened_at = None;
        if target.secondary_clicked() {
            opened_at = target.interact_pointer_pos();
            // Focus returns here when the menu closes.
            target.request_focus();
        } else if target.has_focus()
            && ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Menu)
                    | i.consume_key(Modifiers::SHIFT, Key::F10)
            })
        {
            opened_at = Some(target.rect.left_bottom());
        }
        if let Some(pos) = opened_at {
            Self::open_context_at(target, pos);
        }
        let anchor = ctx
            .data(|d| d.get_temp(anchor_id))
            .map_or(target.rect, |pos| Rect::from_min_size(pos, Vec2::ZERO));
        Self {
            popover: Popover::anchored(id, anchor),
        }
    }

    /// Open `target`'s context menu at `pos` from code, as if it had been
    /// right-clicked there. Call it before [`Menu::context`] in the same
    /// pass.
    pub fn open_context_at(target: &Response, pos: Pos2) {
        let id = target.id.with("beau.menu");
        target
            .ctx
            .data_mut(|d| d.insert_temp(id.with("beau.anchor"), pos));
        Popover::set_open(&target.ctx, id, true);
    }

    /// Whether `target`'s context menu is open, e.g. to keep the target
    /// highlighted meanwhile.
    pub fn context_open(target: &Response) -> bool {
        Popover::is_open(&target.ctx, target.id.with("beau.menu"))
    }

    /// The menu's id, e.g. for [`Popover::set_open`] and
    /// [`Popover::is_open`].
    pub fn id(&self) -> Id {
        self.popover.id()
    }

    /// Show the menu while it is open. Returns what `add_contents`
    /// returned, or `None` while closed.
    pub fn show<R>(
        self,
        ctx: &Context,
        add_contents: impl FnOnce(&mut MenuUi<'_>) -> R,
    ) -> Option<R> {
        let t = theme(ctx);
        let id = self.popover.id();
        let measured_id = id.with("beau.measured");
        let last: Measured = ctx.data(|d| d.get_temp(measured_id)).unwrap_or_default();
        self.popover
            .padding(t.space.xs)
            .role(Role::Menu)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let list_id = id.with("list");
                // Focus the first item when it opens. Not in the sizing
                // pass, where a focus request is dropped.
                let appeared = !ui.is_sizing_pass() && behavior::just_appeared(ui.ctx(), list_id);
                let nav = ListNav::new(ui.ctx(), list_id)
                    .roles(Role::Menu, Role::MenuItem)
                    .typeahead(true)
                    .wrap(true);
                let mut menu = MenuUi {
                    ui,
                    nav,
                    next: 0,
                    focus_first: appeared,
                    last,
                    measured: Measured::default(),
                    activated: false,
                };
                let inner = add_contents(&mut menu);
                let MenuUi {
                    ui,
                    nav,
                    measured,
                    activated,
                    ..
                } = menu;
                nav.finish(ui);
                ui.ctx().data_mut(|d| d.insert_temp(measured_id, measured));
                if activated {
                    ui.close();
                }
                inner
            })
            .map(|shown| shown.inner)
    }
}

/// An item in a [`Menu`], added with [`MenuUi::add`].
#[must_use = "add it with `menu.add(...)`"]
pub struct MenuItem {
    label: String,
    icon: Option<Icon>,
    shortcut: Option<String>,
    destructive: bool,
    checked: Option<bool>,
}

impl MenuItem {
    /// An item with this label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: None,
            destructive: false,
            checked: None,
        }
    }

    /// An icon before the label. Labels of every item line up when any
    /// item has one.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A keyboard shortcut, shown as keycaps at the end. Separate the keys
    /// of a chord with `+`, as in `"Shift+F10"`. It is only a hint.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Draw it in the danger colour, for actions that delete or can't be
    /// undone easily.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// A toggle: a check at the end while `checked`. Replaces the shortcut.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }
}

/// The contents of an open [`Menu`].
pub struct MenuUi<'u> {
    ui: &'u mut Ui,
    nav: ListNav,
    next: usize,
    focus_first: bool,
    last: Measured,
    measured: Measured,
    activated: bool,
}

impl MenuUi<'_> {
    /// Add an item. Its response is [`Response::clicked`] when it is
    /// clicked or activated with Enter or Space; the menu then closes.
    pub fn add(&mut self, item: MenuItem) -> Response {
        let t = theme(self.ui);
        let c = &t.colors;
        let (ink, lead_ink) = if item.destructive {
            (c.danger_text, c.danger_text)
        } else {
            (c.text, c.text_muted)
        };
        let trailing = match (item.checked, &item.shortcut) {
            (Some(true), _) => Trailing::Check,
            (Some(false), _) => Trailing::None,
            (None, Some(keys)) => Trailing::Keys(keys),
            (None, None) => Trailing::None,
        };
        let key = self.next;
        self.next += 1;
        let row = ListRow {
            label: &item.label,
            lead: item.icon.map_or(Lead::None, Lead::Icon),
            lead_slot: self.last.lead_slot || item.icon.is_some(),
            trailing,
            ink,
            lead_ink,
            focus: self.focus_first && key == 0,
            typeahead: true,
        };
        let needed = row.width(self.ui, item.checked.is_some());
        self.measured.width = self.measured.width.max(needed);
        self.measured.lead_slot |= item.icon.is_some();
        let width = self.last.width.max(needed);
        let label = item.label.clone();
        let response = row.show(self.ui, &mut self.nav, key, width, || {
            WidgetInfo::labeled(Role::MenuItem, true, &label)
        });
        if let Some(checked) = item.checked {
            let toggled = if checked {
                Toggled::True
            } else {
                Toggled::False
            };
            self.ui
                .ctx()
                .accesskit_node_builder(response.id, |node| node.set_toggled(toggled));
        }
        if response.clicked() {
            self.activated = true;
        }
        response
    }

    /// A hairline between groups of items.
    pub fn separator(&mut self) {
        let t = theme(self.ui);
        let width = self.last.width.max(self.measured.width);
        let (rect, _) = self
            .ui
            .allocate_exact_size(vec2(width, 2.0 * t.space.xs + 1.0), Sense::hover());
        let p = self.ui.painter();
        let y = p.round_to_pixel_center(rect.center().y);
        p.hline(rect.x_range(), y, t.divider(self.ui.ctx()));
    }

    /// A small heading for the group of items below it.
    pub fn label(&mut self, text: impl Into<String>) {
        let t = theme(self.ui);
        let width = self.last.width.max(self.measured.width);
        let (rect, _) = self
            .ui
            .allocate_exact_size(vec2(width, t.controls.sm), Sense::hover());
        let font = FontId::new(12.0, typography::family(Weight::Medium));
        let p = self.ui.painter();
        let galley = p.layout_no_wrap(text.into(), font, t.colors.text_subtle);
        let needed = galley.size().x + 2.0 * t.space.sm;
        self.measured.width = self.measured.width.max(needed);
        let x = rect.left() + t.space.sm;
        let y = rect.center().y - galley.size().y / 2.0;
        p.galley(pos2(x, y), galley, t.colors.text_subtle);
    }
}
