//! Material Design 3 menu convenience API.

use waterui_controls::Divider;
use waterui_controls::label::LabelKind;
use waterui_controls::label::{IntoLabel, Label};
use waterui_controls::menu::{Command, CommandBuilder, Menu, MenuItem, MenuView};

/// A Material Design 3 menu trigger and popup menu.
pub type MaterialMenu<L> = Menu<L>;

/// A Material Design 3 menu item.
pub type MaterialMenuItem = MenuItem;

/// A Material Design 3 menu command.
pub type MaterialMenuCommand = Command;

/// Builder for a Material Design 3 menu command.
pub type MaterialMenuItemBuilder = CommandBuilder;

/// Creates a Material Design 3 menu.
#[must_use]
pub fn material_menu<M, L: IntoLabel<M>>(label: L, items: impl MenuView) -> MaterialMenu<L::Kind> {
    Menu::new(label, items)
}

/// Creates a Material Design 3 menu command builder.
#[must_use]
pub fn material_menu_item<M>(label: impl IntoLabel<M>) -> MaterialMenuItemBuilder {
    Command::builder(label)
}

/// Creates a Material Design 3 submenu.
#[must_use]
pub fn material_sub_menu<M, L: IntoLabel<M>>(
    label: L,
    items: impl MenuView,
) -> MaterialMenu<L::Kind> {
    Menu::new(label, items)
}

/// Creates a Material Design 3 menu divider.
pub const fn material_menu_divider() -> Divider {
    Divider
}

/// Creates an icon-only Material Design 3 menu trigger label.
#[must_use]
pub const fn material_menu_icon_label<K: LabelKind>(label: Label<K>) -> Label<K> {
    label.icon_only()
}

#[cfg(test)]
mod tests {
    use crate::dimensions::MENU_CONTAINER_SHAPE;
    use crate::layout::menu::layout;

    #[test]
    fn material_menu_tokens_match_compose_menu_tokens() {
        let metrics = layout();

        assert_eq!(metrics.row_height, 48.0);
        assert_eq!(metrics.min_width, 112.0);
        assert_eq!(metrics.max_width, 280.0);
        assert_eq!(MENU_CONTAINER_SHAPE, 4.0);
        assert_eq!(metrics.separator_thickness, 1.0);
    }
}
