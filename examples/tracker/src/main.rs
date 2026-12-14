//! beau reference app: a small task tracker in the spirit of Linear.
//!
//! Native: `cargo run -p tracker [-- --dark] [--dialog] [--menu] [--group priority|project] [--empty] [--stock [--no-beau]] [--screenshot out.png]`
//! Web:    `trunk serve` from this directory.

mod app;
mod data;
mod glyphs;
#[cfg(not(target_arch = "wasm32"))]
mod screenshot;
mod stock;

/// Startup options (parsed from the command line on native).
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Start in dark mode.
    pub dark: bool,
    /// Open the new-task dialog at startup.
    pub dialog: bool,
    /// Open a task row's context menu at startup.
    pub menu: bool,
    /// Group the list by this at startup.
    pub group: data::GroupBy,
    /// Start with no tasks (shows the empty state).
    pub empty: bool,
    /// Show the stock-widgets page: stock egui widgets next to beau components.
    pub stock: bool,
    /// Don't install beau (implies `stock`): the same page in plain egui, for
    /// before/after comparisons.
    pub no_beau: bool,
    /// Save a screenshot to this path after startup, then exit.
    #[cfg(not(target_arch = "wasm32"))]
    pub screenshot: Option<std::path::PathBuf>,
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let mut opts = Options::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dark" => opts.dark = true,
            "--dialog" => opts.dialog = true,
            "--menu" => opts.menu = true,
            "--group" => {
                opts.group = match args.next().as_deref() {
                    Some("priority") => data::GroupBy::Priority,
                    Some("project") => data::GroupBy::Project,
                    _ => data::GroupBy::Status,
                }
            }
            "--empty" => opts.empty = true,
            "--stock" => opts.stock = true,
            "--no-beau" => opts.no_beau = true,
            "--screenshot" => opts.screenshot = args.next().map(Into::into),
            other => eprintln!("tracker: ignoring unknown argument {other:?}"),
        }
    }

    opts.stock |= opts.no_beau;
    let size = if opts.stock {
        [920.0, 720.0]
    } else {
        [1180.0, 740.0]
    };
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("beau · tracker")
            .with_inner_size(size)
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "beau-tracker",
        native_options,
        Box::new(move |cc| Ok(Box::new(app::TrackerApp::new(cc, opts)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    let web_options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .expect("no document");
        let canvas = document
            .get_element_by_id("beau_canvas")
            .expect("missing #beau_canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#beau_canvas is not a canvas");
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(app::TrackerApp::new(cc, Options::default())))),
            )
            .await;
        if let Err(e) = result {
            eframe::web_sys::console::error_1(&e);
        }
    });
}
