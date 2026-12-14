use egui::{
    Color32, CornerRadius, FontId, Painter, Response, Sense, Stroke, Ui, Widget, pos2, vec2,
};

use crate::{Theme, paint, theme, tokens::Weight, typography};

/// A keyboard key hint, like `esc` or `⌘K`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// ui.add(beau::components::Kbd::new("esc"));
/// # });
/// ```
#[must_use = "add it with `ui.add(...)`"]
pub struct Kbd {
    text: String,
}

impl Kbd {
    /// A key hint with the given label.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

impl Widget for Kbd {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = KeyStyle::standard(&theme(ui), ui.ctx());
        let size = vec2(key_width(ui.painter(), &self.text, &style), style.height);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            paint_key(ui.painter(), rect, &self.text, &style);
        }
        response
    }
}

/// How keycaps look in a particular place.
#[derive(Clone, Copy)]
pub(crate) struct KeyStyle {
    pub height: f32,
    pub font: f32,
    pub fill: Color32,
    pub stroke: Stroke,
    pub ink: Color32,
    pub radius: u8,
}

impl KeyStyle {
    /// On the page and in menus: a 20pt cap on `surface` with a hairline.
    pub fn standard(t: &Theme, ctx: &egui::Context) -> Self {
        Self {
            height: 20.0,
            font: 11.0,
            fill: t.colors.surface,
            stroke: t.divider(ctx),
            ink: t.colors.text_subtle,
            radius: t.radius.sm,
        }
    }

    /// Inside an inverted tooltip whose text is `ink`: a 16pt cap washed
    /// with the text colour, no outline.
    pub fn inverted(t: &Theme, ink: Color32) -> Self {
        Self {
            height: 16.0,
            font: 11.0,
            fill: ink.gamma_multiply(0.14),
            stroke: Stroke::NONE,
            ink: ink.gamma_multiply(0.75),
            radius: t.radius.sm - 1,
        }
    }

    fn font_id(&self) -> FontId {
        FontId::new(self.font, typography::family(Weight::Medium))
    }
}

/// Gap between the caps of a chord like `Shift` `F10`.
const KEY_GAP: f32 = 2.0;

/// The keys of a shortcut: `"Shift+F10"` is two caps, `"⌘K"` and `"+"` are one.
pub(crate) fn split_keys(shortcut: &str) -> Vec<&str> {
    if shortcut.len() > 1 && shortcut.contains('+') {
        shortcut.split('+').filter(|k| !k.is_empty()).collect()
    } else {
        vec![shortcut]
    }
}

fn key_width(painter: &Painter, key: &str, style: &KeyStyle) -> f32 {
    let label = painter
        .layout_no_wrap(key.to_owned(), style.font_id(), Color32::PLACEHOLDER)
        .size()
        .x;
    // Square for a single character, padded otherwise.
    (label + 2.0 * (style.height * 0.3).round()).max(style.height)
}

fn paint_key(painter: &Painter, rect: egui::Rect, key: &str, style: &KeyStyle) {
    painter.add(paint::surface(
        rect,
        CornerRadius::same(style.radius),
        style.fill,
        style.stroke,
    ));
    let galley = painter.layout_no_wrap(key.to_owned(), style.font_id(), style.ink);
    painter.galley(rect.center() - galley.size() / 2.0, galley, style.ink);
}

/// The width of a shortcut drawn as keycaps.
pub(crate) fn keys_width(painter: &Painter, shortcut: &str, style: &KeyStyle) -> f32 {
    let keys = split_keys(shortcut);
    let caps: f32 = keys.iter().map(|k| key_width(painter, k, style)).sum();
    caps + KEY_GAP * keys.len().saturating_sub(1) as f32
}

/// Paint a shortcut as keycaps, starting at `left` and centred on `cy`.
/// Returns the width used.
pub(crate) fn paint_keys(
    painter: &Painter,
    left: f32,
    cy: f32,
    shortcut: &str,
    style: &KeyStyle,
) -> f32 {
    let mut x = left;
    for key in split_keys(shortcut) {
        let w = key_width(painter, key, style);
        let rect =
            egui::Rect::from_min_size(pos2(x, cy - style.height / 2.0), vec2(w, style.height));
        paint_key(painter, rect, key, style);
        x += w + KEY_GAP;
    }
    (x - KEY_GAP - left).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::split_keys;

    #[test]
    fn splits_chords_but_not_single_keys() {
        assert_eq!(split_keys("Shift+F10"), ["Shift", "F10"]);
        assert_eq!(split_keys("⌘K"), ["⌘K"]);
        assert_eq!(split_keys("+"), ["+"]);
        assert_eq!(split_keys("Del"), ["Del"]);
    }
}
