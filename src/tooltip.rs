//! Material Design 3 tooltips composed from `WaterUI` primitives.

use core::fmt::{self, Debug};
use core::time::Duration;
use waterui_core::OneOf2;

use crate::view_ext::ViewExt as _;
use executor_core::spawn_local;
use hydrolysis_style::theme::{InteractionFocusBinding, TooltipLook};
use nami::Binding;
use nami::{Signal, SignalExt as _, binding};
use native_executor::sleep;
use waterui_accessibility::AccessibilityRole;
use waterui_controls::anchored_overlay::{AnchorEdge, AnchoredOverlay, Clamp, EdgeAlignment};
use waterui_controls::label::{IntoLabel, Label, LabelKind, TitleLabel};
use waterui_core::dynamic::watch;
use waterui_core::handler::{Handler, SharedAction};
use waterui_core::{Environment, Str, View};
use waterui_layout::padding::EdgeInsets;
use waterui_shape::style::Anchor;
use waterui_shape::{CornerRadius, RoundedRectangle, ShapeExt as _};

use crate::color::{InverseOnSurface, InverseSurface, OnSurfaceVariant, Primary, SurfaceContainer};
use crate::elevation::{MaterialElevationLevel, material_elevation};
use crate::semantics::{interaction_chrome_radius, label_plain_text};
use crate::theme::{motion, typography};

const PLAIN_TOOLTIP_CONTAINER_HEIGHT: f32 = 24.0;
const PLAIN_TOOLTIP_MIN_WIDTH: f32 = 28.0;
const PLAIN_TOOLTIP_MAX_WIDTH: f32 = 320.0;
const PLAIN_TOOLTIP_CONTAINER_SHAPE: f32 = 4.0;
const PLAIN_TOOLTIP_TOP_SPACE: f32 = 4.0;
const PLAIN_TOOLTIP_BOTTOM_SPACE: f32 = 4.0;
const PLAIN_TOOLTIP_LEADING_SPACE: f32 = 8.0;
const PLAIN_TOOLTIP_TRAILING_SPACE: f32 = 8.0;
const RICH_TOOLTIP_CONTAINER_SHAPE: f32 = 12.0;
const RICH_TOOLTIP_MAX_WIDTH: f32 = 312.0;
const RICH_TOOLTIP_HORIZONTAL_PADDING: f32 = 16.0;
const RICH_TOOLTIP_TOP_PADDING: f32 = 12.0;
const RICH_TOOLTIP_BOTTOM_PADDING: f32 = 8.0;
const RICH_TOOLTIP_CONTENT_SPACING: f32 = 4.0;
const RICH_TOOLTIP_ACTION_TOP_SPACE: f32 = 8.0;
const RICH_TOOLTIP_ACTION_HEIGHT: f32 = 40.0;
/// `SpacingBetweenTooltipAndAnchor` — Compose Material3 `Tooltip.kt` — the
/// space between a tooltip and its anchor, both plain and rich.
const TOOLTIP_ANCHOR_GAP: f32 = 4.0;
/// `Widget.Material3.Tooltip`'s `android:layout_margin` — the margin
/// material-components-android keeps between a tooltip and the display
/// frame (`TooltipDrawable.calculatePointerOffset`), applied as the window
/// clamp margin.
const TOOLTIP_WINDOW_MARGIN: f32 = 2.0;
/// How long a non-persistent tooltip stays visible after a long-press.
const TOOLTIP_DISMISS_DURATION: Duration = Duration::from_millis(1500);

/// Material Design 3 plain-tooltip look supplied through [`crate::WidgetTheme::tooltip`].
#[must_use]
pub(crate) fn look(_env: &Environment) -> TooltipLook {
    TooltipLook {
        container_color: InverseSurface.into(),
        text_color: InverseOnSurface.into(),
        font: typography::body_small(),
        padding: EdgeInsets::new(
            PLAIN_TOOLTIP_TOP_SPACE,
            PLAIN_TOOLTIP_LEADING_SPACE,
            PLAIN_TOOLTIP_BOTTOM_SPACE,
            PLAIN_TOOLTIP_TRAILING_SPACE,
        ),
        min_width: PLAIN_TOOLTIP_MIN_WIDTH,
        max_width: PLAIN_TOOLTIP_MAX_WIDTH,
        min_height: PLAIN_TOOLTIP_CONTAINER_HEIGHT,
        corner_radius: PLAIN_TOOLTIP_CONTAINER_SHAPE,
        anchor_gap: TOOLTIP_ANCHOR_GAP,
        window_margin: TOOLTIP_WINDOW_MARGIN,
        dismiss_duration: TOOLTIP_DISMISS_DURATION,
        animation: motion::tooltip(),
    }
}

/// A tooltip attached to the target that owns its hover interaction.
pub struct TooltipAnchor<Target, Popup> {
    target: Target,
    popup: Popup,
    rich: bool,
    visibility: TooltipVisibility,
}

impl<Target, Popup> Debug for TooltipAnchor<Target, Popup> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TooltipAnchor")
            .field("rich", &self.rich)
            .finish_non_exhaustive()
    }
}

#[derive(Clone)]
struct TooltipVisibility {
    open: Binding<bool>,
    generation: Binding<u64>,
    target_hovered: Binding<bool>,
    focused: Binding<bool>,
    /// Persistent tooltips stay open until dismissed explicitly, like M3
    /// `TooltipBox(isPersistent = true)` used by rich tooltips.
    persistent: bool,
}

impl TooltipVisibility {
    fn new(persistent: bool) -> Self {
        Self {
            open: binding(false),
            generation: binding(0_u64),
            target_hovered: binding(false),
            focused: binding(false),
            persistent,
        }
    }

    fn next_generation(&self) -> u64 {
        self.generation.with_mut(|generation| {
            *generation = generation.checked_add(1).expect(
                "a u64 generation counter, bumped once per hover or focus change, cannot overflow",
            );
            *generation
        })
    }

    fn cancel_pending(&self) {
        self.next_generation();
    }

    /// Dismisses a non-persistent tooltip after the spec'd 1500ms unless a
    /// newer interaction has superseded it.
    fn schedule_dismiss(&self) {
        let generation = self.next_generation();
        let state = self.clone();
        spawn_local(async move {
            sleep(TOOLTIP_DISMISS_DURATION).await;
            if state.generation.snapshot() == generation && state.open.snapshot() {
                state.open.set(false);
            }
        })
        .detach();
    }

    fn set_target_hovered(&self, hovered: bool) {
        self.target_hovered.set(hovered);
        self.cancel_pending();
        if hovered {
            self.open.set(true);
        } else if !self.persistent {
            self.open.set(false);
        }
    }

    fn long_press(&self) {
        self.cancel_pending();
        self.open.set(true);
        if !self.persistent {
            self.schedule_dismiss();
        }
    }

    fn set_focused(&self, focused: bool) {
        self.focused.set(focused);
        self.cancel_pending();
        if focused {
            self.open.set(true);
        } else if !self.target_hovered.snapshot() && !self.persistent {
            self.open.set(false);
        }
    }

    fn dismiss(&self) {
        self.focused.set(false);
        self.cancel_pending();
        self.open.set(false);
    }
}

impl<Target, Popup> View for TooltipAnchor<Target, Popup>
where
    Target: View + 'static,
    Popup: View + Clone + 'static,
{
    fn body(self, _env: &Environment) -> impl View {
        let target_enter = self.visibility.clone();
        let target_exit = self.visibility.clone();
        let long_press = self.visibility.clone();
        let focus_change = self.visibility.clone();
        let escape = self.visibility.clone();
        let focused: Binding<bool> = binding(false);
        let focus_binding = InteractionFocusBinding::new(&focused)
            .escape_action(SharedAction::new(move |_: Environment| escape.dismiss()));
        let open = self.visibility.open.clone();
        // `is_presented` → scale drives both directions: when `open` goes false
        // the backend keeps the overlay drawn until this transition finishes.
        let popup_scale = open
            .map(|open| if open { 1.0 } else { 0.0 })
            .with(motion::tooltip());
        // Plain tooltips sit above their anchor and flip below; rich tooltips
        // sit below and flip above — `place_anchored_overlay` resolves the
        // flip against the window bounds and `Clamp::Window` keeps the popup
        // inside it, which a layout inside the anchor cannot see.
        let requested_edge = if self.rich {
            AnchorEdge::Bottom
        } else {
            AnchorEdge::Top
        };
        // `placed` is written back with the edge the overlay actually landed
        // on, so the scale transition always grows out of the edge touching
        // the anchor — after a flip, the opposite edge from the requested one.
        let placed: Binding<AnchorEdge> = binding(requested_edge);
        let rich = self.rich;
        let popup = self.popup;
        // `AnchoredOverlay` calls its content builder on every presentation:
        // the scale-in `watch` subtree is rebuilt with it, so a fresh
        // presentation animates in from scratch rather than reviving the
        // previous popup's state.
        let overlay = AnchoredOverlay::new(&open, {
            let placed = placed.clone();
            move || {
                watch(placed.distinct(), {
                    let popup = popup.clone();
                    let popup_scale = popup_scale.clone();
                    move |edge| {
                        popup
                            .clone()
                            .scale_from(popup_scale.clone(), tooltip_scale_origin(edge, rich))
                    }
                })
            }
        })
        .edge(requested_edge)
        .alignment(if rich {
            EdgeAlignment::Start
        } else {
            EdgeAlignment::Center
        })
        .gap(TOOLTIP_ANCHOR_GAP)
        .flip(true)
        .clamp(Clamp::Window {
            margin: TOOLTIP_WINDOW_MARGIN,
        })
        .placed_edge(&placed);

        self.target
            .on_hover_enter(move || target_enter.set_target_hovered(true))
            .on_hover_exit(move || target_exit.set_target_hovered(false))
            .on_long_press(move |_: Environment| {
                long_press.long_press();
            })
            .install(focus_binding)
            .on_change(&focused, move |focused| focus_change.set_focused(focused))
            .anchored_overlay(overlay)
    }
}

/// The transform origin a tooltip scales in and out of — the popup edge
/// touching the anchor, so it grows out of, and shrinks back into, its target
/// whichever side `place_anchored_overlay` put it on.
const fn tooltip_scale_origin(placed: AnchorEdge, rich: bool) -> Anchor {
    let x = match placed {
        AnchorEdge::Leading => 1.0,
        AnchorEdge::Trailing => 0.0,
        _ => {
            if rich {
                0.0
            } else {
                0.5
            }
        }
    };
    let y = match placed {
        AnchorEdge::Top => 1.0,
        AnchorEdge::Bottom => 0.0,
        _ => {
            if rich {
                0.0
            } else {
                0.5
            }
        }
    };
    Anchor::new(x, y)
}

/// A Material Design 3 plain tooltip.
#[derive(Clone)]
pub struct PlainTooltip<S> {
    supporting_text: Label<S>,
    accessibility_label: Str,
}

impl<S: Debug> Debug for PlainTooltip<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PlainTooltip")
            .field("supporting_text", &self.supporting_text)
            .finish_non_exhaustive()
    }
}

impl<S: LabelKind> PlainTooltip<S> {
    /// Creates a plain tooltip with supporting text.
    #[must_use]
    pub fn new<M>(supporting_text: impl IntoLabel<M, Kind = S>) -> Self {
        let supporting_text = supporting_text.into_label();
        let accessibility_label = label_plain_text(&supporting_text);
        Self {
            supporting_text,
            accessibility_label,
        }
    }

    /// Attaches this tooltip to its interactive target.
    #[must_use]
    pub fn for_target<Target>(self, target: Target) -> TooltipAnchor<Target, Self>
    where
        Target: View + 'static,
    {
        TooltipAnchor {
            target,
            popup: self,
            rich: false,
            visibility: TooltipVisibility::new(false),
        }
    }
}

impl<S: LabelKind> View for PlainTooltip<S> {
    fn body(self, _env: &Environment) -> impl View {
        self.supporting_text
            .font(typography::body_small())
            .foreground(InverseOnSurface)
            .padding_with(EdgeInsets::new(
                PLAIN_TOOLTIP_TOP_SPACE,
                PLAIN_TOOLTIP_LEADING_SPACE,
                PLAIN_TOOLTIP_BOTTOM_SPACE,
                PLAIN_TOOLTIP_TRAILING_SPACE,
            ))
            .background(RoundedRectangle::new(PLAIN_TOOLTIP_CONTAINER_SHAPE).fill(InverseSurface))
            .min_width(PLAIN_TOOLTIP_MIN_WIDTH)
            .max_width(PLAIN_TOOLTIP_MAX_WIDTH)
            .min_height(PLAIN_TOOLTIP_CONTAINER_HEIGHT)
            .a11y_label(self.accessibility_label)
            .a11y_role(AccessibilityRole::Group)
    }
}

/// A Material Design 3 rich tooltip.
#[derive(Clone)]
pub struct RichTooltip<S, T, A = TitleLabel> {
    subhead: Label<S>,
    supporting_text: Label<T>,
    accessibility_label: Str,
    action: Option<(Label<A>, SharedAction)>,
}

impl<S: Debug, T: Debug, A: Debug> Debug for RichTooltip<S, T, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RichTooltip")
            .field("subhead", &self.subhead)
            .field("supporting_text", &self.supporting_text)
            .finish_non_exhaustive()
    }
}

impl<S: LabelKind, T: LabelKind> RichTooltip<S, T, TitleLabel> {
    /// Creates a rich tooltip with a subhead and supporting text.
    #[must_use]
    pub fn new<M1, M2>(
        subhead: impl IntoLabel<M1, Kind = S>,
        supporting_text: impl IntoLabel<M2, Kind = T>,
    ) -> Self {
        let subhead = subhead.into_label();
        let supporting_text = supporting_text.into_label();
        let accessibility_label = label_plain_text(&supporting_text);
        Self {
            subhead,
            supporting_text,
            accessibility_label,
            action: None,
        }
    }
}

impl<S, T, A> RichTooltip<S, T, A> {
    /// Adds a Material rich tooltip action.
    #[must_use]
    pub fn action<M, F, Args, NewA: IntoLabel<M>>(
        self,
        label: NewA,
        action: F,
    ) -> RichTooltip<S, T, NewA::Kind>
    where
        F: Handler<Args, ()> + 'static,
    {
        RichTooltip {
            subhead: self.subhead,
            supporting_text: self.supporting_text,
            accessibility_label: self.accessibility_label,
            action: Some((label.into_label(), SharedAction::new(action))),
        }
    }

    /// Attaches this tooltip to its interactive target.
    #[must_use]
    pub fn for_target<Target>(self, target: Target) -> TooltipAnchor<Target, Self>
    where
        Target: View + 'static,
    {
        TooltipAnchor {
            target,
            popup: self,
            rich: true,
            visibility: TooltipVisibility::new(true),
        }
    }
}

impl<S: LabelKind, T: LabelKind, A: LabelKind> View for RichTooltip<S, T, A> {
    fn body(self, _env: &Environment) -> impl View {
        let content = waterui_layout::stack::vstack((
            self.subhead
                .font(typography::title_small())
                .foreground(OnSurfaceVariant),
            self.supporting_text
                .font(typography::body_medium())
                .foreground(OnSurfaceVariant),
            rich_tooltip_action(self.action),
        ))
        .spacing(RICH_TOOLTIP_CONTENT_SPACING)
        .padding_with(EdgeInsets::new(
            RICH_TOOLTIP_TOP_PADDING,
            RICH_TOOLTIP_HORIZONTAL_PADDING,
            RICH_TOOLTIP_BOTTOM_PADDING,
            RICH_TOOLTIP_HORIZONTAL_PADDING,
        ))
        .background(RoundedRectangle::new(CornerRadius::fraction(0.1)).fill(SurfaceContainer));

        // `max_width` sits outside the elevation: a `Frame` resolves to the
        // offered extent (up to its cap), so a cap inside `material_elevation`
        // would inflate the bounds the shadow casts past the painted card.
        // The a11y scope stays inside the frame so the Group node keeps the
        // card's bounds rather than the frame's.
        material_elevation(
            MaterialElevationLevel::LEVEL2,
            RICH_TOOLTIP_CONTAINER_SHAPE,
            content,
        )
        .a11y_label(self.accessibility_label)
        .a11y_role(AccessibilityRole::Group)
        .max_width(RICH_TOOLTIP_MAX_WIDTH)
    }
}

fn rich_tooltip_action<A: LabelKind>(action: Option<(Label<A>, SharedAction)>) -> impl View {
    let Some((label, action)) = action else {
        return OneOf2::A(waterui_layout::stack::hstack(((),)));
    };
    let accessibility_label = label_plain_text(&label);

    OneOf2::B(
        label
            .font(typography::label_large())
            .foreground(Primary)
            .height(RICH_TOOLTIP_ACTION_HEIGHT)
            .padding_with(EdgeInsets::new(
                RICH_TOOLTIP_ACTION_TOP_SPACE,
                0.0,
                0.0,
                0.0,
            ))
            .on_tap(move |env: Environment| {
                action.run(&env);
            })
            .a11y_label(accessibility_label)
            .a11y_role(AccessibilityRole::Button)
            .install(interaction_chrome_radius(Primary, 20.0)),
    )
}

/// Creates a Material Design 3 plain tooltip.
#[must_use]
pub fn plain_tooltip<M, S: IntoLabel<M>>(supporting_text: S) -> PlainTooltip<S::Kind> {
    PlainTooltip::new(supporting_text)
}

/// Creates a Material Design 3 rich tooltip.
#[must_use]
pub fn rich_tooltip<M1, M2, S: IntoLabel<M1>, T: IntoLabel<M2>>(
    subhead: S,
    supporting_text: T,
) -> RichTooltip<S::Kind, T::Kind, TitleLabel> {
    RichTooltip::new(subhead, supporting_text)
}

#[cfg(test)]
mod tests {
    use super::{
        PLAIN_TOOLTIP_CONTAINER_HEIGHT, PLAIN_TOOLTIP_CONTAINER_SHAPE, PLAIN_TOOLTIP_LEADING_SPACE,
        PLAIN_TOOLTIP_TOP_SPACE, RICH_TOOLTIP_CONTAINER_SHAPE, RICH_TOOLTIP_HORIZONTAL_PADDING,
        RICH_TOOLTIP_MAX_WIDTH, TOOLTIP_ANCHOR_GAP, TOOLTIP_DISMISS_DURATION,
        TOOLTIP_WINDOW_MARGIN, TooltipVisibility,
    };
    use core::time::Duration;
    use nami::Signal;

    #[test]
    fn plain_tooltip_tokens_match_compose_plain_tooltip_tokens() {
        assert_eq!(PLAIN_TOOLTIP_CONTAINER_HEIGHT, 24.0);
        assert_eq!(PLAIN_TOOLTIP_CONTAINER_SHAPE, 4.0);
        assert_eq!(PLAIN_TOOLTIP_TOP_SPACE, 4.0);
        assert_eq!(PLAIN_TOOLTIP_LEADING_SPACE, 8.0);
        assert_eq!(TOOLTIP_ANCHOR_GAP, 4.0);
        assert_eq!(TOOLTIP_WINDOW_MARGIN, 2.0);
        assert_eq!(TOOLTIP_DISMISS_DURATION, Duration::from_millis(1500));
    }

    #[test]
    fn plain_tooltip_hover_opens_immediately_and_exit_dismisses() {
        let visibility = TooltipVisibility::new(false);
        visibility.set_target_hovered(true);
        assert!(visibility.open.snapshot());
        visibility.set_target_hovered(false);
        assert!(!visibility.open.snapshot());
    }

    #[test]
    fn rich_tooltip_stays_open_after_hover_exit() {
        let visibility = TooltipVisibility::new(true);
        visibility.set_target_hovered(true);
        assert!(visibility.open.snapshot());
        visibility.set_target_hovered(false);
        assert!(visibility.open.snapshot());
    }

    #[test]
    fn focus_loss_dismisses_plain_tooltip() {
        let visibility = TooltipVisibility::new(false);
        visibility.set_focused(true);
        assert!(visibility.open.snapshot());
        visibility.set_focused(false);
        assert!(!visibility.open.snapshot());
    }

    #[test]
    fn escape_dismisses_even_persistent_tooltip() {
        let visibility = TooltipVisibility::new(true);
        visibility.long_press();
        assert!(visibility.open.snapshot());
        visibility.dismiss();
        assert!(!visibility.open.snapshot());
    }

    #[test]
    fn rich_tooltip_tokens_match_compose_rich_tooltip_tokens() {
        assert_eq!(RICH_TOOLTIP_CONTAINER_SHAPE, 12.0);
        assert_eq!(RICH_TOOLTIP_MAX_WIDTH, 312.0);
        assert_eq!(RICH_TOOLTIP_HORIZONTAL_PADDING, 16.0);
    }

    #[test]
    fn widget_theme_tooltip_look_matches_plain_tooltip_tokens() {
        use crate::{Material3, WidgetTheme as _};

        let env = waterui_core::Environment::new();
        let look = Material3::defaults().tooltip(&env);
        assert_eq!(look.min_height, PLAIN_TOOLTIP_CONTAINER_HEIGHT);
        assert_eq!(look.corner_radius, PLAIN_TOOLTIP_CONTAINER_SHAPE);
        assert_eq!(look.padding.top(), PLAIN_TOOLTIP_TOP_SPACE);
        assert_eq!(look.padding.leading(), PLAIN_TOOLTIP_LEADING_SPACE);
        assert_eq!(look.anchor_gap, TOOLTIP_ANCHOR_GAP);
        assert_eq!(look.window_margin, TOOLTIP_WINDOW_MARGIN);
        assert_eq!(look.dismiss_duration, TOOLTIP_DISMISS_DURATION);
    }
}
