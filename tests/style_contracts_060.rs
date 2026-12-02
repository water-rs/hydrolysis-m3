//! Headless end-to-end rendering and layout tests for the `0.6.0`
//! `hydrolysis-style` contracts realized in [`hydrolysis_m3::Material3`]:
//! mixed (indeterminate) checkboxes, wheel pickers, list presentation styles,
//! and `ControlSize`-scaled steppers and text fields.

use core::num::NonZeroI32;
use core::time::Duration;

use hydrolysis_m3::Material3;
use waterui::Binding;
use waterui::Str;
use waterui::ViewExt as _;
use waterui::component::list::{List, ListStyle, row};
use waterui::component::vstack;
use waterui::form::picker::{Picker, PickerItem, PickerStyle};
use waterui::reactive::binding;
use waterui_controls::{ControlSize, Toggle, field, stepper};
use waterui_core::id::Id;
use waterui_testing::{NodeBounds, Role, ui};

fn item_id(raw: i32) -> Id {
    Id::from(NonZeroI32::new(raw).expect("non-zero picker test id"))
}

fn wheel_items() -> Vec<PickerItem<Id>> {
    vec![
        PickerItem::new(item_id(1), "Alpha".into()),
        PickerItem::new(item_id(2), "Beta".into()),
        PickerItem::new(item_id(3), "Gamma".into()),
        PickerItem::new(item_id(4), "Delta".into()),
        PickerItem::new(item_id(5), "Epsilon".into()),
    ]
}

fn checkbox_frame_bytes(checked: bool, mixed: bool) -> Vec<u8> {
    let value = binding(checked);
    let is_mixed = Binding::container(mixed);
    let mut app = ui()
        .viewport(220, 96)
        .theme(Material3::defaults())
        .mount_offscreen(move || {
            vstack((Toggle::new("Select all", &value)
                .checkbox()
                .mixed(is_mixed.clone()),))
            .padding_with(16.0)
        });
    app.pump_for(Duration::from_millis(300));
    app.snapshot().into_parts().2
}

/// Unchecked, mixed (indeterminate), and checked Material 3 checkboxes render
/// distinct visual frames, and mixed checkboxes stay interactive.
#[test]
fn mixed_checkbox_renders_distinct_dash_and_toggles() {
    let unchecked = checkbox_frame_bytes(false, false);
    let mixed = checkbox_frame_bytes(false, true);
    let checked = checkbox_frame_bytes(true, false);

    assert_ne!(
        unchecked, mixed,
        "mixed checkbox must differ visually from unchecked checkbox"
    );
    assert_ne!(
        mixed, checked,
        "mixed checkbox dash must differ visually from checked checkmark"
    );

    let value = binding(false);
    let value_for_view = value.clone();
    let is_mixed = Binding::container(true);
    let mut app = ui()
        .viewport(220, 96)
        .theme(Material3::defaults())
        .mount_offscreen(move || {
            vstack((Toggle::new("Select all", &value_for_view)
                .checkbox()
                .mixed(is_mixed.clone()),))
            .padding_with(16.0)
        });
    app.query()
        .role(Role::CHECKBOX)
        .label("Select all")
        .assert_exists();
    app.query().role(Role::CHECKBOX).label("Select all").tap();
    assert!(
        waterui::Signal::snapshot(&value),
        "tapping a mixed checkbox must still toggle its binding"
    );
}

fn wheel_picker_height(size: ControlSize) -> f32 {
    let choice = binding(item_id(2));
    let mut app = ui()
        .viewport(320, 420)
        .theme(Material3::defaults())
        .mount_offscreen(move || {
            vstack((Picker::new("Planet", wheel_items(), &choice)
                .style(PickerStyle::Wheel)
                .size(size),))
            .padding_with(16.0)
        });
    app.pump_for(Duration::from_millis(100));
    app.query()
        .role(Role::OPTION)
        .label("Beta")
        .single()
        .bounds()
        .height()
}

/// Material 3 wheel picker renders and scales drum height with `ControlSize`.
#[test]
fn wheel_picker_renders_and_scales_with_control_size() {
    let xs = wheel_picker_height(ControlSize::ExtraSmall);
    let sm = wheel_picker_height(ControlSize::Small);
    let md = wheel_picker_height(ControlSize::Medium);
    let lg = wheel_picker_height(ControlSize::Large);

    assert!(
        xs < sm && sm < md && md < lg,
        "wheel picker height must increase with ControlSize: xs={xs}, sm={sm}, md={md}, lg={lg}"
    );
}

fn first_list_row_bounds(style: ListStyle) -> NodeBounds {
    let mut app = ui()
        .viewport(360, 260)
        .theme(Material3::defaults())
        .mount_offscreen(move || List::content((row("One", "1"), row("Two", "2"))).style(style));
    app.pump_for(Duration::from_millis(100));
    app.query()
        .role(Role::LIST_ITEM)
        .label("One 1")
        .single()
        .bounds()
}

/// Material 3 list styles mount cleanly and produce distinct row geometry.
#[test]
fn list_styles_produce_distinct_geometry() {
    let plain = first_list_row_bounds(ListStyle::Plain);
    let inset = first_list_row_bounds(ListStyle::Inset);
    let grouped = first_list_row_bounds(ListStyle::Grouped);
    let inset_grouped = first_list_row_bounds(ListStyle::InsetGrouped);
    let sidebar = first_list_row_bounds(ListStyle::Sidebar);

    assert!(
        inset.x() > plain.x() && inset.width() < plain.width(),
        "inset list row should be horizontally inset: plain={plain:?} inset={inset:?}"
    );
    assert!(
        inset_grouped.x() > plain.x() && inset_grouped.width() < plain.width(),
        "inset-grouped list row should be horizontally inset: plain={plain:?} inset_grouped={inset_grouped:?}"
    );
    assert!(
        sidebar.height() < plain.height(),
        "sidebar list row should be more compact than plain: plain={plain:?} sidebar={sidebar:?}"
    );
    assert!(
        grouped.height() >= 48.0,
        "grouped list row should preserve full row height: grouped={grouped:?}"
    );
}

fn stepper_bounds_for_size(size: ControlSize) -> NodeBounds {
    let count = Binding::container(2_i32);
    let mut app = ui()
        .viewport(460, 260)
        .theme(Material3::defaults())
        .mount_offscreen(move || {
            vstack((stepper("Qty", &count).hide_label().size(size),)).padding_with(16.0)
        });
    app.pump_for(Duration::from_millis(100));
    app.query()
        .role(Role::SPIN_BUTTON)
        .label("Qty")
        .single()
        .bounds()
}

fn text_field_bounds_for_size(size: ControlSize) -> NodeBounds {
    let value = Binding::container(Str::from("hello"));
    let mut app = ui()
        .viewport(460, 260)
        .theme(Material3::defaults())
        .mount_offscreen(move || {
            vstack((field("Name", &value),))
                .control_size(size)
                .padding_with(16.0)
        });
    app.pump_for(Duration::from_millis(100));
    app.query()
        .role(Role::TEXT_INPUT)
        .label("Name")
        .single()
        .bounds()
}

/// Explicit `.size(...)` on `Stepper` and ambient `.control_size(...)` on
/// `TextField` scale laid-out bounds monotonically under Material 3.
#[test]
fn stepper_and_text_field_scale_with_control_size() {
    let st_xs = stepper_bounds_for_size(ControlSize::ExtraSmall);
    let st_sm = stepper_bounds_for_size(ControlSize::Small);
    let st_md = stepper_bounds_for_size(ControlSize::Medium);
    let st_lg = stepper_bounds_for_size(ControlSize::Large);

    assert!(
        st_xs.height() < st_sm.height()
            && st_sm.height() < st_md.height()
            && st_md.height() < st_lg.height(),
        "stepper height must increase with ControlSize: xs={st_xs:?}, sm={st_sm:?}, md={st_md:?}, lg={st_lg:?}"
    );
    assert!(
        st_xs.width() < st_sm.width()
            && st_sm.width() < st_md.width()
            && st_md.width() < st_lg.width(),
        "stepper width must increase with ControlSize: xs={st_xs:?}, sm={st_sm:?}, md={st_md:?}, lg={st_lg:?}"
    );

    let tf_xs = text_field_bounds_for_size(ControlSize::ExtraSmall);
    let tf_sm = text_field_bounds_for_size(ControlSize::Small);
    let tf_md = text_field_bounds_for_size(ControlSize::Medium);
    let tf_lg = text_field_bounds_for_size(ControlSize::Large);

    assert!(
        tf_xs.height() < tf_sm.height()
            && tf_sm.height() < tf_md.height()
            && tf_md.height() < tf_lg.height(),
        "text field height must increase with ControlSize: xs={tf_xs:?}, sm={tf_sm:?}, md={tf_md:?}, lg={tf_lg:?}"
    );
}
