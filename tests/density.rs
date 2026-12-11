//! Material Design 3 density scale integration tests: global `Material3`
//! configuration, `WidgetTheme` look metrics, and local subtree overrides.

#![allow(
    clippy::float_cmp,
    reason = "tests assert exact Material 3 widget metrics"
)]

use hydrolysis_m3::{
    Material3, MaterialColorScheme, MaterialDensity, MaterialDensityExt as _, NavigationRailLayout,
    assist_chip, docked_toolbar, filter_chip, floating_toolbar, input_chip, material_density,
    material_list, material_list_item, navigation_drawer_item, navigation_rail_item,
    outlined_segmented_button,
};
use hydrolysis_style::Style as _;
use hydrolysis_style::theme::{
    ButtonSpec, ListSpec, MenuSpec, PickerSpec, SegmentedSpec, SpecTint, TabItemLayout, TabsSpec,
    TextFieldSpec, WidgetTheme as _,
};
use waterui::component::vstack;
use waterui::{Binding, Environment, Str, ViewExt as _};
use waterui_controls::button::ButtonStyle;
use waterui_controls::list::ListStyle;
use waterui_controls::{ControlSize, button, field, label};
use waterui_core::layout::LayoutDirection;
use waterui_navigation::tab::TabStyle;
use waterui_testing::{Role, UiBuilder};

fn assert_close(actual: f64, expected: f64, epsilon: f64, context: &str) {
    let delta = (actual - expected).abs();
    assert!(
        delta <= epsilon,
        "{context}: expected {expected:.2}, got {actual:.2}, delta={delta:.2}"
    );
}

#[test]
fn material3_with_density_propagates_through_clone_and_install_tokens() {
    assert_eq!(Material3::defaults().density(), MaterialDensity::Default);
    assert_eq!(Material3::dark().density(), MaterialDensity::Default);

    let dynamic = Material3::defaults().with_density(MaterialDensity::Compact);
    assert_eq!(dynamic.density(), MaterialDensity::Compact);
    let dynamic_clone = dynamic.clone();
    assert_eq!(dynamic_clone.density(), MaterialDensity::Compact);

    let mut dynamic_env = Environment::new();
    dynamic.install_tokens(&mut dynamic_env);
    assert_eq!(
        MaterialDensity::from_env(&dynamic_env),
        MaterialDensity::Compact
    );
    let mut dynamic_clone_env = Environment::new();
    dynamic_clone.install_tokens(&mut dynamic_clone_env);
    assert_eq!(
        MaterialDensity::from_env(&dynamic_clone_env),
        MaterialDensity::Compact
    );

    let static_theme = Material3::with_colors(MaterialColorScheme::baseline_dark())
        .with_density(MaterialDensity::Dense);
    assert_eq!(static_theme.density(), MaterialDensity::Dense);
    let static_clone = static_theme.clone();
    assert_eq!(static_clone.density(), MaterialDensity::Dense);

    let mut static_env = Environment::new();
    static_theme.install_tokens(&mut static_env);
    assert_eq!(
        MaterialDensity::from_env(&static_env),
        MaterialDensity::Dense
    );
    let mut static_clone_env = Environment::new();
    static_clone.install_tokens(&mut static_clone_env);
    assert_eq!(
        MaterialDensity::from_env(&static_clone_env),
        MaterialDensity::Dense
    );
}

const ALL_DENSITIES: [MaterialDensity; 4] = [
    MaterialDensity::Default,
    MaterialDensity::Comfortable,
    MaterialDensity::Compact,
    MaterialDensity::Dense,
];

fn density_drop(index: usize) -> (f32, f64) {
    let step_drop = 4.0 * f32::from(u8::try_from(index).expect("4 density variants fit in u8"));
    (step_drop, f64::from(step_drop))
}

#[test]
fn widget_theme_controls_follow_installed_density_and_preserve_default_baseline() {
    for (index, density) in ALL_DENSITIES.into_iter().enumerate() {
        let theme = Material3::defaults().with_density(density);
        let mut env = Environment::new();
        theme.install_tokens(&mut env);
        let (step_drop, step_drop_f64) = density_drop(index);

        // Text button (Small baseline 40dp, ExtraSmall baseline 32dp floored at 24dp).
        let small_button = theme.button(
            &ButtonSpec::new(
                ButtonStyle::Automatic,
                ControlSize::Small,
                false,
                LayoutDirection::LeftToRight,
                SpecTint::default(),
            ),
            &env,
        );
        assert_eq!(small_button.get_minimum_size().height, 40.0 - step_drop_f64);

        let xsmall_button = theme.button(
            &ButtonSpec::new(
                ButtonStyle::Automatic,
                ControlSize::ExtraSmall,
                false,
                LayoutDirection::LeftToRight,
                SpecTint::default(),
            ),
            &env,
        );
        assert_eq!(
            xsmall_button.get_minimum_size().height,
            (32.0 - step_drop_f64).max(24.0)
        );

        // Icon-only button (Small baseline 48dp container, 40dp state layer).
        let icon_btn = theme.button(
            &ButtonSpec::new(
                ButtonStyle::Automatic,
                ControlSize::Small,
                true,
                LayoutDirection::LeftToRight,
                SpecTint::default(),
            ),
            &env,
        );
        assert_eq!(icon_btn.get_minimum_size().height, 48.0 - step_drop_f64);

        // Text field (Small baseline 56dp, ExtraSmall baseline 44dp floored at 36dp).
        let small_field = theme.text_field(
            &TextFieldSpec::new(LayoutDirection::LeftToRight, SpecTint::default()),
            &env,
        );
        assert_eq!(small_field.metrics().min_height(), 56.0 - step_drop);
        assert_eq!(
            small_field.metrics().vertical_inset(),
            step_drop.mul_add(-0.5, 8.0).max(2.0)
        );

        let xsmall_field = theme.text_field(
            &TextFieldSpec::new(LayoutDirection::LeftToRight, SpecTint::default())
                .with_size(ControlSize::ExtraSmall),
            &env,
        );
        assert_eq!(
            xsmall_field.metrics().min_height(),
            (44.0 - step_drop).max(36.0)
        );

        // Menu picker & wheel picker.
        let picker_spec = PickerSpec::new(
            ControlSize::Medium,
            LayoutDirection::LeftToRight,
            SpecTint::default(),
        );
        let menu_picker = theme.menu_picker(&picker_spec, &env);
        assert_eq!(
            menu_picker.layout().min_height,
            (56.0 - step_drop).max(36.0)
        );
        let wheel_picker = theme.wheel_picker(&picker_spec, &env);
        assert_eq!(
            wheel_picker.layout().row_height,
            (44.0 - step_drop).max(24.0)
        );

        // Segmented picker (baseline 40dp, floor 24dp).
        let segmented = theme.segmented_picker(
            &SegmentedSpec::new(
                ControlSize::Small,
                3,
                LayoutDirection::LeftToRight,
                SpecTint::default(),
            ),
            &env,
        );
        assert_eq!(segmented.layout().row_height, (40.0 - step_drop).max(24.0));
    }
}

#[test]
fn widget_theme_collections_and_navigation_follow_installed_density() {
    for (index, density) in ALL_DENSITIES.into_iter().enumerate() {
        let theme = Material3::defaults().with_density(density);
        let mut env = Environment::new();
        theme.install_tokens(&mut env);
        let (step_drop, _) = density_drop(index);

        // List (Plain baseline 56dp row, 48dp header, 40dp footer; Sidebar baseline 48dp row).
        let plain_list = theme.list(&ListSpec::new(LayoutDirection::LeftToRight), &env);
        assert_eq!(plain_list.metrics().one_line_row_height(), 56.0 - step_drop);
        assert_eq!(
            plain_list.metrics().vertical_inset(),
            step_drop.mul_add(-0.5, 10.0).max(2.0)
        );
        assert_eq!(
            plain_list.metrics().section_header_height(),
            (48.0 - step_drop).max(32.0)
        );
        assert_eq!(
            plain_list.metrics().section_footer_height(),
            (40.0 - step_drop).max(32.0)
        );

        let sidebar_list = theme.list(
            &ListSpec::new(LayoutDirection::LeftToRight).with_style(ListStyle::Sidebar),
            &env,
        );
        let expected_sidebar_row = (48.0 - step_drop).max(32.0);
        assert_eq!(
            sidebar_list.metrics().one_line_row_height(),
            expected_sidebar_row
        );
        let sidebar_style = sidebar_list
            .get_style_metrics()
            .expect("sidebar list provides style metrics");
        assert_eq!(
            sidebar_style.default_min_row_height,
            Some(expected_sidebar_row)
        );
        assert_eq!(sidebar_style.corner_radius, expected_sidebar_row * 0.5);

        // Menu (baseline 48dp row height, floor 32dp).
        let menu_look = theme.menu(&MenuSpec::new(LayoutDirection::LeftToRight), &env);
        assert_eq!(menu_look.layout().row_height, (48.0 - step_drop).max(32.0));

        // Tabs (vertical baseline 48dp, horizontal baseline 64dp, floor 32dp).
        let tabs_look = theme.tabs(&TabsSpec::new(TabStyle::TabBar), &env);
        assert_eq!(
            tabs_look.metrics(TabItemLayout::Vertical).bar_height,
            (48.0 - step_drop).max(32.0)
        );
        assert_eq!(
            tabs_look.metrics(TabItemLayout::Horizontal).bar_height,
            (64.0 - step_drop).max(32.0)
        );

        // Table (header 56dp, row 52dp, floor 32dp).
        let table_look = theme.table(&env);
        assert_eq!(
            table_look.metrics().header_height(),
            (56.0 - step_drop).max(32.0)
        );
        assert_eq!(
            table_look.metrics().row_height(),
            (52.0 - step_drop).max(32.0)
        );
    }
}

#[waterui::test(theme = Material3::defaults(), viewport = (420, 720))]
fn default_density_preserves_exact_baseline_rendered_heights(ui: UiBuilder) {
    let field_value = Binding::container(Str::from(""));
    let filter_selected = Binding::container(false);
    let drawer_selected = Binding::container(true);
    let rail_selected = Binding::container(true);
    let seg_selected = Binding::container(false);

    let mut app = ui.mount_offscreen(move || {
        vstack((
            button("Save").action(|| {}),
            button(label("Search").icon(()).icon_only()).action(|| {}),
            field("Email", &field_value),
            assist_chip("Assist"),
            filter_chip("Filter", &filter_selected),
            input_chip("Tag"),
            docked_toolbar((button("Cut").action(|| {}), button("Copy").action(|| {})))
                .a11y_label("Docked Toolbar"),
            floating_toolbar((button("Undo").action(|| {}), button("Redo").action(|| {})))
                .a11y_label("Floating Toolbar"),
            navigation_drawer_item("Inbox", (), &drawer_selected),
            navigation_rail_item("Home", (), &rail_selected),
            outlined_segmented_button("Day", &seg_selected),
        ))
        .spacing(8.0)
        .padding_with(12.0)
    });

    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Save")
                .single()
                .bounds()
                .height(),
        ),
        40.0,
        0.5,
        "default text button height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Search")
                .single()
                .bounds()
                .height(),
        ),
        48.0,
        0.5,
        "default icon button height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::TEXT_INPUT)
                .label("Email")
                .single()
                .bounds()
                .height(),
        ),
        56.0,
        0.5,
        "default text field height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Assist")
                .single()
                .bounds()
                .height(),
        ),
        32.0,
        0.5,
        "default assist chip height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Filter")
                .single()
                .bounds()
                .height(),
        ),
        32.0,
        0.5,
        "default filter chip height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::GROUP)
                .label("Docked Toolbar")
                .single()
                .bounds()
                .height(),
        ),
        64.0,
        0.5,
        "default docked toolbar height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::GROUP)
                .label("Floating Toolbar")
                .single()
                .bounds()
                .height(),
        ),
        // 64dp bar + 16dp external padding on top and bottom = 96dp.
        96.0,
        0.5,
        "default floating toolbar outer height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Inbox")
                .single()
                .bounds()
                .height(),
        ),
        56.0,
        0.5,
        "default navigation drawer item height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::TAB)
                .label("Home")
                .single()
                .bounds()
                .height(),
        ),
        56.0,
        0.5,
        "default collapsed navigation rail item height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Day")
                .single()
                .bounds()
                .height(),
        ),
        40.0,
        0.5,
        "default segmented button height",
    );
}

#[waterui::test(
    theme = Material3::defaults().with_density(MaterialDensity::Compact),
    viewport = (420, 720)
)]
fn global_compact_density_tightens_rendered_controls_by_8dp(ui: UiBuilder) {
    let field_value = Binding::container(Str::from(""));
    let filter_selected = Binding::container(false);
    let drawer_selected = Binding::container(true);
    let rail_collapsed_selected = Binding::container(true);
    let rail_expanded_selected = Binding::container(false);
    let seg_selected = Binding::container(false);

    let mut app = ui.mount_offscreen(move || {
        vstack((
            button("Save").action(|| {}),
            button(label("Search").icon(()).icon_only()).action(|| {}),
            field("Email", &field_value),
            assist_chip("Assist"),
            filter_chip("Filter", &filter_selected),
            docked_toolbar((button("Cut").action(|| {}), button("Copy").action(|| {})))
                .a11y_label("Docked Toolbar"),
            floating_toolbar((button("Undo").action(|| {}), button("Redo").action(|| {})))
                .a11y_label("Floating Toolbar"),
            navigation_drawer_item("Inbox", (), &drawer_selected),
            navigation_rail_item("Home", (), &rail_collapsed_selected),
            navigation_rail_item("Files", (), &rail_expanded_selected)
                .layout(NavigationRailLayout::Expanded),
            outlined_segmented_button("Day", &seg_selected),
        ))
        .spacing(8.0)
        .padding_with(12.0)
    });

    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Save")
                .single()
                .bounds()
                .height(),
        ),
        32.0,
        0.5,
        "compact text button height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Search")
                .single()
                .bounds()
                .height(),
        ),
        40.0,
        0.5,
        "compact icon button height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::TEXT_INPUT)
                .label("Email")
                .single()
                .bounds()
                .height(),
        ),
        48.0,
        0.5,
        "compact text field height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Assist")
                .single()
                .bounds()
                .height(),
        ),
        24.0,
        0.5,
        "compact assist chip height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Filter")
                .single()
                .bounds()
                .height(),
        ),
        24.0,
        0.5,
        "compact filter chip height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::GROUP)
                .label("Docked Toolbar")
                .single()
                .bounds()
                .height(),
        ),
        56.0,
        0.5,
        "compact docked toolbar height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::GROUP)
                .label("Floating Toolbar")
                .single()
                .bounds()
                .height(),
        ),
        // 56dp bar + 16dp external padding on top and bottom = 88dp.
        88.0,
        0.5,
        "compact floating toolbar outer height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Inbox")
                .single()
                .bounds()
                .height(),
        ),
        48.0,
        0.5,
        "compact navigation drawer item height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::TAB)
                .label("Home")
                .single()
                .bounds()
                .height(),
        ),
        48.0,
        0.5,
        "compact collapsed navigation rail item height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::TAB)
                .label("Files")
                .single()
                .bounds()
                .height(),
        ),
        56.0,
        0.5,
        "compact expanded navigation rail item height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Day")
                .single()
                .bounds()
                .height(),
        ),
        32.0,
        0.5,
        "compact segmented button height",
    );
}

#[waterui::test(theme = Material3::defaults(), viewport = (420, 640))]
fn subtree_density_override_affects_only_its_descendants(ui: UiBuilder) {
    let default_drawer = Binding::container(false);
    let dense_drawer = Binding::container(false);
    let comfortable_drawer = Binding::container(false);

    let mut app = ui.mount_offscreen(move || {
        vstack((
            // Unmodified sibling before overrides: stays at Default.
            button("Default Before").action(|| {}),
            assist_chip("Chip Default"),
            navigation_drawer_item("Drawer Default", (), &default_drawer),
            // Extension-trait subtree override to Dense (-12dp).
            vstack((
                button("Dense Button").action(|| {}),
                assist_chip("Chip Dense"),
                navigation_drawer_item("Drawer Dense", (), &dense_drawer),
            ))
            .spacing(4.0)
            .material_density(MaterialDensity::Dense),
            // Free-function subtree override to Comfortable (-4dp).
            material_density(
                MaterialDensity::Comfortable,
                vstack((
                    button("Comfortable Button").action(|| {}),
                    assist_chip("Chip Comfortable"),
                    navigation_drawer_item("Drawer Comfortable", (), &comfortable_drawer),
                ))
                .spacing(4.0),
            ),
            // Unmodified sibling after overrides: still at Default.
            button("Default After").action(|| {}),
        ))
        .spacing(6.0)
        .padding_with(12.0)
    });

    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Default Before")
                .single()
                .bounds()
                .height(),
        ),
        40.0,
        0.5,
        "default sibling before overrides",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Chip Default")
                .single()
                .bounds()
                .height(),
        ),
        32.0,
        0.5,
        "default chip height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Drawer Default")
                .single()
                .bounds()
                .height(),
        ),
        56.0,
        0.5,
        "default drawer item height",
    );

    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Dense Button")
                .single()
                .bounds()
                .height(),
        ),
        28.0,
        0.5,
        "dense subtree button height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Chip Dense")
                .single()
                .bounds()
                .height(),
        ),
        24.0,
        0.5,
        "dense subtree chip floored at 24dp",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Drawer Dense")
                .single()
                .bounds()
                .height(),
        ),
        44.0,
        0.5,
        "dense subtree drawer item height",
    );

    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Comfortable Button")
                .single()
                .bounds()
                .height(),
        ),
        36.0,
        0.5,
        "comfortable subtree button height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Chip Comfortable")
                .single()
                .bounds()
                .height(),
        ),
        28.0,
        0.5,
        "comfortable subtree chip height",
    );
    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Drawer Comfortable")
                .single()
                .bounds()
                .height(),
        ),
        52.0,
        0.5,
        "comfortable subtree drawer item height",
    );

    assert_close(
        f64::from(
            app.query()
                .role(Role::BUTTON)
                .label("Default After")
                .single()
                .bounds()
                .height(),
        ),
        40.0,
        0.5,
        "default sibling after overrides stays unaffected",
    );
}

#[waterui::test(
    theme = Material3::defaults().with_density(MaterialDensity::Compact),
    viewport = (360, 480)
)]
fn material_list_items_follow_density_and_do_not_clamp_taller_content(ui: UiBuilder) {
    let mut app = ui.mount_offscreen(move || {
        material_list((
            material_list_item("One line").action(|| {}),
            material_list_item("Two line")
                .supporting_text("Supporting detail")
                .action(|| {}),
            material_list_item("Tall row")
                .supporting_text(
                    "First line of long supporting copy\nSecond line of copy\nThird line of copy\nFourth line of copy",
                )
                .action(|| {}),
        ))
    });

    let rows = app.query().role(Role::LIST_ITEM).all();
    let mut row_bounds: Vec<_> = rows.iter().map(|row| row.bounds()).collect();
    assert_eq!(
        row_bounds.len(),
        3,
        "material_list must expose three ListItem rows"
    );
    row_bounds.sort_by(|a, b| a.y().total_cmp(&b.y()));
    let one_line = row_bounds[0];
    let two_line = row_bounds[1];
    let tall_row = row_bounds[2];

    assert_close(
        f64::from(one_line.height()),
        48.0,
        0.5,
        "compact one-line MaterialListItem height",
    );
    assert_close(
        f64::from(two_line.height()),
        64.0,
        0.5,
        "compact two-line MaterialListItem height",
    );
    assert!(
        f64::from(tall_row.height()) > f64::from(two_line.height()),
        "taller multi-line content ({tall_row:?}) must expand beyond two-line min_height ({two_line:?})"
    );
}
