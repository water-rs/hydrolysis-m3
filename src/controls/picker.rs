//! The Material 3 menu picker look: the exposed dropdown menu's field from
//! the `md.comp.filled-select.*` tokens, which are the filled text field's.
//!
//! The field is a `surface-container-highest` container rounded on top only,
//! with its active indicator along the bottom edge and the dropdown chevron
//! at the trailing end. Its hover tint is the only state layer a filled
//! field has: focus shows through the active indicator, and a press has no
//! ripple. Every part is a function of the field's interaction state, so a
//! hover or a focus records nothing. The popup the field opens is the
//! [menu look](crate::layout::menu).

use hydrolysis_style::draw::kurbo::{BezPath, Point, Rect, Stroke};
use hydrolysis_style::draw::{Draw as _, Paint};
use hydrolysis_style::theme::{
    Chrome, Custom, Driven, Inputs, Label, MenuPickerLayout, MenuPickerLook, PickerSpec,
};
#[cfg(feature = "picker")]
use hydrolysis_style::theme::{
    CornerShape, FocusIndicator, PressFeedback, StateLayer, Surface, WheelPickerLayout,
    WheelPickerLook,
};
#[cfg(feature = "picker")]
use waterui_controls::ControlSize;
use waterui_core::Environment;
use waterui_graphics::color::Color;
#[cfg(feature = "picker")]
use waterui_interaction::interaction::{InteractionState, StateValue};

#[cfg(feature = "picker")]
use crate::color::{OnSecondaryContainer, OutlineVariant, SecondaryContainer, SurfaceContainer};
use crate::color::{OnSurface, OnSurfaceVariant};
use crate::controls::button::disabled_paint;
#[cfg(feature = "picker")]
use crate::controls::button::outline;
use crate::controls::input::{self, IndicatorColors};
use crate::dimensions::{
    PICKER_CHEVRON_HALF_HEIGHT, PICKER_CHEVRON_HALF_WIDTH, PICKER_CHEVRON_STROKE_WIDTH,
    PICKER_HORIZONTAL_INSET, PICKER_INDICATOR_SPACE, PICKER_LABEL_SPACING, PICKER_MENU_MIN_WIDTH,
    PICKER_MENU_POPUP_TOP_SPACING, PICKER_MIN_HEIGHT, PICKER_VERTICAL_INSET,
};
#[cfg(feature = "picker")]
use crate::dimensions::{
    PICKER_WHEEL_HIGHLIGHT_INSET, PICKER_WHEEL_VISIBLE_ROWS, SHAPE_CORNER_MEDIUM,
    SHAPE_CORNER_SMALL, wheel_picker_size_tokens,
};
#[cfg(feature = "picker")]
use crate::semantics::focus_indicator;
#[cfg(feature = "picker")]
use crate::theme::colors::DISABLED_CONTAINER_OPACITY;
use crate::theme::colors::DISABLED_CONTENT_OPACITY;
use crate::theme::density::MaterialDensity;
#[cfg(feature = "picker")]
use crate::theme::motion::{self, HOVER_STATE_LAYER_OPACITY};
use crate::theme::typography;

/// Minimum field height a menu picker keeps under density compression.
const PICKER_DENSITY_MIN_HEIGHT: f32 = 36.0;
/// Minimum vertical inset a menu picker keeps under density compression.
const PICKER_DENSITY_MIN_VERTICAL_INSET: f32 = 2.0;
/// Minimum row height a wheel picker drum keeps under density compression.
#[cfg(feature = "picker")]
const PICKER_WHEEL_DENSITY_MIN_ROW_HEIGHT: f32 = 24.0;

/// The look of a menu picker's field in `spec`.
///
/// The selected value reads in `body-large` over `on-surface`
/// (`md.comp.filled-select.text-field.input-text.*`).
pub fn look(_spec: &PickerSpec, env: &Environment) -> MenuPickerLook {
    let density = MaterialDensity::from_env(env);
    MenuPickerLook::new(chrome(env), layout_for_density(density)).value(
        Label::new()
            .font(typography::body_large())
            .color(Color::from(OnSurface)),
    )
}

/// The Material 3 look of a wheel picker drum in `spec`.
///
/// The drum container is a `surface-container` surface on `corner-medium`
/// (12dp) with a 1dp `outline-variant` border, subtle hover state layer, and
/// M3 focus indicator; the centered selection band is a `secondary-container`
/// pill on concentric `corner-small` (8dp); row labels use Roboto typography
/// scaled by `spec.size()`.
#[cfg(feature = "picker")]
pub fn wheel(spec: &PickerSpec, env: &Environment) -> WheelPickerLook {
    let tokens = wheel_picker_size_tokens(spec.size());
    let (selected_font, unselected_font) = match spec.size() {
        ControlSize::ExtraSmall => (typography::label_medium(), typography::body_small()),
        ControlSize::Small => (typography::label_large(), typography::body_medium()),
        _ => (typography::title_medium(), typography::body_large()),
    };
    let drum_surface = Surface::new(
        CornerShape::radius(SHAPE_CORNER_MEDIUM),
        disabled_paint(
            SurfaceContainer,
            OnSurface.with_opacity(DISABLED_CONTAINER_OPACITY),
            env,
        ),
    )
    .border(outline(OutlineVariant, |_| 1.0, env));
    let drum = Chrome::new(
        drum_surface,
        StateLayer::new(OnSurface).opacities(HOVER_STATE_LAYER_OPACITY, 0.0, 0.0, 0.0),
        PressFeedback::new(),
        focus_indicator(),
        motion::chrome(),
    )
    .hit(motion::hit_region());
    let band_surface = Surface::new(
        CornerShape::radius(SHAPE_CORNER_SMALL),
        disabled_paint(
            SecondaryContainer,
            OnSurface.with_opacity(DISABLED_CONTAINER_OPACITY),
            env,
        ),
    );
    let selection_band = Chrome::new(
        band_surface,
        StateLayer::new(Color::transparent()),
        PressFeedback::new(),
        FocusIndicator::Tint,
        motion::chrome(),
    )
    .pointer_only();
    let disabled_text = Color::from(OnSurface.with_opacity(DISABLED_CONTENT_OPACITY));
    let density = MaterialDensity::from_env(env);
    let row_height = density.adjust_height(tokens.row_height, PICKER_WHEEL_DENSITY_MIN_ROW_HEIGHT);
    WheelPickerLook::new(
        drum,
        selection_band,
        WheelPickerLayout {
            min_width: tokens.min_width,
            row_height,
            visible_rows: PICKER_WHEEL_VISIBLE_ROWS,
            horizontal_inset: tokens.horizontal_inset,
            label_spacing: PICKER_LABEL_SPACING,
            highlight_inset: PICKER_WHEEL_HIGHLIGHT_INSET,
        },
    )
    .selected_label(
        Label::new().font(selected_font).color(
            StateValue::new(Color::from(OnSecondaryContainer))
                .when(InteractionState::DISABLED, disabled_text.clone()),
        ),
    )
    .unselected_label(
        Label::new().font(unselected_font).color(
            StateValue::new(Color::from(OnSurfaceVariant))
                .when(InteractionState::DISABLED, disabled_text),
        ),
    )
}

/// The measures of the field: at least 280 wide
/// (`TextFieldDefaults.MinWidth`, which `ExposedDropdownMenuBox` inherits)
/// and 56 tall, inset 16 by 8, with 18 reserved for the chevron.
const fn layout() -> MenuPickerLayout {
    MenuPickerLayout {
        min_width: PICKER_MENU_MIN_WIDTH,
        min_height: PICKER_MIN_HEIGHT,
        horizontal_inset: PICKER_HORIZONTAL_INSET,
        vertical_inset: PICKER_VERTICAL_INSET,
        label_spacing: PICKER_LABEL_SPACING,
        indicator_space: PICKER_INDICATOR_SPACE,
        popup_gap: PICKER_MENU_POPUP_TOP_SPACING,
    }
}

/// The measures of the menu picker field adjusted for `density`.
const fn layout_for_density(density: MaterialDensity) -> MenuPickerLayout {
    let mut layout = layout();
    let min_height = density.adjust_height(PICKER_MIN_HEIGHT, PICKER_DENSITY_MIN_HEIGHT);
    let applied_delta = min_height - PICKER_MIN_HEIGHT;
    layout.min_height = min_height;
    layout.vertical_inset = applied_delta
        .mul_add(0.5, PICKER_VERTICAL_INSET)
        .max(PICKER_DENSITY_MIN_VERTICAL_INSET);
    layout
}

/// The field's chrome: the filled text field's container
/// (`md.comp.filled-select.text-field.container.*` and
/// `hover.state-layer.*` repeat its values), with the active indicator and
/// the chevron.
fn chrome(env: &Environment) -> Chrome {
    input::container(env)
        .custom(active_indicator(env))
        .custom(chevron(env))
}

/// The active indicator's rect: a line along the field's bottom edge, 1 tall
/// and 2 while focused.
fn indicator_rect(inputs: &Inputs<'_, ()>) -> Rect {
    let height = f64::from(input::indicator_height(inputs.state));
    Rect::new(
        inputs.frame.x0,
        inputs.frame.y1 - height,
        inputs.frame.x1,
        inputs.frame.y1,
    )
}

/// The active indicator's paint, the filled text field's
/// (`md.comp.filled-select.text-field.*active-indicator.color` repeats it).
fn indicator_paint(env: &Environment) -> Driven<Paint> {
    Driven::follow(
        input::indicator_colors(env),
        |colors: &IndicatorColors, inputs: &Inputs<'_, ()>| {
            Paint::from(input::indicator_color(colors, inputs.state))
        },
    )
}

fn active_indicator(env: &Environment) -> Custom<(), (Driven<Rect>, Driven<Paint>)> {
    Custom::new(
        (Driven::new(indicator_rect), indicator_paint(env)),
        |recorder, _frame, (rect, paint)| recorder.fill(rect, paint),
    )
}

/// The dropdown chevron, centred in the indicator space at the trailing end.
fn chevron_path(frame: Rect) -> BezPath {
    let x = f64::from(PICKER_INDICATOR_SPACE)
        .mul_add(-0.5, frame.x1 - f64::from(PICKER_HORIZONTAL_INSET));
    let y = frame.center().y;
    let mut path = BezPath::new();
    path.move_to(Point::new(
        x - PICKER_CHEVRON_HALF_WIDTH,
        y - PICKER_CHEVRON_HALF_HEIGHT,
    ));
    path.line_to(Point::new(x, y + PICKER_CHEVRON_HALF_HEIGHT));
    path.line_to(Point::new(
        x + PICKER_CHEVRON_HALF_WIDTH,
        y - PICKER_CHEVRON_HALF_HEIGHT,
    ));
    path
}

/// The chevron: `on-surface-variant`, on-surface at 38% while disabled
/// (`md.comp.filled-select.text-field.trailing-icon.color`).
fn chevron(env: &Environment) -> Custom<(), (Driven<Paint>,)> {
    Custom::new(
        (disabled_paint(
            OnSurfaceVariant,
            OnSurface.with_opacity(DISABLED_CONTENT_OPACITY),
            env,
        ),),
        |recorder, frame, (paint,)| {
            recorder.stroke(
                chevron_path(frame),
                Stroke::new(PICKER_CHEVRON_STROKE_WIDTH),
                paint,
            );
        },
    )
}

#[cfg(test)]
mod tests {
    use super::{chevron_path, indicator_paint, indicator_rect, layout, look};
    use crate::MaterialColorScheme;
    use crate::dimensions::{
        INPUT_FILLED_ACTIVE_INDICATOR_HEIGHT, INPUT_FILLED_FOCUS_ACTIVE_INDICATOR_HEIGHT,
        PICKER_INDICATOR_SPACE,
    };
    use hydrolysis_style::Style as _;
    use hydrolysis_style::draw::Paint;
    use hydrolysis_style::draw::kurbo::{Rect, Shape as _};
    use hydrolysis_style::theme::{Inputs, PickerSpec, SpecTint};
    use waterui_controls::ControlSize;
    use waterui_core::layout::LayoutDirection;
    use waterui_core::{Environment, Signal as _};
    use waterui_interaction::interaction::InteractionState;

    const FIELD: Rect = Rect::new(0.0, 0.0, 280.0, 56.0);

    fn env() -> Environment {
        let mut env = Environment::new();
        crate::Material3::defaults().install_tokens(&mut env);
        env
    }

    fn at(state: InteractionState) -> Inputs<'static, ()> {
        Inputs::at_rest(FIELD, state, &())
    }

    /// The menu-style field is filled-TextField chrome:
    /// `ExposedDropdownMenuBox` inherits `TextFieldDefaults.MinWidth`.
    #[test]
    fn the_field_matches_the_filled_text_field_tokens() {
        let layout = layout();

        assert_eq!(layout.min_width, 280.0);
        assert_eq!(layout.min_height, 56.0);
        assert_eq!(layout.horizontal_inset, 16.0);
        assert_eq!(layout.vertical_inset, 8.0);
        assert_eq!(layout.indicator_space, 18.0);
        assert_eq!(layout.popup_gap, 4.0);
    }

    #[test]
    fn the_active_indicator_thickens_while_focused() {
        let rest = indicator_rect(&at(InteractionState::empty()));
        let focused = indicator_rect(&at(InteractionState::FOCUSED));

        assert_eq!(
            rest.height(),
            f64::from(INPUT_FILLED_ACTIVE_INDICATOR_HEIGHT)
        );
        assert_eq!(
            focused.height(),
            f64::from(INPUT_FILLED_FOCUS_ACTIVE_INDICATOR_HEIGHT)
        );
        assert_eq!(rest.y1, FIELD.y1);
        assert_eq!(focused.y1, FIELD.y1);
        assert_eq!(rest.width(), FIELD.width());
    }

    #[test]
    fn the_active_indicator_is_coloured_by_state() {
        let colors = MaterialColorScheme::baseline_light();
        let paint = indicator_paint(&env());
        let at = |state| paint.target(&at(state));
        let solid = |color: hydrolysis_style::draw::WorkingColor| Paint::from(color);

        assert_eq!(
            at(InteractionState::empty()),
            solid(colors.on_surface_variant.working())
        );
        assert_eq!(
            at(InteractionState::HOVERED),
            solid(colors.on_surface.working())
        );
        assert_eq!(
            at(InteractionState::HOVERED | InteractionState::FOCUSED),
            solid(colors.primary.working())
        );
        let Paint::Solid(disabled) = at(InteractionState::DISABLED) else {
            panic!("the active indicator paints solid colours");
        };
        assert_eq!(
            disabled.components[3],
            colors.on_surface.working().components[3] * 0.38
        );
    }

    /// The chevron sits in the space reserved at the trailing end, centred
    /// on the field's height.
    #[test]
    fn the_chevron_is_centred_in_the_indicator_space() {
        let bounds = chevron_path(FIELD).bounding_box();

        assert!((bounds.center().y - FIELD.center().y).abs() < 1e-6);
        assert!(
            (bounds.center().x - (FIELD.x1 - 16.0 - f64::from(PICKER_INDICATOR_SPACE) / 2.0)).abs()
                < 1e-6
        );
    }

    #[test]
    fn the_look_reports_its_layout() {
        let spec = PickerSpec::new(
            ControlSize::Small,
            LayoutDirection::LeftToRight,
            SpecTint::default(),
        );
        let look = look(&spec, &env());

        assert_eq!(look.layout(), layout());
        assert!(look.get_value().get_font().is_some());
        let value_color = look
            .get_value()
            .get_color()
            .expect("the value has a colour")
            .target(&Inputs::at_rest(Rect::ZERO, InteractionState::empty(), &()))
            .resolve(&env())
            .snapshot();
        assert_eq!(
            value_color,
            MaterialColorScheme::baseline_light().on_surface.working()
        );
    }

    #[cfg(feature = "picker")]
    #[test]
    fn wheel_picker_scales_layout_with_control_size() {
        use super::wheel;

        let env = env();
        let sizes = [
            ControlSize::ExtraSmall,
            ControlSize::Small,
            ControlSize::Medium,
            ControlSize::Large,
            ControlSize::ExtraLarge,
        ];
        let looks: Vec<_> = sizes
            .into_iter()
            .map(|size| {
                let spec = PickerSpec::new(size, LayoutDirection::LeftToRight, SpecTint::default());
                wheel(&spec, &env)
            })
            .collect();

        for pair in looks.windows(2) {
            assert!(pair[1].layout().row_height > pair[0].layout().row_height);
            assert!(pair[1].layout().min_width > pair[0].layout().min_width);
            assert!(pair[1].layout().horizontal_inset >= pair[0].layout().horizontal_inset);
        }
        assert_eq!(looks[2].layout().visible_rows, 5);
        assert_eq!(looks[2].layout().highlight_inset, 4.0);
    }

    #[cfg(feature = "picker")]
    #[test]
    fn wheel_picker_uses_material_chrome_and_roboto_labels() {
        use super::wheel;
        use hydrolysis_style::theme::{Corners, Fill, FocusIndicator};

        let env = env();
        let colors = MaterialColorScheme::baseline_light();
        let spec = PickerSpec::new(
            ControlSize::Medium,
            LayoutDirection::LeftToRight,
            SpecTint::default(),
        );
        let medium = wheel(&spec, &env);
        let rest = Inputs::at_rest(
            Rect::new(0.0, 0.0, 184.0, 220.0),
            InteractionState::empty(),
            &(),
        );

        let drum = medium.drum();
        assert_eq!(
            drum.surface().shape().corners().target(&rest),
            Corners::from(12.0)
        );
        let Fill::Paint(drum_fill) = drum.surface().fill() else {
            panic!("Material3 wheel drum must fill with a paint");
        };
        assert_eq!(
            drum_fill.target(&rest),
            Paint::from(colors.surface_container.working())
        );
        let drum_border = drum
            .surface()
            .get_border()
            .expect("Material3 wheel drum must carry an outline-variant border")
            .target(&rest);
        assert_eq!(drum_border.width, 1.0);
        assert_eq!(
            drum_border.paint,
            Paint::from(colors.outline_variant.working())
        );
        assert!(matches!(drum.focus(), FocusIndicator::Ring { .. }));

        let band = medium.selection_band();
        assert_eq!(
            band.surface().shape().corners().target(&rest),
            Corners::from(8.0)
        );
        let Fill::Paint(band_fill) = band.surface().fill() else {
            panic!("Material3 wheel selection band must fill with a paint");
        };
        assert_eq!(
            band_fill.target(&rest),
            Paint::from(colors.secondary_container.working())
        );

        for (label, expected_color) in [
            (
                medium.get_selected_label(),
                colors.on_secondary_container.working(),
            ),
            (
                medium.get_unselected_label(),
                colors.on_surface_variant.working(),
            ),
        ] {
            let font = label
                .get_font()
                .expect("wheel row must have Roboto font")
                .target(&rest)
                .resolve(&env)
                .snapshot();
            assert_eq!(
                font.family().map(waterui_core::Str::as_str),
                Some("Roboto, sans-serif")
            );
            let color = label
                .get_color()
                .expect("wheel row must have a colour")
                .target(&rest)
                .resolve(&env)
                .snapshot();
            assert_eq!(color, expected_color);
        }
    }
}
