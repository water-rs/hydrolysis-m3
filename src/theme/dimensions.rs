use waterui_core::contract_violation;

#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
use super::typography::BODY_SMALL_LINE_HEIGHT;

/// `ShapeTokens.CornerSmall`.
pub const SHAPE_CORNER_SMALL: f32 = 8.0;
/// `ShapeTokens.CornerMedium`.
pub const SHAPE_CORNER_MEDIUM: f32 = 12.0;
/// `ShapeTokens.CornerLarge`.
pub const SHAPE_CORNER_LARGE: f32 = 16.0;
/// `ShapeTokens.CornerExtraLarge`.
pub const SHAPE_CORNER_EXTRA_LARGE: f32 = 28.0;

/// The Material 3 Expressive button size scale.
///
/// Each entry is one of Compose's `Button*Tokens` objects. Height, padding,
/// icon size and corner shape all change together, which is why a size is a
/// token set rather than a height the caller picks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonSizeTokens {
    /// `ContainerHeight`.
    pub container_height: f64,
    /// `LeadingSpace` / `TrailingSpace`.
    pub horizontal_space: f32,
    /// `IconSize`.
    pub icon_size: f64,
    /// `IconLabelSpace`.
    pub icon_label_space: f64,
    /// `ContainerShapeSquare`, the radius a square-shaped button uses.
    pub square_corner_radius: f32,
    /// `PressedContainerShape`, which the container morphs to under a press.
    pub pressed_corner_radius: f32,
    /// `OutlinedOutlineWidth`.
    pub outline_width: f32,
}

/// `ButtonXSmallTokens`.
pub const BUTTON_EXTRA_SMALL: ButtonSizeTokens = ButtonSizeTokens {
    container_height: 32.0,
    horizontal_space: 12.0, // md.comp.button.xsmall.leading-space / trailing-space
    icon_size: 20.0,
    icon_label_space: 8.0,
    square_corner_radius: SHAPE_CORNER_MEDIUM,
    pressed_corner_radius: SHAPE_CORNER_SMALL,
    outline_width: 1.0,
};

/// `ButtonSmallTokens`, the default size.
pub const BUTTON_SMALL: ButtonSizeTokens = ButtonSizeTokens {
    container_height: 40.0,
    horizontal_space: 16.0, // md.comp.button.small.leading-space / trailing-space
    icon_size: 20.0,
    icon_label_space: 8.0,
    square_corner_radius: SHAPE_CORNER_MEDIUM,
    pressed_corner_radius: SHAPE_CORNER_SMALL,
    outline_width: 1.0,
};

/// `ButtonMediumTokens`.
pub const BUTTON_MEDIUM: ButtonSizeTokens = ButtonSizeTokens {
    container_height: 56.0,
    horizontal_space: 24.0,
    icon_size: 24.0,
    icon_label_space: 8.0,
    square_corner_radius: SHAPE_CORNER_LARGE,
    pressed_corner_radius: SHAPE_CORNER_MEDIUM,
    outline_width: 1.0,
};

/// `ButtonLargeTokens`.
pub const BUTTON_LARGE: ButtonSizeTokens = ButtonSizeTokens {
    container_height: 96.0,
    horizontal_space: 48.0,
    icon_size: 32.0,
    icon_label_space: 12.0,
    square_corner_radius: SHAPE_CORNER_EXTRA_LARGE,
    pressed_corner_radius: SHAPE_CORNER_LARGE,
    outline_width: 2.0,
};

/// `ButtonXLargeTokens`.
pub const BUTTON_EXTRA_LARGE: ButtonSizeTokens = ButtonSizeTokens {
    container_height: 136.0,
    horizontal_space: 64.0,
    icon_size: 40.0,
    icon_label_space: 16.0,
    square_corner_radius: SHAPE_CORNER_EXTRA_LARGE,
    pressed_corner_radius: SHAPE_CORNER_LARGE,
    outline_width: 3.0, // md.comp.button.xlarge.outlined.outline-width
};

/// The token set for `size`. A `ControlSize` this theme does not implement is
/// a contract violation; a release build uses the medium set.
#[must_use]
pub fn button_size_tokens(size: waterui_controls::ControlSize) -> ButtonSizeTokens {
    use waterui_controls::ControlSize;
    match size {
        ControlSize::ExtraSmall => BUTTON_EXTRA_SMALL,
        ControlSize::Small => BUTTON_SMALL,
        ControlSize::Medium => BUTTON_MEDIUM,
        ControlSize::Large => BUTTON_LARGE,
        ControlSize::ExtraLarge => BUTTON_EXTRA_LARGE,
        _ => {
            contract_violation!(
                "hydrolysis-m3 does not implement ControlSize {size:?} for a button; using the medium token set"
            );
            BUTTON_MEDIUM
        }
    }
}

/// `minimumInteractiveComponentSize`: the 48dp touch target every
/// interactive Material component keeps, whatever its visual size.
pub const MINIMUM_TOUCH_TARGET: f64 = 48.0;

/// `ButtonDefaults.MinWidth`.
pub const BUTTON_MIN_WIDTH: f64 = 58.0;
/// `ButtonDefaults.ContentPadding` vertical.
pub const BUTTON_TEXT_VERTICAL_PADDING: f32 = 8.0;
pub const BUTTON_LINK_UNDERLINE_BOTTOM_INSET: f64 = 2.0;
pub const BUTTON_LINK_UNDERLINE_THICKNESS: f64 = 1.0;
/// `ButtonDefaults.TextButtonContentPadding` horizontal.
pub const BUTTON_LINK_HORIZONTAL_PADDING: f32 = 12.0;
/// `ButtonDefaults.TextButtonContentPadding` vertical.
pub const BUTTON_LINK_VERTICAL_PADDING: f32 = 8.0;

#[cfg(feature = "toggle")]
pub const TOGGLE_SWITCH_WIDTH: f32 = 52.0;
#[cfg(feature = "toggle")]
pub const TOGGLE_SWITCH_HEIGHT: f32 = 32.0;
#[cfg(feature = "toggle")]
pub const TOGGLE_SWITCH_OUTLINE_WIDTH: f64 = 2.0;
#[cfg(feature = "toggle")]
pub const TOGGLE_SWITCH_UNSELECTED_HANDLE_SIZE: f64 = 16.0;
#[cfg(feature = "toggle")]
pub const TOGGLE_SWITCH_SELECTED_HANDLE_SIZE: f32 = 24.0;
#[cfg(feature = "toggle")]
pub const TOGGLE_SWITCH_PRESSED_HANDLE_SIZE: f64 = 28.0;
/// Compose's `ThumbPadding`: `(TrackHeight - SelectedHandleWidth) / 2`.
///
/// Both rest positions come from this one value. Compose lays the thumb out in
/// a slot the size of the *selected* handle at either end, and centres the
/// smaller unselected handle inside that slot, so the thumb never shifts when
/// it changes size.
#[cfg(feature = "toggle")]
pub const TOGGLE_SWITCH_THUMB_PADDING: f32 =
    (TOGGLE_SWITCH_HEIGHT - TOGGLE_SWITCH_SELECTED_HANDLE_SIZE) / 2.0;
/// Size of the thumb icon (the Material switch `checked-icon` font size).
#[cfg(feature = "toggle")]
pub const TOGGLE_SWITCH_ICON_SIZE: f64 = 16.0;
/// Initial scale of the thumb icon while it transitions in/out (the M3 reference
/// `transform: scale(0.92)`).
#[cfg(feature = "toggle")]
pub const TOGGLE_SWITCH_ICON_SCALE_START: f64 = 0.92;
#[cfg(feature = "toggle")]
pub const TOGGLE_LABEL_SPACING: f32 = 8.0;
#[cfg(feature = "toggle")]
pub const TOGGLE_CHECKBOX_SIZE: f64 = 18.0;
#[cfg(feature = "toggle")]
pub const TOGGLE_CHECKBOX_CONTAINER_SHAPE: f64 = 2.0;
#[cfg(feature = "toggle")]
pub const TOGGLE_CHECKBOX_OUTLINE_WIDTH: f64 = 2.0;
#[cfg(feature = "toggle")]
pub const TOGGLE_CHECKBOX_SELECTED_SCALE_START: f64 = 0.6;
/// Horizontal inset of the indeterminate checkbox dash as a fraction of the
/// 18dp box width: on Material's 24dp icon grid (`indeterminate_check_box`),
/// the 18dp box spans 3..21 and the 10dp bar spans 7..17, leaving 4dp on each
/// side (`4 / 18 = 2 / 9`).
#[cfg(feature = "toggle")]
pub const TOGGLE_CHECKBOX_INDETERMINATE_INSET_FRACTION: f64 = 4.0 / 18.0;

#[cfg(feature = "stepper")]
pub const STEPPER_BUTTON_SIZE: f64 = 40.0;
#[cfg(feature = "stepper")]
pub const STEPPER_BUTTON_SPACING: f32 = 2.0;
#[cfg(feature = "stepper")]
pub const STEPPER_LABEL_SPACING: f32 = 8.0;
#[cfg(feature = "stepper")]
pub const STEPPER_ICON_SIZE: f64 = 24.0;
#[cfg(feature = "stepper")]
pub const STEPPER_INNER_CORNER_RADIUS: f64 = 8.0;
#[cfg(feature = "stepper")]
pub const STEPPER_PRESSED_INNER_CORNER_RADIUS: f64 = 4.0;

/// The Material 3 Expressive connected-button-group size scale used by the
/// stepper (`ConnectedButtonGroup*Tokens`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg(feature = "stepper")]
pub struct StepperSizeTokens {
    /// Width and height of each square stepper end.
    pub button_size: f64,
    /// Size of the `remove` / `add` icon inside each end.
    pub icon_size: f64,
    /// Seam gap between the decrement and increment ends.
    pub spacing: f32,
    /// Gap between the label and the stepper pair.
    pub label_spacing: f32,
    /// Resting radius of the seam-facing inner corners.
    pub inner_corner_radius: f64,
    /// Tightened radius of the seam-facing inner corners while pressed.
    pub pressed_inner_corner_radius: f64,
}

#[cfg(feature = "stepper")]
pub const STEPPER_EXTRA_SMALL: StepperSizeTokens = StepperSizeTokens {
    button_size: 32.0,
    icon_size: 20.0,
    spacing: STEPPER_BUTTON_SPACING,
    label_spacing: STEPPER_LABEL_SPACING,
    inner_corner_radius: 4.0,
    pressed_inner_corner_radius: 2.0,
};

#[cfg(feature = "stepper")]
pub const STEPPER_SMALL: StepperSizeTokens = StepperSizeTokens {
    button_size: STEPPER_BUTTON_SIZE,
    icon_size: STEPPER_ICON_SIZE,
    spacing: STEPPER_BUTTON_SPACING,
    label_spacing: STEPPER_LABEL_SPACING,
    inner_corner_radius: STEPPER_INNER_CORNER_RADIUS,
    pressed_inner_corner_radius: STEPPER_PRESSED_INNER_CORNER_RADIUS,
};

#[cfg(feature = "stepper")]
pub const STEPPER_MEDIUM: StepperSizeTokens = StepperSizeTokens {
    button_size: 56.0,
    icon_size: 24.0,
    spacing: STEPPER_BUTTON_SPACING,
    label_spacing: 10.0,
    inner_corner_radius: 8.0,
    pressed_inner_corner_radius: 4.0,
};

#[cfg(feature = "stepper")]
pub const STEPPER_LARGE: StepperSizeTokens = StepperSizeTokens {
    button_size: 96.0,
    icon_size: 32.0,
    spacing: STEPPER_BUTTON_SPACING,
    label_spacing: 12.0,
    inner_corner_radius: 16.0,
    pressed_inner_corner_radius: 12.0,
};

#[cfg(feature = "stepper")]
pub const STEPPER_EXTRA_LARGE: StepperSizeTokens = StepperSizeTokens {
    button_size: 136.0,
    icon_size: 40.0,
    spacing: STEPPER_BUTTON_SPACING,
    label_spacing: 16.0,
    inner_corner_radius: 20.0,
    pressed_inner_corner_radius: 16.0,
};

/// The stepper token set for `size`. A `ControlSize` this theme does not
/// implement is a contract violation; a release build uses the medium set.
#[must_use]
#[cfg(feature = "stepper")]
pub fn stepper_size_tokens(size: waterui_controls::ControlSize) -> StepperSizeTokens {
    use waterui_controls::ControlSize;
    match size {
        ControlSize::ExtraSmall => STEPPER_EXTRA_SMALL,
        ControlSize::Small => STEPPER_SMALL,
        ControlSize::Medium => STEPPER_MEDIUM,
        ControlSize::Large => STEPPER_LARGE,
        ControlSize::ExtraLarge => STEPPER_EXTRA_LARGE,
        _ => {
            contract_violation!(
                "hydrolysis-m3 does not implement ControlSize {size:?} for a stepper; using the medium token set"
            );
            STEPPER_MEDIUM
        }
    }
}

/// The floating label's line box: Material sets the floated label in Body
/// Small, so the field reserves exactly that role's line height.
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_LABEL_HEIGHT: f32 = BODY_SMALL_LINE_HEIGHT;
/// `TextFieldDefaults.MinWidth` — 280dp for both filled and outlined fields.
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_FIELD_MIN_WIDTH: f32 = 280.0;
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_FIELD_MIN_HEIGHT: f32 = 56.0;
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_FIELD_HORIZONTAL_INSET: f32 = 16.0;
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_FIELD_VERTICAL_INSET: f32 = 8.0;
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker",
    feature = "picker"
))]
pub const INPUT_FILLED_CONTAINER_TOP_RADIUS: f64 = 4.0;
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker",
    feature = "picker"
))]
pub const INPUT_FILLED_ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker",
    feature = "picker"
))]
pub const INPUT_FILLED_FOCUS_ACTIVE_INDICATOR_HEIGHT: f32 = 2.0;
/// The populated label over the resting one: `body-small` is 12sp where
/// `body-large` is 16sp (`md.comp.filled-text-field.{label-text-populated,
/// label-text}.size`).
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_LABEL_FLOAT_SCALE: f64 = 12.0 / 16.0;
/// How far below the container's top edge the floated label's box starts:
/// the field's 8dp top padding above the 16dp `body-small` label line.
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_LABEL_FLOAT_TOP: f32 = INPUT_FIELD_VERTICAL_INSET;

/// The size-scaled layout tokens for Material 3 filled text fields.
///
/// `Small` is the baseline Material 3 filled text field (56dp tall, 280dp
/// wide, 16×8dp inset, `body-large` resting label floating to `body-small`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub struct InputFieldSizeTokens {
    /// Line box reserved above the input text for the floated label.
    pub label_height: f32,
    /// Minimum field width.
    pub min_width: f32,
    /// Minimum field height.
    pub min_height: f32,
    /// Horizontal content inset.
    pub horizontal_inset: f32,
    /// Vertical content inset.
    pub vertical_inset: f32,
    /// Distance from the container's top edge to the floated label band.
    pub label_float_top: f32,
    /// Scale applied to the resting label when floated.
    pub label_float_scale: f64,
}

#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_FIELD_EXTRA_SMALL: InputFieldSizeTokens = InputFieldSizeTokens {
    label_height: 14.0,
    min_width: 200.0,
    min_height: 44.0,
    horizontal_inset: 12.0,
    vertical_inset: 4.0,
    label_float_top: 4.0,
    // `label-small` (11sp) over `body-medium` (14sp).
    label_float_scale: 11.0 / 14.0,
};

#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_FIELD_SMALL: InputFieldSizeTokens = InputFieldSizeTokens {
    label_height: INPUT_LABEL_HEIGHT,
    min_width: INPUT_FIELD_MIN_WIDTH,
    min_height: INPUT_FIELD_MIN_HEIGHT,
    horizontal_inset: INPUT_FIELD_HORIZONTAL_INSET,
    vertical_inset: INPUT_FIELD_VERTICAL_INSET,
    label_float_top: INPUT_LABEL_FLOAT_TOP,
    label_float_scale: INPUT_LABEL_FLOAT_SCALE,
};

#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_FIELD_MEDIUM: InputFieldSizeTokens = InputFieldSizeTokens {
    label_height: 18.0,
    min_width: 320.0,
    min_height: 64.0,
    horizontal_inset: 20.0,
    vertical_inset: 10.0,
    label_float_top: 10.0,
    label_float_scale: INPUT_LABEL_FLOAT_SCALE,
};

#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_FIELD_LARGE: InputFieldSizeTokens = InputFieldSizeTokens {
    label_height: 20.0,
    min_width: 360.0,
    min_height: 76.0,
    horizontal_inset: 24.0,
    vertical_inset: 12.0,
    label_float_top: 12.0,
    // `body-medium` (14sp) over `title-large` (22sp).
    label_float_scale: 14.0 / 22.0,
};

#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_FIELD_EXTRA_LARGE: InputFieldSizeTokens = InputFieldSizeTokens {
    label_height: 22.0,
    min_width: 400.0,
    min_height: 88.0,
    horizontal_inset: 28.0,
    vertical_inset: 14.0,
    label_float_top: 14.0,
    // `body-large` (16sp) over `headline-small` (24sp).
    label_float_scale: 16.0 / 24.0,
};

/// The filled text field token set for `size`. A `ControlSize` this theme does
/// not implement is a contract violation; a release build uses the medium set.
#[must_use]
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub fn input_field_size_tokens(size: waterui_controls::ControlSize) -> InputFieldSizeTokens {
    use waterui_controls::ControlSize;
    match size {
        ControlSize::ExtraSmall => INPUT_FIELD_EXTRA_SMALL,
        ControlSize::Small => INPUT_FIELD_SMALL,
        ControlSize::Medium => INPUT_FIELD_MEDIUM,
        ControlSize::Large => INPUT_FIELD_LARGE,
        ControlSize::ExtraLarge => INPUT_FIELD_EXTRA_LARGE,
        _ => {
            contract_violation!(
                "hydrolysis-m3 does not implement ControlSize {size:?} for a text field; using the medium token set"
            );
            INPUT_FIELD_MEDIUM
        }
    }
}
/// The opacity of the selection's `primary` highlight. Material 3 has no
/// `md.comp` token for it; the value is the one this theme has always drawn.
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub const INPUT_SELECTION_OPACITY: f32 = 0.28;

/// The opacity of a disabled filled text field's container
/// (`md.comp.filled-text-field.disabled.container.opacity`), which the
/// menu-style picker's field takes.
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker",
    feature = "picker"
))]
pub const INPUT_FILLED_DISABLED_CONTAINER_OPACITY: f32 = 0.04;

#[cfg(feature = "menu")]
pub const MENU_ROW_HEIGHT: f32 = 48.0;
#[cfg(feature = "menu")]
pub const MENU_HORIZONTAL_PADDING: f32 = 12.0;
#[cfg(feature = "menu")]
pub const MENU_VERTICAL_PADDING: f32 = 8.0;
#[cfg(feature = "menu")]
pub const MENU_MIN_WIDTH: f32 = 112.0;
#[cfg(feature = "menu")]
pub const MENU_MAX_WIDTH: f32 = 280.0;
#[cfg(feature = "menu")]
pub const MENU_WIDTH_PER_CHAR: f32 = 8.5;
#[cfg(feature = "menu")]
pub const MENU_CONTAINER_SHAPE: f32 = 4.0;
#[cfg(feature = "menu")]
pub const MENU_SEPARATOR_HORIZONTAL_INSET: f32 = 16.0;
#[cfg(feature = "menu")]
pub const MENU_SEPARATOR_THICKNESS: f32 = 1.0;
/// A picker popup's selected row sits this far in from the row's sides.
#[cfg(feature = "menu")]
pub const MENU_SELECTED_ROW_HORIZONTAL_INSET: f64 = 2.0;
/// A picker popup's selected row sits this far in from the row's top and
/// bottom.
#[cfg(feature = "menu")]
pub const MENU_SELECTED_ROW_VERTICAL_INSET: f64 = 1.0;

/// Compose `TextFieldDefaults.MinWidth`, which the menu-style picker's
/// filled-field chrome inherits via `ExposedDropdownMenuBox`.
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_MENU_MIN_WIDTH: f32 = 280.0;
/// No spec floor exists for a radio column; this keeps a lone row from
/// collapsing below a tappable width.
#[cfg(feature = "picker")]
pub const PICKER_RADIO_MIN_WIDTH: f32 = 72.0;
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_MIN_HEIGHT: f32 = 56.0;
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_HORIZONTAL_INSET: f32 = 16.0;
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_VERTICAL_INSET: f32 = 8.0;
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_LABEL_SPACING: f32 = 8.0;
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_INDICATOR_SPACE: f32 = 18.0;
#[cfg(feature = "picker")]
pub const PICKER_RADIO_INDICATOR_SIZE: f32 = 20.0;
/// Compose's `RadioStrokeWidth`.
#[cfg(feature = "picker")]
pub const PICKER_RADIO_OUTER_RING_WIDTH: f64 = 2.0;
/// Half of Compose's `RadioButtonDotSize` (12dp).
#[cfg(feature = "picker")]
pub const PICKER_RADIO_INNER_DOT_RADIUS: f64 = 6.0;
#[cfg(feature = "picker")]
pub const PICKER_RADIO_LABEL_SPACING: f32 = 8.0;
#[cfg(feature = "picker")]
pub const PICKER_RADIO_ROW_SPACING: f32 = 6.0;
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_MENU_POPUP_TOP_SPACING: f32 = 4.0;
/// The dropdown chevron's half width.
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_CHEVRON_HALF_WIDTH: f64 = 4.0;
/// The dropdown chevron's half height.
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_CHEVRON_HALF_HEIGHT: f64 = 2.0;
/// The dropdown chevron's stroke width.
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub const PICKER_CHEVRON_STROKE_WIDTH: f64 = 1.5;
/// Compose `ButtonDefaults.MinWidth`, enforced per segment.
#[cfg(feature = "picker")]
pub const PICKER_SEGMENTED_MIN_WIDTH: f32 = 58.0;
#[cfg(feature = "picker")]
pub const PICKER_SEGMENTED_MIN_HEIGHT: f32 = 40.0;
#[cfg(feature = "picker")]
pub const PICKER_SEGMENTED_HORIZONTAL_INSET: f64 = 12.0;
#[cfg(all(feature = "picker", test))]
pub const PICKER_SEGMENTED_CONTAINER_RADIUS: f64 = 20.0;
#[cfg(feature = "picker")]
pub const PICKER_SEGMENTED_OUTLINE_WIDTH: f32 = 1.0;

/// Number of visible rows in a Material 3 wheel picker drum (odd so the active
/// selection band centres cleanly).
#[cfg(feature = "picker")]
pub const PICKER_WHEEL_VISIBLE_ROWS: usize = 5;
/// Horizontal inset of the centered selection band inside the wheel drum:
/// 4dp inside a `SHAPE_CORNER_MEDIUM` (12dp) drum makes the `SHAPE_CORNER_SMALL`
/// (8dp) highlight band concentric (`12 - 4 = 8`).
#[cfg(feature = "picker")]
pub const PICKER_WHEEL_HIGHLIGHT_INSET: f32 = 4.0;

/// The `ControlSize`-scaled layout metrics for a Material 3 wheel picker drum.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg(feature = "picker")]
pub struct WheelPickerSizeTokens {
    /// Minimum wheel drum width.
    pub min_width: f32,
    /// Height of a single item row.
    pub row_height: f32,
    /// Horizontal inset of row labels inside the drum.
    pub horizontal_inset: f32,
}

#[cfg(feature = "picker")]
pub const PICKER_WHEEL_EXTRA_SMALL: WheelPickerSizeTokens = WheelPickerSizeTokens {
    min_width: 128.0,
    row_height: 28.0,
    horizontal_inset: 12.0,
};

#[cfg(feature = "picker")]
pub const PICKER_WHEEL_SMALL: WheelPickerSizeTokens = WheelPickerSizeTokens {
    min_width: 156.0,
    row_height: 36.0,
    horizontal_inset: 16.0,
};

#[cfg(feature = "picker")]
pub const PICKER_WHEEL_MEDIUM: WheelPickerSizeTokens = WheelPickerSizeTokens {
    min_width: 184.0,
    row_height: 44.0,
    horizontal_inset: 16.0,
};

#[cfg(feature = "picker")]
pub const PICKER_WHEEL_LARGE: WheelPickerSizeTokens = WheelPickerSizeTokens {
    min_width: 216.0,
    row_height: 52.0,
    horizontal_inset: 20.0,
};

#[cfg(feature = "picker")]
pub const PICKER_WHEEL_EXTRA_LARGE: WheelPickerSizeTokens = WheelPickerSizeTokens {
    min_width: 248.0,
    row_height: 60.0,
    horizontal_inset: 24.0,
};

/// The wheel picker token set for `size`. A `ControlSize` this theme does not
/// implement is a contract violation; a release build uses the medium set.
#[must_use]
#[cfg(feature = "picker")]
pub fn wheel_picker_size_tokens(size: waterui_controls::ControlSize) -> WheelPickerSizeTokens {
    use waterui_controls::ControlSize;
    match size {
        ControlSize::ExtraSmall => PICKER_WHEEL_EXTRA_SMALL,
        ControlSize::Small => PICKER_WHEEL_SMALL,
        ControlSize::Medium => PICKER_WHEEL_MEDIUM,
        ControlSize::Large => PICKER_WHEEL_LARGE,
        ControlSize::ExtraLarge => PICKER_WHEEL_EXTRA_LARGE,
        _ => {
            contract_violation!(
                "hydrolysis-m3 does not implement ControlSize {size:?} for a wheel picker; using the medium token set"
            );
            PICKER_WHEEL_MEDIUM
        }
    }
}

#[cfg(feature = "slider")]
pub const SLIDER_HORIZONTAL_INSET: f32 = 20.0;
#[cfg(feature = "slider")]
pub const SLIDER_HORIZONTAL_SPACING: f32 = 8.0;
#[cfg(feature = "slider")]
pub const SLIDER_VERTICAL_SPACING: f32 = 6.0;
#[cfg(feature = "slider")]
pub const SLIDER_MIN_TRACK_WIDTH: f32 = 72.0;
/// `SliderTokens.HandleWidth` — a narrow vertical bar, not a circular thumb.
#[cfg(feature = "slider")]
pub const SLIDER_HANDLE_WIDTH: f64 = 4.0;
/// `SliderTokens.PressedHandleWidth`: the handle narrows under the finger.
#[cfg(feature = "slider")]
pub const SLIDER_PRESSED_HANDLE_WIDTH: f64 = 2.0;
/// `SliderTokens.ActiveHandlePadding`: the gap the track leaves on each side of
/// the handle, so the bar never runs into it.
#[cfg(feature = "slider")]
pub const SLIDER_HANDLE_PADDING: f64 = 6.0;
/// `SliderTokens.StopIndicatorSize`: the dots marking the track's ends.
#[cfg(feature = "slider")]
pub const SLIDER_STOP_INDICATOR_SIZE: f64 = 4.0;
/// `md.comp.slider.stop-indicator.trailing-space`: the inset between a stop
/// indicator and the track end it marks (the leading dot mirrors it).
#[cfg(feature = "slider")]
pub const SLIDER_STOP_INDICATOR_END_SPACE: f64 = 4.0;
/// The corner radius on the track ends that face the handle gap.
#[cfg(feature = "slider")]
pub const SLIDER_TRACK_INSIDE_CORNER_SIZE: f64 = 2.0;

/// The `md.comp.slider.<size>.*` token set for one control size: track height
/// and handle height vary with size, and the track's outer corner is a token
/// of its own rather than half the track height (24 and 40 share the 8/12dp
/// corner table, not stadium caps).
#[derive(Clone, Copy)]
#[cfg(feature = "slider")]
pub struct SliderSizeTokens {
    /// `*-track-height` (active and inactive agree in every size).
    pub track_height: f32,
    /// `active-handle-height`.
    pub handle_height: f32,
    /// `*-track-shape-{leading,trailing}` corner radius.
    pub track_corner: f64,
}

#[cfg(feature = "slider")]
const SLIDER_EXTRA_SMALL_TOKENS: SliderSizeTokens = SliderSizeTokens {
    track_height: 16.0,
    handle_height: 44.0,
    track_corner: 8.0,
};
#[cfg(feature = "slider")]
const SLIDER_SMALL_TOKENS: SliderSizeTokens = SliderSizeTokens {
    track_height: 24.0,
    handle_height: 44.0,
    track_corner: 8.0,
};
#[cfg(feature = "slider")]
const SLIDER_MEDIUM_TOKENS: SliderSizeTokens = SliderSizeTokens {
    track_height: 40.0,
    handle_height: 52.0,
    track_corner: 12.0,
};
#[cfg(feature = "slider")]
const SLIDER_LARGE_TOKENS: SliderSizeTokens = SliderSizeTokens {
    track_height: 56.0,
    handle_height: 68.0,
    track_corner: 16.0,
};
#[cfg(feature = "slider")]
const SLIDER_EXTRA_LARGE_TOKENS: SliderSizeTokens = SliderSizeTokens {
    track_height: 96.0,
    handle_height: 108.0,
    track_corner: 28.0,
};

/// The `md.comp.slider.<size>.*` token set for `size`. A `ControlSize` this
/// theme does not implement is a contract violation; a release build uses the
/// medium set.
#[must_use]
#[cfg(feature = "slider")]
pub fn slider_size_tokens(size: waterui_controls::ControlSize) -> SliderSizeTokens {
    use waterui_controls::ControlSize;
    match size {
        ControlSize::ExtraSmall => SLIDER_EXTRA_SMALL_TOKENS,
        ControlSize::Small => SLIDER_SMALL_TOKENS,
        ControlSize::Medium => SLIDER_MEDIUM_TOKENS,
        ControlSize::Large => SLIDER_LARGE_TOKENS,
        ControlSize::ExtraLarge => SLIDER_EXTRA_LARGE_TOKENS,
        _ => {
            contract_violation!(
                "hydrolysis-m3 does not implement ControlSize {size:?} for a slider; using the medium token set"
            );
            SLIDER_MEDIUM_TOKENS
        }
    }
}

/// `md.comp.slider.value-indicator.active.bottom-space`: the gap between the
/// value indicator and the top of the handle while dragging.
#[cfg(feature = "slider")]
pub const SLIDER_VALUE_INDICATOR_BOTTOM_SPACE: f32 = 12.0;
/// No horizontal padding token exists for the value indicator; 12dp matches
/// the side padding Material gives its other label bubbles.
#[cfg(feature = "slider")]
pub const SLIDER_VALUE_INDICATOR_HORIZONTAL_PADDING: f32 = 12.0;
/// Same fallback for the vertical direction: padding past the 44dp container
/// height only ever enlarges the bubble.
#[cfg(feature = "slider")]
pub const SLIDER_VALUE_INDICATOR_VERTICAL_PADDING: f32 = 4.0;
/// `md.comp.slider.value-indicator.label.container.height` per the current
/// spec (44), replacing the deprecated 28dp `md.comp.slider.label.container.height`.
#[cfg(feature = "slider")]
pub const SLIDER_VALUE_INDICATOR_MIN_HEIGHT: f64 = 44.0;
/// `md.comp.slider.value-indicator.label.container.min-width`: the bubble
/// never narrows past 48 and grows for longer labels.
#[cfg(feature = "slider")]
pub const SLIDER_VALUE_INDICATOR_MIN_WIDTH: f64 = 48.0;

pub const PROGRESS_LINEAR_LABEL_HEIGHT: f32 = 18.0;
pub const PROGRESS_LINEAR_BAR_TOP_OFFSET: f32 = 10.0;
pub const PROGRESS_LINEAR_BAR_HEIGHT: f64 = 4.0;
pub const PROGRESS_LINEAR_BAR_HORIZONTAL_INSET: f32 = 8.0;
pub const PROGRESS_LINEAR_VALUE_LABEL_TOP_SPACING: f32 = 6.0;
pub const PROGRESS_LINEAR_MIN_TRACK_WIDTH: f64 = 80.0;
/// `CircularProgressIndicatorTokens.Size`.
pub const PROGRESS_CIRCULAR_DIAMETER: f64 = 40.0;
/// `CircularProgressIndicatorTokens.ActiveThickness` / `TrackThickness`.
pub const PROGRESS_CIRCULAR_STROKE_WIDTH: f64 = 4.0;
/// `CircularProgressIndicatorTokens.TrackActiveSpace`: the gap Expressive
/// leaves between the active arc and the track it runs over.
pub const PROGRESS_CIRCULAR_TRACK_ACTIVE_SPACE: f64 = 4.0;
/// `LinearProgressIndicatorTokens.TrackActiveSpace`: the same gap on the
/// linear bar, which is what makes the indicator read as riding in the track.
pub const PROGRESS_LINEAR_TRACK_ACTIVE_SPACE: f64 = 4.0;
/// `LinearProgressIndicatorTokens.StopSize`: the dot marking the bar's end.
pub const PROGRESS_LINEAR_STOP_SIZE: f64 = 4.0;

#[cfg(feature = "navigation")]
pub const NAVIGATION_BAR_AUTOMATIC_HEIGHT: f32 = 64.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_BAR_INLINE_HEIGHT: f32 = 64.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_BAR_MEDIUM_HEIGHT: f32 = 112.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_BAR_LARGE_HEIGHT: f32 = 152.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_TITLE_INLINE_HEIGHT: f32 = 28.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_TITLE_MEDIUM_HEIGHT: f32 = 36.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_TITLE_LARGE_HEIGHT: f32 = 36.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_TITLE_LEADING_INSET: f32 = 16.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_TITLE_TRAILING_INSET: f32 = 16.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_LARGE_TITLE_BOTTOM_INSET: f32 = 28.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_BAR_HORIZONTAL_INSET: f32 = 4.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_BAR_ITEM_SPACING: f32 = 0.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_SEARCH_HEIGHT: f32 = 56.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_SEARCH_VERTICAL_INSET: f32 = 4.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_BACK_BUTTON_SIZE: f32 = 40.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_BACK_BUTTON_LEADING_INSET: f32 = 4.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_BACK_BUTTON_TOP_INSET: f32 = 12.0;
#[cfg(feature = "navigation")]
pub const NAVIGATION_SHARED_AXIS_SLIDE_DISTANCE: f32 = 30.0;
pub const SCROLL_INDICATOR_CORNER_RADIUS: f64 = 1.25;
/// Thickness of the scroll indicator's thumb at rest. Material has no scroll
/// indicator component; this is the thumb the renderer drew before the theme
/// owned it.
pub const SCROLL_INDICATOR_THICKNESS: f32 = 2.5;
/// Thickness of the thumb while it is dragged.
pub const SCROLL_INDICATOR_DRAG_THICKNESS: f32 = 6.5;
/// Inset of the thumb from the scrolling surface's edge.
pub const SCROLL_INDICATOR_EDGE_INSET: f32 = 1.5;
/// The shortest the thumb gets along its track.
pub const SCROLL_INDICATOR_MIN_EXTENT: f32 = 12.0;
/// Width of the gutter along the edge that takes a thumb drag, wider than
/// the drawn thumb so it is comfortable to pick up.
pub const SCROLL_INDICATOR_GUTTER: f32 = 12.0;
/// Opacity of the thumb's `on-surface-variant` colour.
pub const SCROLL_INDICATOR_OPACITY: f32 = 0.55;
#[cfg(feature = "navigation")]
pub const TABS_BAR_HEIGHT: f32 = 48.0;
#[cfg(feature = "navigation")]
pub const TABS_BUTTON_MIN_WIDTH: f32 = 48.0;
#[cfg(feature = "navigation")]
pub const TABS_BUTTON_HORIZONTAL_INSET: f32 = 16.0;
/// `md.comp.nav-bar.container.height`: the horizontal-item bar is the M3
/// navigation bar.
#[cfg(feature = "navigation")]
pub const NAV_BAR_HEIGHT: f32 = 64.0;
/// `md.comp.nav-bar.item.horizontal.active-indicator.height`.
#[cfg(feature = "navigation")]
pub const NAV_BAR_ITEM_HORIZONTAL_INDICATOR_HEIGHT: f64 = 40.0;
/// `md.comp.nav-bar.item.vertical.icon-label-space`: the gap between a
/// vertical item's icon and its label.
#[cfg(feature = "navigation")]
pub const NAV_BAR_ITEM_VERTICAL_ICON_LABEL_SPACE: f32 = 4.0;
/// `md.comp.nav-bar.item.horizontal.icon-label-space`: the gap between a
/// horizontal item's icon and its label inside the indicator.
#[cfg(feature = "navigation")]
pub const NAV_BAR_ITEM_HORIZONTAL_ICON_LABEL_SPACE: f32 = 4.0;
/// `md.comp.nav-bar.item.icon.size` and
/// `md.comp.primary-navigation-tab.with-icon.icon.size`: the icon size of
/// a navigation bar or primary navigation tab item.
#[cfg(feature = "navigation")]
pub const NAV_BAR_ITEM_ICON_SIZE: f32 = 24.0;
/// The M3 medium window width class boundary: at and above it the
/// navigation bar uses horizontal items.
#[cfg(feature = "navigation")]
pub const MEDIUM_WINDOW_WIDTH: f32 = 600.0;
#[cfg(feature = "list")]
pub const LIST_ONE_LINE_ROW_HEIGHT: f32 = 56.0;
#[cfg(feature = "list")]
pub const LIST_HORIZONTAL_INSET: f32 = 16.0;
#[cfg(feature = "list")]
pub const LIST_VERTICAL_INSET: f32 = 10.0;
#[cfg(feature = "list")]
pub const LIST_DIVIDER_LEADING_INSET: f32 = 16.0;
#[cfg(feature = "list")]
pub const LIST_DIVIDER_TRAILING_INSET: f32 = 16.0;
/// Hit box for the reorder grip: Material's 48dp minimum touch target,
/// holding a 24dp `drag_handle` icon.
#[cfg(feature = "list")]
pub const LIST_MOVE_CONTROL_WIDTH: f32 = 48.0;
/// Hit box for the delete affordance, sized like the grip beside it.
#[cfg(feature = "list")]
pub const LIST_DELETE_CONTROL_WIDTH: f32 = 48.0;
#[cfg(feature = "list")]
pub const LIST_TRAILING_CONTROL_SPACING: f32 = 8.0;
#[cfg(feature = "list")]
pub const LIST_TRAILING_CONTROL_VERTICAL_INSET: f32 = 4.0;
/// Diameter of a trailing control's state layer, matching
/// `IconButtonTokens.StateLayerSize`.
#[cfg(feature = "list")]
pub const LIST_CONTROL_STATE_LAYER_SIZE: f64 = 40.0;
/// Size of the icons the trailing controls draw (Material's 24dp icon).
#[cfg(feature = "list")]
pub const LIST_CONTROL_ICON_SIZE: f64 = 24.0;
/// Diameter of a move half's state layer: the half's inscribed circle on a
/// one-line row, whose 48dp control splits into two 24dp halves.
#[cfg(feature = "list")]
pub const LIST_MOVE_STATE_LAYER_SIZE: f32 = 2.0f32.mul_add(
    -LIST_TRAILING_CONTROL_VERTICAL_INSET,
    LIST_ONE_LINE_ROW_HEIGHT,
) / 2.0;
/// Fraction of a row's width a swipe must cross to dismiss on release:
/// Compose's `SwipeToDismissBoxDefaults.positionalThreshold`,
/// `distance * 0.5`.
#[cfg(feature = "list")]
pub const LIST_SWIPE_DISMISS_THRESHOLD: f32 = 0.5;
/// Fraction of a slot a reorder drag must cross to step the lifted row over
/// its neighbour: its midpoint.
#[cfg(feature = "list")]
pub const LIST_REORDER_THRESHOLD: f32 = 0.5;
/// Distance the pointer travels before a row drag is recognised, matching
/// Android's `ViewConfiguration` touch slop.
#[cfg(feature = "list")]
pub const LIST_ROW_DRAG_SLOP: f32 = 8.0;
/// Size of the delete glyph a swipe reveals, on Material's 24dp icon grid.
#[cfg(feature = "list")]
pub const LIST_SWIPE_ICON_SIZE: f64 = 24.0;
/// Gap between the swipe glyph and the edge of the row it is revealed
/// against.
#[cfg(feature = "list")]
pub const LIST_SWIPE_ICON_EDGE_INSET: f64 = 16.0;
/// Scale the swipe glyph starts at, growing to full size as the swipe
/// reaches its dismiss threshold.
#[cfg(feature = "list")]
pub const LIST_SWIPE_ICON_MIN_SCALE: f64 = 0.7;
/// Material list subheader line (`md.sys.list.subheader`), a 48dp band.
#[cfg(feature = "list")]
pub const LIST_SECTION_HEADER_HEIGHT: f32 = 48.0;
/// Supporting text closing a section, on the same 40dp rhythm as a one-line
/// supporting paragraph.
#[cfg(feature = "list")]
pub const LIST_SECTION_FOOTER_HEIGHT: f32 = 40.0;
/// Inner horizontal margin for `ListStyle::Inset` rows and dividers.
#[cfg(feature = "list")]
pub const LIST_INSET_HORIZONTAL_INSET: f32 = 20.0;
/// Section header height for `ListStyle::Inset`.
#[cfg(feature = "list")]
pub const LIST_INSET_SECTION_HEADER_HEIGHT: f32 = 44.0;
/// Section footer height for `ListStyle::Inset`.
#[cfg(feature = "list")]
pub const LIST_INSET_SECTION_FOOTER_HEIGHT: f32 = 36.0;
/// Section header height for `ListStyle::Grouped` and `ListStyle::InsetGrouped`.
#[cfg(feature = "list")]
pub const LIST_GROUPED_SECTION_HEADER_HEIGHT: f32 = 40.0;
/// Section footer height for `ListStyle::Grouped` and `ListStyle::InsetGrouped`.
#[cfg(feature = "list")]
pub const LIST_GROUPED_SECTION_FOOTER_HEIGHT: f32 = 32.0;
/// Compact one-line row height for `ListStyle::Sidebar` navigation lists.
#[cfg(feature = "list")]
pub const LIST_SIDEBAR_ROW_HEIGHT: f32 = 48.0;
/// Vertical content inset for `ListStyle::Sidebar` rows.
#[cfg(feature = "list")]
pub const LIST_SIDEBAR_VERTICAL_INSET: f32 = 6.0;
/// Horizontal divider inset for `ListStyle::Sidebar`.
#[cfg(feature = "list")]
pub const LIST_SIDEBAR_DIVIDER_INSET: f32 = 12.0;
/// Section header height for `ListStyle::Sidebar`.
#[cfg(feature = "list")]
pub const LIST_SIDEBAR_SECTION_HEADER_HEIGHT: f32 = 40.0;
/// Section footer height for `ListStyle::Sidebar`.
#[cfg(feature = "list")]
pub const LIST_SIDEBAR_SECTION_FOOTER_HEIGHT: f32 = 28.0;
#[cfg(feature = "table")]
pub const TABLE_MIN_COLUMN_WIDTH: f32 = 72.0;
#[cfg(feature = "table")]
pub const TABLE_CELL_HORIZONTAL_PADDING: f32 = 32.0;
#[cfg(feature = "table")]
pub const TABLE_CELL_VERTICAL_INSET: f32 = 16.0;
#[cfg(feature = "table")]
pub const TABLE_HEADER_HEIGHT: f32 = 56.0;
#[cfg(feature = "table")]
pub const TABLE_ROW_HEIGHT: f32 = 52.0;
#[cfg(feature = "table")]
pub const TABLE_OUTLINE_WIDTH: f32 = 1.0;
