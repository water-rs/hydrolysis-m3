//! Material Design 3 segmented buttons composed from `WaterUI` primitives.

use core::fmt::{self, Debug};

use crate::view_ext::ViewExt as _;
use nami::SignalExt as _;
use nami::{Binding, Computed};
use waterui_accessibility::{AccessibilityChildren, AccessibilityRole, AccessibilityState};
use waterui_controls::label::{IntoLabel, Label, LabelKind};
use waterui_core::handler::{
    ExtractionError, Handler, ReportExtraction as _, SharedAction, boxed_action,
};
use waterui_core::{AnyView, Environment, Str, View};
use waterui_layout::padding::EdgeInsets;
use waterui_layout::stack::hstack;
use waterui_shape::border::Border;
use waterui_shape::{CornerRadii, CornerRadius, Rectangle, RoundedRectangle, ShapeExt as _};

use crate::action::{NoAction, noop};
use hydrolysis_style::draw::kurbo::RoundedRectRadii;
use waterui_core::view::ViewSequence;
use waterui_interaction::interaction::Disabled;

use crate::color::{OnSecondaryContainer, OnSurface, Outline, SecondaryContainer, Surface};
use crate::icons::CheckmarkIcon;
use crate::semantics::{conditional_color, interaction_chrome, label_plain_text};
use crate::theme::density::MaterialDensity;
use crate::theme::typography;
use hydrolysis_style::theme::Corners;

const OUTLINED_SEGMENTED_BUTTON_CONTAINER_HEIGHT: f32 = 40.0;
const OUTLINED_SEGMENTED_BUTTON_DENSITY_MIN_HEIGHT: f32 = 24.0;
const OUTLINED_SEGMENTED_BUTTON_CONTAINER_SHAPE: f32 = 20.0;
const OUTLINED_SEGMENTED_BUTTON_CONTAINER_CLIP_RADIUS: f32 =
    OUTLINED_SEGMENTED_BUTTON_CONTAINER_SHAPE / OUTLINED_SEGMENTED_BUTTON_CONTAINER_HEIGHT;
const OUTLINED_SEGMENTED_BUTTON_OUTLINE_WIDTH: f32 = 1.0;
const OUTLINED_SEGMENTED_BUTTON_LEADING_SPACE: f32 = 12.0;
const OUTLINED_SEGMENTED_BUTTON_TRAILING_SPACE: f32 = 12.0;
const OUTLINED_SEGMENTED_BUTTON_ICON_SIZE: f32 = 18.0;
const OUTLINED_SEGMENTED_BUTTON_CHECKMARK_LINE_WIDTH: f32 = 2.0;
const OUTLINED_SEGMENTED_BUTTON_ICON_LABEL_SPACE: f32 = 8.0;
/// `ButtonDefaults.MinWidth` — each segment is at least this wide.
const OUTLINED_SEGMENTED_BUTTON_MIN_WIDTH: f32 = 58.0;
/// With no unchecked icon, `SegmentedButtonContentMeasurePolicy` still reserves
/// the icon slot and shifts the label `-half` of it, recentering the label over
/// the icon-plus-label span.
const OUTLINED_SEGMENTED_BUTTON_LABEL_OFFSET_UNSELECTED: f32 =
    -(OUTLINED_SEGMENTED_BUTTON_ICON_SIZE + OUTLINED_SEGMENTED_BUTTON_ICON_LABEL_SPACE) * 0.5;
/// Disabled labels and icons: `onSurface` at the M3 disabled-content alpha.
const OUTLINED_SEGMENTED_BUTTON_DISABLED_CONTENT_OPACITY: f32 = 0.38;
/// Disabled borders and separators: `onSurface` at the M3 disabled-outline alpha.
const OUTLINED_SEGMENTED_BUTTON_DISABLED_OUTLINE_OPACITY: f32 = 0.12;

/// Logical corner treatment for a segmented button inside a set.
#[derive(Debug, Clone, Copy)]
pub struct SegmentedButtonShape {
    top_leading: f32,
    top_trailing: f32,
    bottom_leading: f32,
    bottom_trailing: f32,
}

impl SegmentedButtonShape {
    /// Shape for a single standalone segmented button.
    #[must_use]
    pub const fn single() -> Self {
        Self::all(OUTLINED_SEGMENTED_BUTTON_CONTAINER_CLIP_RADIUS)
    }

    /// Shape for the leading segment in a horizontal set.
    #[must_use]
    pub const fn start() -> Self {
        Self::new(
            OUTLINED_SEGMENTED_BUTTON_CONTAINER_CLIP_RADIUS,
            0.0,
            OUTLINED_SEGMENTED_BUTTON_CONTAINER_CLIP_RADIUS,
            0.0,
        )
    }

    /// Shape for a middle segment in a horizontal set.
    #[must_use]
    pub const fn middle() -> Self {
        Self::all(0.0)
    }

    /// Shape for the trailing segment in a horizontal set.
    #[must_use]
    pub const fn end() -> Self {
        Self::new(
            0.0,
            OUTLINED_SEGMENTED_BUTTON_CONTAINER_CLIP_RADIUS,
            0.0,
            OUTLINED_SEGMENTED_BUTTON_CONTAINER_CLIP_RADIUS,
        )
    }

    const fn all(radius: f32) -> Self {
        Self::new(radius, radius, radius, radius)
    }

    const fn new(
        top_leading: f32,
        top_trailing: f32,
        bottom_leading: f32,
        bottom_trailing: f32,
    ) -> Self {
        Self {
            top_leading,
            top_trailing,
            bottom_leading,
            bottom_trailing,
        }
    }

    fn shape(self) -> RoundedRectangle {
        RoundedRectangle::new(CornerRadii::new(
            CornerRadius::fraction(self.top_leading),
            CornerRadius::fraction(self.top_trailing),
            CornerRadius::fraction(self.bottom_leading),
            CornerRadius::fraction(self.bottom_trailing),
        ))
    }

    const fn has_leading_separator(self) -> bool {
        self.top_leading == 0.0 && self.bottom_leading == 0.0
    }

    fn interaction_radii(self, height: f32) -> RoundedRectRadii {
        let scale = f64::from(height);
        RoundedRectRadii::new(
            f64::from(self.top_leading) * scale,
            f64::from(self.top_trailing) * scale,
            f64::from(self.bottom_trailing) * scale,
            f64::from(self.bottom_leading) * scale,
        )
    }
}

/// A Material Design 3 outlined segmented button.
pub struct OutlinedSegmentedButton<L, Action = NoAction> {
    label: Label<L>,
    accessibility_label: Str,
    selected: Binding<bool>,
    shape: SegmentedButtonShape,
    action: Action,
}

impl<L: Debug, Action> Debug for OutlinedSegmentedButton<L, Action> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutlinedSegmentedButton")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl<L: LabelKind> OutlinedSegmentedButton<L, NoAction> {
    /// Creates an outlined segmented button bound to the provided selected state.
    #[must_use]
    pub fn new<M>(label: impl IntoLabel<M, Kind = L>, selected: &Binding<bool>) -> Self {
        let label = label.into_label();
        let accessibility_label = label_plain_text(&label);
        Self {
            label,
            accessibility_label,
            selected: selected.clone(),
            shape: SegmentedButtonShape::single(),
            action: noop,
        }
    }
}

impl<L, Action> OutlinedSegmentedButton<L, Action> {
    /// Uses the leading-segment shape.
    #[must_use]
    pub const fn start(mut self) -> Self {
        self.shape = SegmentedButtonShape::start();
        self
    }

    /// Uses the middle-segment shape.
    #[must_use]
    pub const fn middle(mut self) -> Self {
        self.shape = SegmentedButtonShape::middle();
        self
    }

    /// Uses the trailing-segment shape.
    #[must_use]
    pub const fn end(mut self) -> Self {
        self.shape = SegmentedButtonShape::end();
        self
    }

    /// Sets the action performed after this button toggles its selected state.
    #[must_use]
    pub fn action<F, Args>(
        self,
        action: F,
    ) -> OutlinedSegmentedButton<L, impl FnMut(&Environment) -> Result<(), ExtractionError>>
    where
        F: Handler<Args, ()> + 'static,
    {
        OutlinedSegmentedButton {
            label: self.label,
            accessibility_label: self.accessibility_label,
            selected: self.selected,
            shape: self.shape,
            action: boxed_action(action),
        }
    }
}

impl<L, Action> View for OutlinedSegmentedButton<L, Action>
where
    L: LabelKind,
    Action: FnMut(&Environment) -> Result<(), ExtractionError> + 'static,
{
    fn body(self, env: &Environment) -> impl View {
        let mut action = self.action;
        let action = SharedAction::new(move |env: Environment| {
            action(&env).report_extraction();
        });
        let selected_for_view = self.selected.clone();
        let accessibility_state = self
            .selected
            .map(|selected| AccessibilityState::new().selected(selected));
        let disabled = Disabled::resolve(env, false);
        let height = MaterialDensity::from_env(env).adjust_height(
            OUTLINED_SEGMENTED_BUTTON_CONTAINER_HEIGHT,
            OUTLINED_SEGMENTED_BUTTON_DENSITY_MIN_HEIGHT,
        );

        segmented_button_view(
            self.label,
            self.shape,
            self.accessibility_label,
            selected_for_view,
            action,
            &disabled,
            height,
        )
        .a11y_state(accessibility_state)
    }
}

/// A Material Design 3 outlined segmented button set.
pub struct OutlinedSegmentedButtonSet<Content> {
    content: Content,
    accessibility_label: Str,
}

impl<Content> Debug for OutlinedSegmentedButtonSet<Content> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutlinedSegmentedButtonSet")
            .field("accessibility_label", &self.accessibility_label)
            .finish_non_exhaustive()
    }
}

impl<Content> OutlinedSegmentedButtonSet<Content> {
    /// Creates an outlined segmented button set with two or more button children.
    #[must_use]
    pub fn new(content: Content) -> Self {
        Self {
            content,
            accessibility_label: "Segmented buttons".into(),
        }
    }

    /// Sets the set accessibility label.
    #[must_use]
    pub fn label(mut self, label: impl Into<Str>) -> Self {
        self.accessibility_label = label.into();
        self
    }
}

impl<Content> View for OutlinedSegmentedButtonSet<Content>
where
    Content: ViewSequence,
{
    fn body(self, env: &Environment) -> impl View {
        let disabled = Disabled::resolve(env, false);
        let height = MaterialDensity::from_env(env).adjust_height(
            OUTLINED_SEGMENTED_BUTTON_CONTAINER_HEIGHT,
            OUTLINED_SEGMENTED_BUTTON_DENSITY_MIN_HEIGHT,
        );
        hstack(self.content)
            .spacing(0.0)
            .border_with(
                Border::new(
                    conditional_color(
                        disabled,
                        OnSurface.with_opacity(OUTLINED_SEGMENTED_BUTTON_DISABLED_OUTLINE_OPACITY),
                        Outline,
                    ),
                    OUTLINED_SEGMENTED_BUTTON_OUTLINE_WIDTH,
                )
                .corner_radius(height * 0.5),
            )
            .a11y_label(self.accessibility_label)
            .a11y_role(AccessibilityRole::Group)
    }
}

/// Creates a Material Design 3 outlined segmented button.
#[must_use]
pub fn outlined_segmented_button<M, L: IntoLabel<M>>(
    label: L,
    selected: &Binding<bool>,
) -> OutlinedSegmentedButton<L::Kind> {
    OutlinedSegmentedButton::new(label, selected)
}

/// Creates a Material Design 3 outlined segmented button set.
#[must_use]
pub fn outlined_segmented_button_set<Content>(
    content: Content,
) -> OutlinedSegmentedButtonSet<Content> {
    OutlinedSegmentedButtonSet::new(content)
}

fn segmented_button_view<L: LabelKind>(
    label: Label<L>,
    shape: SegmentedButtonShape,
    accessibility_label: Str,
    selected_state: Binding<bool>,
    action: SharedAction,
    disabled: &Computed<bool>,
    height: f32,
) -> impl View + use<L> {
    let foreground = conditional_color(
        disabled.clone(),
        OnSurface.with_opacity(OUTLINED_SEGMENTED_BUTTON_DISABLED_CONTENT_OPACITY),
        conditional_color(selected_state.clone(), OnSecondaryContainer, OnSurface),
    );
    let background = conditional_color(
        selected_state.clone(),
        SecondaryContainer,
        Surface.with_opacity(0.0),
    );
    let state_layer_color =
        conditional_color(selected_state.clone(), OnSecondaryContainer, OnSurface);
    let checkmark_opacity = selected_state
        .with(crate::theme::motion::default_effects())
        .map(|selected| if selected { 1.0 } else { 0.0 });
    let label_offset = selected_state
        .with(crate::theme::motion::fast_spatial())
        .map(|selected| {
            if selected {
                0.0
            } else {
                OUTLINED_SEGMENTED_BUTTON_LABEL_OFFSET_UNSELECTED
            }
        });
    let label = label
        .font(typography::label_large())
        .foreground(foreground)
        .offset(label_offset, 0.0);
    let checkmark = CheckmarkIcon::new(
        conditional_color(
            disabled.clone(),
            OnSurface.with_opacity(OUTLINED_SEGMENTED_BUTTON_DISABLED_CONTENT_OPACITY),
            OnSecondaryContainer,
        ),
        OUTLINED_SEGMENTED_BUTTON_ICON_SIZE,
        OUTLINED_SEGMENTED_BUTTON_CHECKMARK_LINE_WIDTH,
    )
    .container_height(height)
    .opacity(checkmark_opacity);
    let inner = hstack((checkmark, label))
        .spacing(OUTLINED_SEGMENTED_BUTTON_ICON_LABEL_SPACE)
        .padding_with(EdgeInsets::new(
            0.0,
            OUTLINED_SEGMENTED_BUTTON_LEADING_SPACE,
            0.0,
            OUTLINED_SEGMENTED_BUTTON_TRAILING_SPACE,
        ));
    let content = if shape.has_leading_separator() {
        AnyView::new(
            hstack((
                Rectangle
                    .fill(conditional_color(
                        disabled.clone(),
                        OnSurface.with_opacity(OUTLINED_SEGMENTED_BUTTON_DISABLED_OUTLINE_OPACITY),
                        Outline,
                    ))
                    .width(OUTLINED_SEGMENTED_BUTTON_OUTLINE_WIDTH)
                    .height(height),
                inner,
            ))
            .spacing(0.0),
        )
    } else {
        AnyView::new(inner)
    };

    content
        .min_width(OUTLINED_SEGMENTED_BUTTON_MIN_WIDTH)
        .height(height)
        .background(shape.shape().fill(background))
        .on_tap(move |env: Environment| {
            selected_state.toggle();
            action.run(&env);
        })
        .a11y_label(accessibility_label)
        .a11y_role(AccessibilityRole::Button)
        .a11y_children(AccessibilityChildren::ExcludeDescendants)
        .install(interaction_chrome(
            state_layer_color,
            Corners::from(shape.interaction_radii(height)),
        ))
}

#[cfg(test)]
mod tests {
    use super::{
        OUTLINED_SEGMENTED_BUTTON_CONTAINER_HEIGHT, OUTLINED_SEGMENTED_BUTTON_CONTAINER_SHAPE,
        OUTLINED_SEGMENTED_BUTTON_ICON_LABEL_SPACE, OUTLINED_SEGMENTED_BUTTON_ICON_SIZE,
        OUTLINED_SEGMENTED_BUTTON_LABEL_OFFSET_UNSELECTED, OUTLINED_SEGMENTED_BUTTON_LEADING_SPACE,
        OUTLINED_SEGMENTED_BUTTON_MIN_WIDTH, OUTLINED_SEGMENTED_BUTTON_OUTLINE_WIDTH,
        OUTLINED_SEGMENTED_BUTTON_TRAILING_SPACE,
    };

    #[test]
    fn outlined_segmented_button_tokens_match_compose_segmented_button_tokens() {
        assert_eq!(OUTLINED_SEGMENTED_BUTTON_CONTAINER_HEIGHT, 40.0);
        assert_eq!(OUTLINED_SEGMENTED_BUTTON_CONTAINER_SHAPE, 20.0);
        assert_eq!(OUTLINED_SEGMENTED_BUTTON_OUTLINE_WIDTH, 1.0);
        assert_eq!(OUTLINED_SEGMENTED_BUTTON_MIN_WIDTH, 58.0);
        assert_eq!(OUTLINED_SEGMENTED_BUTTON_LEADING_SPACE, 12.0);
        assert_eq!(OUTLINED_SEGMENTED_BUTTON_TRAILING_SPACE, 12.0);
        assert_eq!(OUTLINED_SEGMENTED_BUTTON_ICON_SIZE, 18.0);
        assert_eq!(OUTLINED_SEGMENTED_BUTTON_ICON_LABEL_SPACE, 8.0);
        assert_eq!(OUTLINED_SEGMENTED_BUTTON_LABEL_OFFSET_UNSELECTED, -13.0);
    }
}
