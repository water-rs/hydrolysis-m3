//! Material Design 3 chip components composed from `WaterUI` primitives.

use crate::view_ext::ViewExt as _;
use core::fmt::{self, Debug};
use core::marker::PhantomData;
use nami::Binding;
use nami::SignalExt as _;
use waterui_accessibility::{AccessibilityChildren, AccessibilityRole, AccessibilityState};
use waterui_animation::Angle;
use waterui_controls::label::{IntoLabel, Label, LabelKind};
use waterui_core::handler::{
    ExtractionError, Handler, ReportExtraction as _, SharedAction, boxed_action,
};
use waterui_core::{Environment, Str, View};
use waterui_graphics::color::Color;
use waterui_layout::frame::Frame;
use waterui_layout::padding::EdgeInsets;
use waterui_shape::border::Border;
use waterui_shape::{Rectangle, RoundedRectangle, ShapeExt as _};

use crate::action::{NoAction, noop};

use crate::color::{
    OnSecondaryContainer, OnSurface, OnSurfaceVariant, OutlineVariant, SecondaryContainer,
};
use crate::icons::CheckmarkIcon;
use crate::semantics::{conditional_color, interaction_chrome_radius, label_plain_text};
use crate::theme::density::MaterialDensity;
use crate::theme::typography;

/// Minimum density-adjusted chip height so 18dp leading/trailing icons fit.
const CHIP_DENSITY_MIN_HEIGHT: f32 = 24.0;

const ASSIST_CHIP_CONTAINER_HEIGHT: f32 = 32.0;
const ASSIST_CHIP_CONTAINER_SHAPE: f32 = 8.0;
const ASSIST_CHIP_OUTLINE_WIDTH: f32 = 1.0;
const ASSIST_CHIP_LEADING_SPACE: f32 = 16.0;
const ASSIST_CHIP_TRAILING_SPACE: f32 = 16.0;
const FILTER_CHIP_CONTAINER_HEIGHT: f32 = 32.0;
const FILTER_CHIP_CONTAINER_SHAPE: f32 = 8.0;
const FILTER_CHIP_UNSELECTED_OUTLINE_WIDTH: f32 = 1.0;
const FILTER_CHIP_SELECTED_OUTLINE_WIDTH: f32 = 0.0;
const FILTER_CHIP_LEADING_SPACE: f32 = 16.0;
const FILTER_CHIP_TRAILING_SPACE: f32 = 16.0;
const FILTER_CHIP_WITH_ICON_LEADING_SPACE: f32 = 8.0;
const FILTER_CHIP_ICON_LABEL_SPACE: f32 =
    FILTER_CHIP_LEADING_SPACE - FILTER_CHIP_WITH_ICON_LEADING_SPACE;
const FILTER_CHIP_ICON_SIZE: f32 = 18.0;
const FILTER_CHIP_CHECKMARK_LINE_WIDTH: f32 = 2.0;
const INPUT_CHIP_CONTAINER_HEIGHT: f32 = 32.0;
const INPUT_CHIP_CONTAINER_SHAPE: f32 = 8.0;
const INPUT_CHIP_UNSELECTED_OUTLINE_WIDTH: f32 = 1.0;
const INPUT_CHIP_LEADING_SPACE: f32 = 16.0;
const INPUT_CHIP_WITH_TRAILING_ICON_TRAILING_SPACE: f32 = 8.0;
const INPUT_CHIP_ICON_LABEL_SPACE: f32 = 8.0;
const INPUT_CHIP_TRAILING_ICON_SIZE: f32 = 18.0;
const INPUT_CHIP_REMOVE_ICON_LINE_WIDTH: f32 = 2.0;

/// Shared Material Design 3 outlined action chip foundation.
///
/// This implementation is pure `WaterUI` composition: no Hydrolysis renderer type
/// or backend-specific view ID is introduced.
pub struct OutlinedChip<L, Action = NoAction, LabelColor = OnSurface> {
    label: Label<L>,
    accessibility_label: Str,
    action: Action,
    label_color: PhantomData<LabelColor>,
}

impl<L: Debug, Action, LabelColor> Debug for OutlinedChip<L, Action, LabelColor> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutlinedChip")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl<L: LabelKind, LabelColor> OutlinedChip<L, NoAction, LabelColor> {
    /// Creates an outlined chip with the given semantic label.
    #[must_use]
    pub fn new<M>(label: impl IntoLabel<M, Kind = L>) -> Self {
        let label = label.into_label();
        let accessibility_label = label_plain_text(&label);
        Self {
            label,
            accessibility_label,
            action: noop,
            label_color: PhantomData,
        }
    }
}

impl<L, Action, LabelColor> OutlinedChip<L, Action, LabelColor> {
    /// Sets the action performed when the chip is tapped.
    #[must_use]
    pub fn action<F, Args>(
        self,
        action: F,
    ) -> OutlinedChip<L, impl FnMut(&Environment) -> Result<(), ExtractionError>, LabelColor>
    where
        F: Handler<Args, ()> + 'static,
    {
        OutlinedChip {
            label: self.label,
            accessibility_label: self.accessibility_label,
            action: boxed_action(action),
            label_color: PhantomData,
        }
    }
}

impl<L, Action, LabelColor> View for OutlinedChip<L, Action, LabelColor>
where
    L: LabelKind,
    Action: FnMut(&Environment) -> Result<(), ExtractionError> + 'static,
    LabelColor: Default + Into<Color> + 'static,
{
    fn body(self, env: &Environment) -> impl View {
        let mut action = self.action;
        let accessibility_label = self.accessibility_label.clone();
        let label_color: Color = LabelColor::default().into();
        let height = MaterialDensity::from_env(env)
            .adjust_height(ASSIST_CHIP_CONTAINER_HEIGHT, CHIP_DENSITY_MIN_HEIGHT);
        let label = self
            .label
            .font(typography::label_large())
            .foreground(label_color);

        label
            .height(height)
            .padding_with(EdgeInsets::new(
                0.0,
                ASSIST_CHIP_LEADING_SPACE,
                0.0,
                ASSIST_CHIP_TRAILING_SPACE,
            ))
            // flat chips publish no container color — the background is
            // transparent (md.comp.assist-chip.flat has no container.color).
            .background(
                RoundedRectangle::new(ASSIST_CHIP_CONTAINER_SHAPE).fill(Color::transparent()),
            )
            // md.comp.assist-chip.flat.outline.color = outline-variant.
            .border_with(
                Border::new(OutlineVariant, ASSIST_CHIP_OUTLINE_WIDTH)
                    .corner_radius(ASSIST_CHIP_CONTAINER_SHAPE),
            )
            .on_tap(move |env: Environment| {
                action(&env).report_extraction();
            })
            .a11y_label(accessibility_label)
            .a11y_role(AccessibilityRole::Button)
            .a11y_children(AccessibilityChildren::ExcludeDescendants)
            .install(interaction_chrome_radius(
                LabelColor::default(),
                ASSIST_CHIP_CONTAINER_SHAPE,
            ))
    }
}

/// A Material Design 3 assist chip.
///
/// Assist chips represent a smart or supplemental action related to nearby
/// content.
pub type AssistChip<L, Action = NoAction> = OutlinedChip<L, Action, OnSurface>;

/// A Material Design 3 suggestion chip.
///
/// Suggestion chips present quick suggestions related to user input or content.
pub type SuggestionChip<L, Action = NoAction> = OutlinedChip<L, Action, OnSurfaceVariant>;

/// A Material Design 3 filter chip.
///
/// Filter chips toggle a selected state and expose that state through the
/// accessibility tree.
pub struct FilterChip<L, Action = NoAction> {
    label: Label<L>,
    accessibility_label: Str,
    selected: Binding<bool>,
    action: Action,
}

/// A Material Design 3 input chip with a trailing remove action.
pub struct InputChip<L, Action = NoAction, RemoveAction = NoAction> {
    label: Label<L>,
    accessibility_label: Str,
    remove_accessibility_label: Str,
    action: Action,
    remove_action: RemoveAction,
}

impl<L: Debug, Action, RemoveAction> Debug for InputChip<L, Action, RemoveAction> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InputChip")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl<L: LabelKind> InputChip<L, NoAction, NoAction> {
    /// Creates an input chip with the given semantic label.
    #[must_use]
    pub fn new<M>(label: impl IntoLabel<M, Kind = L>) -> Self {
        let label = label.into_label();
        let accessibility_label = label_plain_text(&label);
        let remove_accessibility_label = Str::from(format!("Remove {accessibility_label}"));
        Self {
            label,
            accessibility_label,
            remove_accessibility_label,
            action: noop,
            remove_action: noop,
        }
    }
}

impl<L, Action, RemoveAction> InputChip<L, Action, RemoveAction> {
    /// Sets the action performed when the primary chip area is tapped.
    #[must_use]
    pub fn action<F, Args>(
        self,
        action: F,
    ) -> InputChip<L, impl FnMut(&Environment) -> Result<(), ExtractionError>, RemoveAction>
    where
        F: Handler<Args, ()> + 'static,
    {
        InputChip {
            label: self.label,
            accessibility_label: self.accessibility_label,
            remove_accessibility_label: self.remove_accessibility_label,
            action: boxed_action(action),
            remove_action: self.remove_action,
        }
    }

    /// Sets the action performed when the trailing remove button is tapped.
    #[must_use]
    pub fn remove_action<F, Args>(
        self,
        action: F,
    ) -> InputChip<L, Action, impl FnMut(&Environment) -> Result<(), ExtractionError>>
    where
        F: Handler<Args, ()> + 'static,
    {
        InputChip {
            label: self.label,
            accessibility_label: self.accessibility_label,
            remove_accessibility_label: self.remove_accessibility_label,
            action: self.action,
            remove_action: boxed_action(action),
        }
    }
}

impl<L: Debug, Action> Debug for FilterChip<L, Action> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilterChip")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl<L: LabelKind> FilterChip<L, NoAction> {
    /// Creates a filter chip bound to the provided selected state.
    #[must_use]
    pub fn new<M>(label: impl IntoLabel<M, Kind = L>, selected: &Binding<bool>) -> Self {
        let label = label.into_label();
        let accessibility_label = label_plain_text(&label);
        Self {
            label,
            accessibility_label,
            selected: selected.clone(),
            action: noop,
        }
    }
}

impl<L, Action> FilterChip<L, Action> {
    /// Sets the action performed after the chip toggles its selected state.
    #[must_use]
    pub fn action<F, Args>(
        self,
        action: F,
    ) -> FilterChip<L, impl FnMut(&Environment) -> Result<(), ExtractionError>>
    where
        F: Handler<Args, ()> + 'static,
    {
        FilterChip {
            label: self.label,
            accessibility_label: self.accessibility_label,
            selected: self.selected,
            action: boxed_action(action),
        }
    }
}

impl<L, Action> View for FilterChip<L, Action>
where
    L: LabelKind,
    Action: FnMut(&Environment) -> Result<(), ExtractionError> + 'static,
{
    fn body(self, env: &Environment) -> impl View {
        let mut action = self.action;
        let height = MaterialDensity::from_env(env)
            .adjust_height(FILTER_CHIP_CONTAINER_HEIGHT, CHIP_DENSITY_MIN_HEIGHT);
        let action = SharedAction::new(move |env: Environment| {
            action(&env).report_extraction();
        });
        let selected_for_tap = self.selected.clone();
        let accessibility_state = self
            .selected
            .map(|selected| AccessibilityState::new().selected(selected));
        let foreground = conditional_color(
            self.selected.clone(),
            OnSecondaryContainer,
            OnSurfaceVariant,
        );
        // md.comp.filter-chip.flat.selected.container.color =
        // secondary-container; the unselected flat chip has no container.
        let background = conditional_color(
            self.selected.clone(),
            SecondaryContainer,
            Color::transparent(),
        );
        // md.comp.filter-chip.flat.unselected.outline.color = outline-variant;
        // .flat.selected.outline.width = 0.
        let outline = conditional_color(
            self.selected.clone(),
            OutlineVariant.with_opacity(FILTER_CHIP_SELECTED_OUTLINE_WIDTH),
            OutlineVariant,
        );
        let state_layer_color = conditional_color(
            self.selected.clone(),
            OnSecondaryContainer,
            OnSurfaceVariant,
        );
        let checkmark_opacity = self
            .selected
            .map(|selected| if selected { 1.0 } else { 0.0 });
        let checkmark_width = self.selected.map(
            |selected| {
                if selected { FILTER_CHIP_ICON_SIZE } else { 0.0 }
            },
        );
        let checkmark = Frame::new(
            CheckmarkIcon::new(
                OnSecondaryContainer,
                FILTER_CHIP_ICON_SIZE,
                FILTER_CHIP_CHECKMARK_LINE_WIDTH,
            )
            .container_height(height)
            .opacity(checkmark_opacity),
        )
        .width(checkmark_width);

        waterui_layout::stack::hstack((
            checkmark,
            self.label
                .font(typography::label_large())
                .foreground(foreground),
        ))
        .spacing(FILTER_CHIP_ICON_LABEL_SPACE)
        .height(height)
        .padding_with(EdgeInsets::new(
            0.0,
            FILTER_CHIP_WITH_ICON_LEADING_SPACE,
            0.0,
            FILTER_CHIP_TRAILING_SPACE,
        ))
        .background(RoundedRectangle::new(FILTER_CHIP_CONTAINER_SHAPE).fill(background))
        .border_with(
            Border::new(outline, FILTER_CHIP_UNSELECTED_OUTLINE_WIDTH)
                .corner_radius(FILTER_CHIP_CONTAINER_SHAPE),
        )
        .on_tap(move |env: Environment| {
            selected_for_tap.toggle();
            action.run(&env);
        })
        .a11y_label(self.accessibility_label)
        .a11y_role(AccessibilityRole::Button)
        .a11y_children(AccessibilityChildren::ExcludeDescendants)
        .a11y_state(accessibility_state)
        .install(interaction_chrome_radius(
            state_layer_color,
            FILTER_CHIP_CONTAINER_SHAPE,
        ))
    }
}

impl<L, Action, RemoveAction> View for InputChip<L, Action, RemoveAction>
where
    L: LabelKind,
    Action: FnMut(&Environment) -> Result<(), ExtractionError> + 'static,
    RemoveAction: FnMut(&Environment) -> Result<(), ExtractionError> + 'static,
{
    fn body(self, env: &Environment) -> impl View {
        let mut action = self.action;
        let height = MaterialDensity::from_env(env)
            .adjust_height(INPUT_CHIP_CONTAINER_HEIGHT, CHIP_DENSITY_MIN_HEIGHT);
        let action = SharedAction::new(move |env: Environment| {
            action(&env).report_extraction();
        });
        let mut remove_action = self.remove_action;
        let remove_action = SharedAction::new(move |env: Environment| {
            remove_action(&env).report_extraction();
        });
        let accessibility_label = self.accessibility_label;
        let remove_accessibility_label = self.remove_accessibility_label;

        waterui_layout::stack::hstack((
            self.label
                .font(typography::label_large())
                .foreground(OnSurfaceVariant)
                .on_tap(move |env: Environment| {
                    action.run(&env);
                })
                .a11y_label(accessibility_label)
                .a11y_role(AccessibilityRole::Button)
                .a11y_children(AccessibilityChildren::ExcludeDescendants)
                .install(interaction_chrome_radius(
                    OnSurfaceVariant,
                    INPUT_CHIP_CONTAINER_SHAPE,
                )),
            RemoveButton {
                accessibility_label: remove_accessibility_label,
                action: remove_action,
            },
        ))
        .spacing(INPUT_CHIP_ICON_LABEL_SPACE)
        .height(height)
        .padding_with(EdgeInsets::new(
            0.0,
            INPUT_CHIP_LEADING_SPACE,
            0.0,
            INPUT_CHIP_WITH_TRAILING_ICON_TRAILING_SPACE,
        ))
        // The unselected input chip publishes no container color; its outline
        // is outline-variant (md.comp.input-chip.flat.unselected.outline.color).
        .background(RoundedRectangle::new(INPUT_CHIP_CONTAINER_SHAPE).fill(Color::transparent()))
        .border_with(
            Border::new(OutlineVariant, INPUT_CHIP_UNSELECTED_OUTLINE_WIDTH)
                .corner_radius(INPUT_CHIP_CONTAINER_SHAPE),
        )
    }
}

/// Creates a Material Design 3 assist chip with the given semantic label.
#[must_use]
pub fn assist_chip<M, L: IntoLabel<M>>(label: L) -> AssistChip<L::Kind> {
    AssistChip::new(label)
}

/// Creates a Material Design 3 suggestion chip with the given semantic label.
#[must_use]
pub fn suggestion_chip<M, L: IntoLabel<M>>(label: L) -> SuggestionChip<L::Kind> {
    SuggestionChip::new(label)
}

/// Creates a Material Design 3 filter chip with the given semantic label.
#[must_use]
pub fn filter_chip<M, L: IntoLabel<M>>(label: L, selected: &Binding<bool>) -> FilterChip<L::Kind> {
    FilterChip::new(label, selected)
}

/// Creates a Material Design 3 input chip with the given semantic label.
#[must_use]
pub fn input_chip<M, L: IntoLabel<M>>(label: L) -> InputChip<L::Kind> {
    InputChip::new(label)
}

struct RemoveButton {
    accessibility_label: Str,
    action: SharedAction,
}

impl View for RemoveButton {
    fn body(self, _env: &Environment) -> impl View {
        let accessibility_label = self.accessibility_label;
        let action = self.action;
        waterui_layout::stack::hstack((RemoveIcon,))
            .size(INPUT_CHIP_TRAILING_ICON_SIZE, INPUT_CHIP_TRAILING_ICON_SIZE)
            .on_tap(move |env: Environment| {
                action.run(&env);
            })
            .a11y_label(accessibility_label)
            .a11y_role(AccessibilityRole::Button)
            .a11y_children(AccessibilityChildren::ExcludeDescendants)
            .install(interaction_chrome_radius(
                OnSurfaceVariant,
                INPUT_CHIP_TRAILING_ICON_SIZE * 0.5,
            ))
    }
}

struct RemoveIcon;

impl View for RemoveIcon {
    fn body(self, _env: &Environment) -> impl View {
        let line = || {
            Rectangle
                .fill(OnSurfaceVariant)
                .size(10.5, INPUT_CHIP_REMOVE_ICON_LINE_WIDTH)
        };
        waterui_layout::stack::zstack((
            line().rotation(Angle::degrees(45.0)),
            line().rotation(Angle::degrees(-45.0)),
        ))
        .size(INPUT_CHIP_TRAILING_ICON_SIZE, INPUT_CHIP_TRAILING_ICON_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ASSIST_CHIP_CONTAINER_HEIGHT, ASSIST_CHIP_CONTAINER_SHAPE, ASSIST_CHIP_LEADING_SPACE,
        ASSIST_CHIP_OUTLINE_WIDTH, ASSIST_CHIP_TRAILING_SPACE, FILTER_CHIP_CONTAINER_HEIGHT,
        FILTER_CHIP_CONTAINER_SHAPE, FILTER_CHIP_ICON_LABEL_SPACE, FILTER_CHIP_ICON_SIZE,
        FILTER_CHIP_LEADING_SPACE, FILTER_CHIP_SELECTED_OUTLINE_WIDTH, FILTER_CHIP_TRAILING_SPACE,
        FILTER_CHIP_UNSELECTED_OUTLINE_WIDTH, FILTER_CHIP_WITH_ICON_LEADING_SPACE,
        INPUT_CHIP_CONTAINER_HEIGHT, INPUT_CHIP_CONTAINER_SHAPE, INPUT_CHIP_ICON_LABEL_SPACE,
        INPUT_CHIP_LEADING_SPACE, INPUT_CHIP_TRAILING_ICON_SIZE,
        INPUT_CHIP_UNSELECTED_OUTLINE_WIDTH, INPUT_CHIP_WITH_TRAILING_ICON_TRAILING_SPACE,
    };

    #[test]
    fn assist_chip_tokens_match_compose_assist_chip_tokens() {
        assert_eq!(ASSIST_CHIP_CONTAINER_HEIGHT, 32.0);
        assert_eq!(ASSIST_CHIP_CONTAINER_SHAPE, 8.0);
        assert_eq!(ASSIST_CHIP_OUTLINE_WIDTH, 1.0);
        assert_eq!(ASSIST_CHIP_LEADING_SPACE, 16.0);
        assert_eq!(ASSIST_CHIP_TRAILING_SPACE, 16.0);
    }

    #[test]
    fn filter_chip_tokens_match_compose_filter_chip_tokens() {
        assert_eq!(FILTER_CHIP_CONTAINER_HEIGHT, 32.0);
        assert_eq!(FILTER_CHIP_CONTAINER_SHAPE, 8.0);
        assert_eq!(FILTER_CHIP_UNSELECTED_OUTLINE_WIDTH, 1.0);
        assert_eq!(FILTER_CHIP_SELECTED_OUTLINE_WIDTH, 0.0);
        assert_eq!(FILTER_CHIP_LEADING_SPACE, 16.0);
        assert_eq!(FILTER_CHIP_WITH_ICON_LEADING_SPACE, 8.0);
        assert_eq!(FILTER_CHIP_ICON_LABEL_SPACE, 8.0);
        assert_eq!(FILTER_CHIP_TRAILING_SPACE, 16.0);
        assert_eq!(FILTER_CHIP_ICON_SIZE, 18.0);
    }

    #[test]
    fn input_chip_tokens_match_compose_input_chip_tokens() {
        assert_eq!(INPUT_CHIP_CONTAINER_HEIGHT, 32.0);
        assert_eq!(INPUT_CHIP_CONTAINER_SHAPE, 8.0);
        assert_eq!(INPUT_CHIP_UNSELECTED_OUTLINE_WIDTH, 1.0);
        assert_eq!(INPUT_CHIP_LEADING_SPACE, 16.0);
        assert_eq!(INPUT_CHIP_ICON_LABEL_SPACE, 8.0);
        assert_eq!(INPUT_CHIP_WITH_TRAILING_ICON_TRAILING_SPACE, 8.0);
        assert_eq!(INPUT_CHIP_TRAILING_ICON_SIZE, 18.0);
    }
}
