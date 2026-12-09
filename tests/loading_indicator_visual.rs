//! Semantic check for Material's loading indicator.

use waterui::prelude::*;
use waterui_testing::{Role, UiBuilder};

fn indicator() -> impl View {
    vstack((waterui::component::progress::loading().label("Loading"),)).padding()
}

/// The indicator is an indeterminate progress indicator, and says so.
#[waterui::test(viewport = (120, 120))]
fn the_loading_indicator_exposes_progress_semantics(ui: UiBuilder) {
    let mut app = ui.mount(indicator);

    app.query()
        .role(Role::PROGRESS_INDICATOR)
        .label("Loading")
        .assert_exists();
}
