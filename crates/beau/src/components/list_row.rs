//! The 28pt row shared by lists in popovers: Select's options and Menu's
//! items.

use egui::{Color32, CornerRadius, Response, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::kbd::{KeyStyle, keys_width, paint_keys};
use crate::{Icon, behavior::ListNav, icons, motion, theme};

/// What sits before a row's label.
#[derive(Clone, Copy)]
pub(crate) enum Lead {
    None,
    Dot(Color32),
    Icon(Icon),
}

impl Lead {
    /// Paint it centred in a slot of `size` at `center`.
    pub(crate) fn paint(
        self,
        painter: &egui::Painter,
        center: egui::Pos2,
        size: f32,
        ink: Color32,
    ) {
        match self {
            Self::None => {}
            Self::Dot(color) => {
                painter.circle_filled(center, 3.5, color);
            }
            Self::Icon(icon) => {
                let color = icon.explicit_color().unwrap_or(ink);
                icon.paint_at(painter, center, icon.explicit_size().unwrap_or(size), color);
            }
        }
    }

    pub(crate) fn is_some(self) -> bool {
        !matches!(self, Self::None)
    }
}

/// What sits at the end of a row.
#[derive(Clone, Copy)]
pub(crate) enum Trailing<'a> {
    None,
    /// A check mark (the chosen option).
    Check,
    /// A shortcut drawn as keycaps.
    Keys(&'a str),
}

/// One row of a list in a popover.
pub(crate) struct ListRow<'a> {
    pub label: &'a str,
    pub lead: Lead,
    /// Reserve the lead slot even when this row has no lead, so labels align.
    pub lead_slot: bool,
    pub trailing: Trailing<'a>,
    /// Label colour.
    pub ink: Color32,
    /// Colour of an icon lead without its own colour.
    pub lead_ink: Color32,
    /// Take keyboard focus this pass.
    pub focus: bool,
    /// Report the label to type-ahead.
    pub typeahead: bool,
}

impl ListRow<'_> {
    /// Show the row, `width` wide, as list item `key`. `info` describes it
    /// to accessibility. The highlight follows keyboard focus, and focus
    /// follows the pointer.
    pub(crate) fn show(
        &self,
        ui: &mut Ui,
        nav: &mut ListNav,
        key: usize,
        width: f32,
        info: impl Fn() -> WidgetInfo,
    ) -> Response {
        let t = theme(ui);
        let c = &t.colors;
        let sense = nav.sense(key);
        let (rect, response) = ui.allocate_exact_size(vec2(width, t.controls.md), sense);
        response.widget_info(info);
        if self.focus {
            response.request_focus();
        }
        if response.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
            response.request_focus();
        }
        let focused = if self.typeahead {
            nav.item_text(ui, key, self.label, &response)
        } else {
            nav.item(ui, key, &response)
        };
        let wash = motion::toggle(
            ui.ctx(),
            response.id.with("beau.wash"),
            focused,
            t.motion.fast,
        );

        let p = ui.painter().clone();
        if wash > 0.0 {
            p.rect_filled(
                rect,
                CornerRadius::same(t.radius.sm),
                c.surface_hover.gamma_multiply(wash),
            );
        }
        // With the list's padding, labels and checks line up with a
        // Select trigger's label and chevrons.
        let pad = t.space.sm;
        let slot = t.controls.icon;
        let cy = rect.center().y;
        let mut x = rect.left() + pad;
        if self.lead_slot {
            self.lead
                .paint(&p, pos2(x + slot / 2.0, cy), slot, self.lead_ink);
            x += slot + t.space.sm;
        }
        let galley = p.layout_no_wrap(self.label.to_owned(), t.type_scale.body.font_id(), self.ink);
        p.galley(pos2(x, cy - galley.size().y / 2.0), galley, self.ink);
        match self.trailing {
            Trailing::None => {}
            Trailing::Check => {
                let check = t.controls.icon - 2.0;
                icons::CHECK.paint_at(
                    &p,
                    pos2(rect.right() - pad - check / 2.0, cy),
                    check,
                    c.text,
                );
            }
            Trailing::Keys(keys) => {
                let style = KeyStyle::standard(&t, ui.ctx());
                let w = keys_width(&p, keys, &style);
                // Right-aligned with the check on other rows.
                paint_keys(&p, rect.right() - pad - w, cy, keys, &style);
            }
        }
        response
    }

    /// The width this row needs: padding, lead, label, a gap and the
    /// trailing content. `check_slot` reserves room for a check even when
    /// this row has none.
    pub(crate) fn width(&self, ui: &Ui, check_slot: bool) -> f32 {
        let t = theme(ui);
        let p = ui.painter();
        let label = p
            .layout_no_wrap(
                self.label.to_owned(),
                t.type_scale.body.font_id(),
                Color32::PLACEHOLDER,
            )
            .size()
            .x;
        let lead = if self.lead_slot {
            t.controls.icon + t.space.sm
        } else {
            0.0
        };
        let trailing = match self.trailing {
            Trailing::Keys(keys) => {
                let style = KeyStyle::standard(&t, ui.ctx());
                keys_width(p, keys, &style)
            }
            _ if check_slot => t.controls.icon - 2.0,
            Trailing::Check => t.controls.icon - 2.0,
            Trailing::None => 0.0,
        };
        2.0 * t.space.sm + lead + label + t.space.xl + trailing
    }
}
