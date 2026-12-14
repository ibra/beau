//! Drawing primitives egui lacks or makes tedious: layered shadows, gradients,
//! crisp hairlines, focus rings and icon strokes.
//!
//! Everything here returns [`egui::Shape`]s (or paints into a [`egui::Painter`])
//! and takes colours and radii as arguments, so it never reaches into the theme.

mod border;
mod chevrons;
mod focus;
mod gradient;
mod icon;
mod shadow;

pub use border::{hairline_width, snap_rect, surface};
pub use chevrons::select_chevrons;
pub use focus::{
    FOCUS_GAP, FOCUS_HALO_ALPHA, FOCUS_HALO_WIDTH, FOCUS_WIDTH, focus_halo, focus_ring,
};
pub use gradient::{LinearGradient, gradient_rect};
pub use icon::ICON_STROKE;
pub(crate) use icon::{PathCmd, stroke_path};
pub use shadow::{layered_shadow, shadow_margin};
