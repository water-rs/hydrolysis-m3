//! Selection chrome on `List` rows.
//!
//! The framework owns row selection through `List::selection`: the backend
//! paints the container behind the current row and reports it to the
//! accessibility tree, so a sidebar can show which row is current.

use waterui::component::list::List;
use waterui::prelude::*;
use waterui::reactive::binding;
use waterui_testing::{Role, UiBuilder};

const LABELS: [&str; 3] = ["First", "Second", "Third"];

#[expect(
    clippy::needless_pass_by_value,
    reason = "the binding is cloned into the mounted body, which must own it"
)]
fn selectable_list(current: Binding<Option<usize>>) -> impl View {
    let row = |index: usize| (move || text(LABELS[index])).tag(index);
    List::content((row(0), row(1), row(2))).selection(&current)
}

/// Exactly the selected row reports itself selected, and the flag follows the
/// signal without the list being rebuilt.
#[waterui::test(viewport = (400, 300))]
fn only_the_selected_row_is_marked_selected(ui: UiBuilder) {
    let current = binding(Some(1));
    let mut app = ui.mount({
        let current = current.clone();
        move || selectable_list(current.clone())
    });
    app.settle();

    let _ = app
        .query()
        .role(Role::LIST_ITEM)
        .label("First")
        .selected(false)
        .single();
    let _ = app
        .query()
        .role(Role::LIST_ITEM)
        .label("Second")
        .selected(true)
        .single();
    let _ = app
        .query()
        .role(Role::LIST_ITEM)
        .label("Third")
        .selected(false)
        .single();

    current.set(Some(2));
    app.settle();

    let _ = app
        .query()
        .role(Role::LIST_ITEM)
        .label("Second")
        .selected(false)
        .single();
    let _ = app
        .query()
        .role(Role::LIST_ITEM)
        .label("Third")
        .selected(true)
        .single();
}
