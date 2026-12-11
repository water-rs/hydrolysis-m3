//! The Material 3 list look: rows, separators, the reorder lift, the
//! trailing controls of an edited list and the swipe-to-dismiss background.

use hydrolysis_style::draw::kurbo::{
    Point, Rect, RoundedRect, RoundedRectRadii, Size, Stroke, Vec2,
};
use hydrolysis_style::draw::{Draw as _, Paint, Shadow as ShadowCast, ShapeData};
use hydrolysis_style::theme::{
    Chrome, CornerShape, Custom, Driven, Inputs, ListControls, ListDividerMetrics, ListGestures,
    ListLook, ListMetrics, ListRowMetrics, ListSectionMetrics, ListSeparatorMode, ListSpec,
    ListStyleMetrics, ListTrailingControlMetrics, Surface,
};
use waterui_controls::list::ListStyle;
use waterui_core::{Environment, contract_violation};
use waterui_graphics::color::Color;

use crate::color::{
    ErrorContainer, OnError, OnErrorContainer, OnSurface, OnSurfaceVariant, Outline,
    OutlineVariant, SecondaryContainer, Surface as SurfaceRole, SurfaceContainer,
    SurfaceContainerLow, TertiaryContainer,
};
use crate::controls::button::{interactive, solid_paint};
use crate::dimensions::{
    LIST_CONTROL_ICON_SIZE, LIST_CONTROL_STATE_LAYER_SIZE, LIST_DELETE_CONTROL_WIDTH,
    LIST_DIVIDER_LEADING_INSET, LIST_DIVIDER_TRAILING_INSET, LIST_GROUPED_SECTION_FOOTER_HEIGHT,
    LIST_GROUPED_SECTION_HEADER_HEIGHT, LIST_HORIZONTAL_INSET, LIST_INSET_HORIZONTAL_INSET,
    LIST_INSET_SECTION_FOOTER_HEIGHT, LIST_INSET_SECTION_HEADER_HEIGHT, LIST_MOVE_CONTROL_WIDTH,
    LIST_MOVE_STATE_LAYER_SIZE, LIST_ONE_LINE_ROW_HEIGHT, LIST_REORDER_THRESHOLD,
    LIST_ROW_DRAG_SLOP, LIST_SECTION_FOOTER_HEIGHT, LIST_SECTION_HEADER_HEIGHT,
    LIST_SIDEBAR_DIVIDER_INSET, LIST_SIDEBAR_ROW_HEIGHT, LIST_SIDEBAR_SECTION_FOOTER_HEIGHT,
    LIST_SIDEBAR_SECTION_HEADER_HEIGHT, LIST_SIDEBAR_VERTICAL_INSET, LIST_SWIPE_DISMISS_THRESHOLD,
    LIST_SWIPE_ICON_EDGE_INSET, LIST_SWIPE_ICON_MIN_SCALE, LIST_SWIPE_ICON_SIZE,
    LIST_TRAILING_CONTROL_SPACING, LIST_TRAILING_CONTROL_VERTICAL_INSET, LIST_VERTICAL_INSET,
    SHAPE_CORNER_LARGE, SHAPE_CORNER_SMALL,
};
use crate::elevation::{MaterialElevationLevel, cast_shadows};
use crate::icon_paths::{self, IconGrid};
use crate::theme::density::MaterialDensity;
use crate::theme::motion;

/// Minimum density-adjusted height for list rows and section bands.
const LIST_DENSITY_MIN_HEIGHT: f32 = 32.0;
/// Minimum vertical inset a list row keeps under density compression.
const LIST_DENSITY_MIN_VERTICAL_INSET: f32 = 2.0;

/// The icon a trailing control draws, over its chrome's frame.
type Icon = Custom<(), (Driven<Paint>,)>;

/// The swipe background's operands: the container's paint, the delete
/// glyph's shape and the glyph's paint.
type SwipeBackground = Custom<
    f64,
    (
        Driven<Paint, f64>,
        Driven<ShapeData, f64>,
        Driven<Paint, f64>,
    ),
>;

/// The lifted row's operands: its level-4 key and ambient shadows, then its
/// container paint.
type LiftedRow = Custom<(), (Driven<ShadowCast>, Driven<ShadowCast>, Driven<Paint>)>;

/// A grouped section band's operands: its surface fill and top/bottom borders.
type GroupedSectionBand = Custom<(), (Driven<Paint>, Driven<Paint>, Driven<Paint>)>;

pub const fn metrics() -> ListMetrics {
    ListMetrics::new(
        ListRowMetrics::new(
            LIST_ONE_LINE_ROW_HEIGHT,
            LIST_HORIZONTAL_INSET,
            LIST_VERTICAL_INSET,
        ),
        ListDividerMetrics::new(LIST_DIVIDER_LEADING_INSET, LIST_DIVIDER_TRAILING_INSET),
        ListTrailingControlMetrics::new(
            LIST_MOVE_CONTROL_WIDTH,
            LIST_DELETE_CONTROL_WIDTH,
            LIST_TRAILING_CONTROL_SPACING,
            LIST_TRAILING_CONTROL_VERTICAL_INSET,
        ),
        ListSectionMetrics::new(LIST_SECTION_HEADER_HEIGHT, LIST_SECTION_FOOTER_HEIGHT),
    )
}

/// Resolves `style` into a known [`ListStyle`], reporting a contract violation
/// on an unknown future variant and falling back to [`ListStyle::Plain`].
fn supported_style(style: ListStyle) -> ListStyle {
    match style {
        ListStyle::Automatic
        | ListStyle::Plain
        | ListStyle::Inset
        | ListStyle::Grouped
        | ListStyle::InsetGrouped
        | ListStyle::Sidebar => style,
        _ => {
            contract_violation!(
                "hydrolysis-m3 does not implement ListStyle {style:?}; drawing ListStyle::Plain"
            );
            ListStyle::Plain
        }
    }
}

/// List layout metrics tailored to `style`.
#[must_use]
pub fn metrics_for_style(style: ListStyle) -> ListMetrics {
    let trailing = ListTrailingControlMetrics::new(
        LIST_MOVE_CONTROL_WIDTH,
        LIST_DELETE_CONTROL_WIDTH,
        LIST_TRAILING_CONTROL_SPACING,
        LIST_TRAILING_CONTROL_VERTICAL_INSET,
    );
    match supported_style(style) {
        ListStyle::Automatic | ListStyle::Plain => metrics(),
        ListStyle::Inset => ListMetrics::new(
            ListRowMetrics::new(
                LIST_ONE_LINE_ROW_HEIGHT,
                LIST_INSET_HORIZONTAL_INSET,
                LIST_VERTICAL_INSET,
            ),
            ListDividerMetrics::new(LIST_INSET_HORIZONTAL_INSET, LIST_INSET_HORIZONTAL_INSET),
            trailing,
            ListSectionMetrics::new(
                LIST_INSET_SECTION_HEADER_HEIGHT,
                LIST_INSET_SECTION_FOOTER_HEIGHT,
            ),
        ),
        ListStyle::Grouped => ListMetrics::new(
            ListRowMetrics::new(
                LIST_ONE_LINE_ROW_HEIGHT,
                LIST_HORIZONTAL_INSET,
                LIST_VERTICAL_INSET,
            ),
            ListDividerMetrics::new(LIST_DIVIDER_LEADING_INSET, 0.0),
            trailing,
            ListSectionMetrics::new(
                LIST_GROUPED_SECTION_HEADER_HEIGHT,
                LIST_GROUPED_SECTION_FOOTER_HEIGHT,
            ),
        ),
        ListStyle::InsetGrouped => ListMetrics::new(
            ListRowMetrics::new(
                LIST_ONE_LINE_ROW_HEIGHT,
                LIST_HORIZONTAL_INSET,
                LIST_VERTICAL_INSET,
            ),
            ListDividerMetrics::new(LIST_DIVIDER_LEADING_INSET, LIST_DIVIDER_TRAILING_INSET),
            trailing,
            ListSectionMetrics::new(
                LIST_GROUPED_SECTION_HEADER_HEIGHT,
                LIST_GROUPED_SECTION_FOOTER_HEIGHT,
            ),
        ),
        ListStyle::Sidebar => ListMetrics::new(
            ListRowMetrics::new(
                LIST_SIDEBAR_ROW_HEIGHT,
                LIST_HORIZONTAL_INSET,
                LIST_SIDEBAR_VERTICAL_INSET,
            ),
            ListDividerMetrics::new(LIST_SIDEBAR_DIVIDER_INSET, LIST_SIDEBAR_DIVIDER_INSET),
            trailing,
            ListSectionMetrics::new(
                LIST_SIDEBAR_SECTION_HEADER_HEIGHT,
                LIST_SIDEBAR_SECTION_FOOTER_HEIGHT,
            ),
        ),
        _ => unreachable!("`supported_style` maps every unimplemented variant to a known one"),
    }
}

/// How a row's swipe and reorder drag are recognised and settle: a swipe
/// dismisses at half the row's width (`SwipeToDismissBoxDefaults`), a
/// reorder steps at a slot's midpoint, a drag starts past the touch slop,
/// and a released row settles on the fast spatial spring.
fn gestures() -> ListGestures {
    ListGestures {
        swipe_threshold: LIST_SWIPE_DISMISS_THRESHOLD,
        reorder_threshold: LIST_REORDER_THRESHOLD,
        slop: LIST_ROW_DRAG_SLOP,
        settle: motion::fast_spatial(),
    }
}

/// Geometry of a list row's background fill.
#[derive(Clone, Copy)]
enum RowShape {
    Clear,
    Rect,
    Rounded(f64),
    Pill,
}

/// Style-specific layout geometry and separator policy for `style`.
#[must_use]
pub fn style_metrics_for(style: ListStyle) -> ListStyleMetrics {
    match supported_style(style) {
        ListStyle::Automatic | ListStyle::Plain => ListStyleMetrics::plain(),
        ListStyle::Inset => ListStyleMetrics {
            outer_horizontal_inset: 16.0,
            corner_radius: SHAPE_CORNER_SMALL,
            inter_section_gap: 0.0,
            row_gap: 0.0,
            default_min_row_height: None,
            separators: ListSeparatorMode::WithinSection,
        },
        ListStyle::Grouped => ListStyleMetrics {
            outer_horizontal_inset: 0.0,
            corner_radius: 0.0,
            inter_section_gap: 12.0,
            row_gap: 0.0,
            default_min_row_height: None,
            separators: ListSeparatorMode::WithinSection,
        },
        ListStyle::InsetGrouped => ListStyleMetrics {
            outer_horizontal_inset: 16.0,
            corner_radius: SHAPE_CORNER_LARGE,
            inter_section_gap: 12.0,
            row_gap: 0.0,
            default_min_row_height: None,
            separators: ListSeparatorMode::WithinSection,
        },
        ListStyle::Sidebar => ListStyleMetrics {
            outer_horizontal_inset: 12.0,
            corner_radius: LIST_SIDEBAR_ROW_HEIGHT * 0.5,
            inter_section_gap: 8.0,
            row_gap: 2.0,
            default_min_row_height: Some(LIST_SIDEBAR_ROW_HEIGHT),
            separators: ListSeparatorMode::None,
        },
        _ => unreachable!("`supported_style` maps every unimplemented variant to a known one"),
    }
}

/// Computes a list row's vertical inset adjusted proportionally for `density`.
pub const fn row_vertical_inset_for_density(
    base_row_height: f32,
    base_vertical_inset: f32,
    density: MaterialDensity,
) -> f32 {
    let adjusted_row_height = density.adjust_height(
        base_row_height,
        LIST_DENSITY_MIN_HEIGHT.min(base_row_height),
    );
    let applied_delta = adjusted_row_height - base_row_height;
    applied_delta
        .mul_add(0.5, base_vertical_inset)
        .max(LIST_DENSITY_MIN_VERTICAL_INSET)
}

/// Adjusts list row and section heights in `base` for `density`.
const fn adjust_metrics_for_density(base: ListMetrics, density: MaterialDensity) -> ListMetrics {
    let base_row = base.one_line_row_height();
    let row_height = density.adjust_height(base_row, LIST_DENSITY_MIN_HEIGHT.min(base_row));
    let vertical_inset = row_vertical_inset_for_density(base_row, base.vertical_inset(), density);
    let base_header = base.section_header_height();
    let base_footer = base.section_footer_height();
    let section_header_height =
        density.adjust_height(base_header, LIST_DENSITY_MIN_HEIGHT.min(base_header));
    let section_footer_height =
        density.adjust_height(base_footer, LIST_DENSITY_MIN_HEIGHT.min(base_footer));
    ListMetrics::new(
        ListRowMetrics::new(row_height, base.horizontal_inset(), vertical_inset),
        ListDividerMetrics::new(base.divider_leading_inset(), base.divider_trailing_inset()),
        ListTrailingControlMetrics::new(
            base.move_control_width(),
            base.delete_control_width(),
            base.trailing_control_spacing(),
            base.trailing_control_vertical_inset(),
        ),
        ListSectionMetrics::new(section_header_height, section_footer_height),
    )
}

/// List layout metrics tailored to `style` and `density`.
#[must_use]
pub fn metrics_for_style_and_density(style: ListStyle, density: MaterialDensity) -> ListMetrics {
    adjust_metrics_for_density(metrics_for_style(style), density)
}

/// Style-specific layout geometry and separator policy for `style` adjusted for `density`.
#[must_use]
pub fn style_metrics_for_density(style: ListStyle, density: MaterialDensity) -> ListStyleMetrics {
    let mut metrics = style_metrics_for(style);
    if matches!(supported_style(style), ListStyle::Sidebar) {
        let row_height = density.adjust_height(LIST_SIDEBAR_ROW_HEIGHT, LIST_DENSITY_MIN_HEIGHT);
        metrics.corner_radius = row_height * 0.5;
        metrics.default_min_row_height = Some(row_height);
    }
    metrics
}

/// The look of a list in `spec`.
///
/// - `Automatic` / `Plain`: `surface` rows with `outline` dividers
///   (`md.comp.list.divider`).
/// - `Inset`: `surface-container-low` rows at `corner-small` (8dp) inset 16dp
///   from the edges with `outline-variant` within-section dividers.
/// - `Grouped`: `surface-container` backdrop, edge-to-edge `surface` section
///   bands framed by 1dp `outline-variant` hairlines, and `outline-variant`
///   within-section dividers.
/// - `InsetGrouped`: `surface-container` backdrop, 16dp-inset `surface`
///   section cards rounded at `corner-large` (16dp) with a 1dp
///   `outline-variant` outline, and `outline-variant` within-section dividers.
/// - `Sidebar`: `surface-container-low` navigation-drawer backdrop, compact
///   48dp rows, no dividers, and full-pill `secondary-container` active
///   indicators (`md.comp.navigation-drawer.active-indicator.*`).
///
/// The row a reorder drag lifts is a tertiary-container item at corner-large
/// casting level 4 (`md.comp.list.reorder.list-item`); a swipe uncovers the
/// error container with a delete glyph.
pub fn look(spec: ListSpec, env: &Environment) -> ListLook {
    let style = supported_style(spec.style());
    let density = MaterialDensity::from_env(env);
    let (row_color, row_shape, separator_color): (Color, RowShape, Color) = match style {
        ListStyle::Automatic | ListStyle::Plain => {
            (SurfaceRole.into(), RowShape::Rect, Outline.into())
        }
        ListStyle::Inset => (
            SurfaceContainerLow.into(),
            RowShape::Rounded(f64::from(SHAPE_CORNER_SMALL)),
            OutlineVariant.into(),
        ),
        ListStyle::Grouped | ListStyle::InsetGrouped | ListStyle::Sidebar => {
            (Color::transparent(), RowShape::Clear, OutlineVariant.into())
        }
        _ => unreachable!("`supported_style` maps every unimplemented variant to a known one"),
    };
    let mut list_look = ListLook::new(
        metrics_for_style_and_density(style, density),
        gestures(),
        row_surface(row_color, row_shape, env),
        fill(separator_color, env),
        ListControls {
            move_up: move_half(Half::Upper, env),
            move_down: move_half(Half::Lower, env),
            delete: delete_control(env),
        },
    )
    .style_metrics(style_metrics_for_density(style, density))
    .lifted_row(lifted_row(env))
    .swipe_background(swipe_background(env));

    match style {
        ListStyle::Grouped => {
            list_look = list_look
                .backdrop(fill(SurfaceContainer, env))
                .section_card(grouped_section_band(env));
        }
        ListStyle::InsetGrouped => {
            list_look = list_look
                .backdrop(fill(SurfaceContainer, env))
                .section_card(inset_grouped_card(env));
        }
        ListStyle::Sidebar => {
            list_look = list_look
                .backdrop(fill(SurfaceContainerLow, env))
                .selected_row(row_surface(SecondaryContainer, RowShape::Pill, env));
        }
        ListStyle::Automatic | ListStyle::Plain | ListStyle::Inset => {}
        _ => unreachable!("`supported_style` maps every unimplemented variant to a known one"),
    }

    list_look
}

/// Edge-to-edge `surface` section band with 1dp `outline-variant` top and
/// bottom hairlines for `ListStyle::Grouped`.
fn grouped_section_band(env: &Environment) -> GroupedSectionBand {
    Custom::new(
        (
            solid_paint(SurfaceRole, env),
            solid_paint(OutlineVariant, env),
            solid_paint(OutlineVariant, env),
        ),
        |recorder, frame, (surface, top_border, bottom_border)| {
            recorder.fill(frame, surface);
            let top = Rect::new(frame.x0, frame.y0, frame.x1, (frame.y0 + 1.0).min(frame.y1));
            let bottom = Rect::new(frame.x0, (frame.y1 - 1.0).max(frame.y0), frame.x1, frame.y1);
            recorder.fill(top, top_border);
            recorder.fill(bottom, bottom_border);
        },
    )
}

/// Rounded `corner-large` (16dp) `surface` section card with a 1dp
/// `outline-variant` border for `ListStyle::InsetGrouped`.
fn inset_grouped_card(env: &Environment) -> Custom<(), (Driven<Paint>, Driven<Paint>)> {
    Custom::new(
        (
            solid_paint(SurfaceRole, env),
            solid_paint(OutlineVariant, env),
        ),
        |recorder, frame, (surface, border)| {
            let radius = f64::from(SHAPE_CORNER_LARGE);
            let card = RoundedRect::from_rect(frame, RoundedRectRadii::from_single_radius(radius));
            recorder.fill(card, surface);
            let inset_rect = frame.inflate(-0.5, -0.5);
            let stroke_card = RoundedRect::from_rect(
                inset_rect,
                RoundedRectRadii::from_single_radius((radius - 0.5).max(0.0)),
            );
            recorder.stroke(stroke_card, Stroke::new(1.0), border);
        },
    )
}

/// A part filling its frame in `shape` with `color`.
fn row_surface(
    color: impl Into<Color>,
    shape: RowShape,
    env: &Environment,
) -> Custom<(), (Driven<Paint>,)> {
    Custom::new(
        (solid_paint(color, env),),
        move |recorder, frame, (paint,)| match shape {
            RowShape::Clear => {}
            RowShape::Rect => recorder.fill(frame, paint),
            RowShape::Rounded(radius) => recorder.fill(
                RoundedRect::from_rect(frame, RoundedRectRadii::from_single_radius(radius)),
                paint,
            ),
            RowShape::Pill => recorder.fill(
                RoundedRect::from_rect(
                    frame,
                    RoundedRectRadii::from_single_radius(frame.height() * 0.5),
                ),
                paint,
            ),
        },
    )
}

/// A part filling its frame with `color`.
fn fill(color: impl Into<Color>, env: &Environment) -> Custom<(), (Driven<Paint>,)> {
    Custom::new((solid_paint(color, env),), |recorder, frame, (paint,)| {
        recorder.fill(frame, paint);
    })
}

/// Which half of the reorder grip's control a chrome covers.
#[derive(Clone, Copy)]
enum Half {
    Upper,
    Lower,
}

/// The reorder grip's half: Material's `drag_handle` icon on the bare row,
/// centred on the seam between the halves.
///
/// Each half draws the whole icon, so a row at the list's boundary, which
/// has one half only, still shows the complete grip; where both exist the
/// two draws coincide. Material gives a list's trailing affordance an icon
/// and a state layer, not a bordered container of its own: an outlined box
/// would read as a stepper control rather than something to drag. The
/// halves touch, so each takes touches only inside its own rect, and its
/// circular state layer hugs the seam.
fn move_half(half: Half, env: &Environment) -> Chrome {
    let alignment_y = match half {
        Half::Upper => 1.0,
        Half::Lower => 0.0,
    };
    let side = f64::from(LIST_MOVE_STATE_LAYER_SIZE);
    control(
        OnSurface,
        Size::new(side, side),
        Vec2::new(0.5, alignment_y),
    )
    .hit(motion::hit_region().minimum(Size::ZERO))
    .custom(icon(
        OnSurfaceVariant,
        move |frame| {
            let seam = match half {
                Half::Upper => frame.y1,
                Half::Lower => frame.y0,
            };
            icon_paths::drag_handle(IconGrid::centered(
                Point::new(frame.center().x, seam),
                LIST_CONTROL_ICON_SIZE,
            ))
        },
        env,
    ))
}

/// The delete affordance: Material's `delete` icon tinted `error`.
///
/// A solid error-coloured slab was never the Material treatment: the row
/// keeps its own surface and the destructive action is carried by the
/// icon's colour.
fn delete_control(env: &Environment) -> Chrome {
    let side = LIST_CONTROL_STATE_LAYER_SIZE;
    control(OnError, Size::new(side, side), Vec2::new(0.5, 0.5)).custom(icon(
        crate::color::Error,
        |frame| icon_paths::delete(IconGrid::centered(frame.center(), LIST_CONTROL_ICON_SIZE)),
        env,
    ))
}

/// A trailing control's chrome: no container, a circular state layer of
/// `size` in `layer`, placed at `alignment` in the control's rect, with the
/// Material ripple, focus indicator and touch target.
fn control(layer: impl Into<Color>, size: Size, alignment: Vec2) -> Chrome {
    interactive(Surface::clear(CornerShape::full()), layer.into()).sized(size, alignment)
}

/// A control's icon, `shape` over its frame, filled with `color`.
fn icon(
    color: impl Into<Color>,
    shape: impl Fn(Rect) -> hydrolysis_style::draw::kurbo::BezPath + 'static,
    env: &Environment,
) -> Icon {
    Custom::new(
        (solid_paint(color, env),),
        move |recorder, frame, (paint,)| {
            recorder.fill(shape(frame), paint);
        },
    )
}

/// Lifted treatment for a row being dragged to a new position:
/// `md.comp.list.reorder.list-item` — a tertiary-container item at
/// corner-large casting the dragged item's level-4 elevation.
fn lifted_row(env: &Environment) -> LiftedRow {
    let (key, ambient) = cast_shadows(MaterialElevationLevel::LEVEL4, env);
    Custom::new(
        (key, ambient, solid_paint(TertiaryContainer, env)),
        |recorder, frame, (key, ambient, paint)| {
            let shape = RoundedRect::from_rect(
                frame,
                RoundedRectRadii::from_single_radius(f64::from(SHAPE_CORNER_LARGE)),
            );
            recorder.shadow(shape, key);
            recorder.shadow(shape, ambient);
            recorder.fill(shape, paint);
        },
    )
}

/// Background revealed behind a row being swiped away: the error
/// container, with a delete glyph pinned to the edge the row is
/// uncovering.
///
/// The glyph grows in with the swipe's progress, so crossing the dismiss
/// threshold is legible before the finger lifts.
fn swipe_background(env: &Environment) -> SwipeBackground {
    Custom::new(
        (
            solid_paint(ErrorContainer, env),
            Driven::new(|inputs: &Inputs<'_, f64>| {
                ShapeData::of(&swipe_glyph(inputs.frame, *inputs.value))
            }),
            solid_paint(OnErrorContainer, env),
        ),
        |recorder, frame, (container, glyph, paint)| {
            recorder.fill(frame, container);
            recorder.fill(glyph, paint);
        },
    )
}

/// The swipe's delete glyph on `frame` at `progress`, negative while the row
/// travels toward the physical left edge, which uncovers the right one.
///
/// The glyph grows from a reduced size to full as the swipe approaches its
/// threshold.
fn swipe_glyph(frame: Rect, progress: f64) -> hydrolysis_style::draw::kurbo::BezPath {
    let inset = LIST_SWIPE_ICON_EDGE_INSET + LIST_SWIPE_ICON_SIZE / 2.0;
    let center_x = if progress < 0.0 {
        frame.x1 - inset
    } else {
        frame.x0 + inset
    };
    let scale = (1.0 - LIST_SWIPE_ICON_MIN_SCALE)
        .mul_add(progress.abs().clamp(0.0, 1.0), LIST_SWIPE_ICON_MIN_SCALE);
    icon_paths::delete(IconGrid::centered(
        Point::new(center_x, frame.center().y),
        LIST_SWIPE_ICON_SIZE * scale,
    ))
}

#[cfg(test)]
mod tests {
    use super::{gestures, metrics, swipe_glyph};
    use crate::dimensions::{
        LIST_DELETE_CONTROL_WIDTH, LIST_DIVIDER_LEADING_INSET, LIST_DIVIDER_TRAILING_INSET,
        LIST_HORIZONTAL_INSET, LIST_MOVE_CONTROL_WIDTH, LIST_MOVE_STATE_LAYER_SIZE,
        LIST_ONE_LINE_ROW_HEIGHT, LIST_SECTION_FOOTER_HEIGHT, LIST_SECTION_HEADER_HEIGHT,
        LIST_TRAILING_CONTROL_SPACING, LIST_TRAILING_CONTROL_VERTICAL_INSET, LIST_VERTICAL_INSET,
    };
    use hydrolysis_style::draw::kurbo::{Rect, Shape as _};

    #[test]
    fn list_metrics_match_compose_list_tokens() {
        let metrics = metrics();

        assert_eq!(metrics.one_line_row_height(), LIST_ONE_LINE_ROW_HEIGHT);
        assert_eq!(metrics.horizontal_inset(), LIST_HORIZONTAL_INSET);
        assert_eq!(metrics.vertical_inset(), LIST_VERTICAL_INSET);
        assert_eq!(metrics.divider_leading_inset(), LIST_DIVIDER_LEADING_INSET);
        assert_eq!(
            metrics.divider_trailing_inset(),
            LIST_DIVIDER_TRAILING_INSET
        );
        assert_eq!(metrics.move_control_width(), LIST_MOVE_CONTROL_WIDTH);
        assert_eq!(metrics.delete_control_width(), LIST_DELETE_CONTROL_WIDTH);
        assert_eq!(
            metrics.trailing_control_spacing(),
            LIST_TRAILING_CONTROL_SPACING
        );
        assert_eq!(
            metrics.trailing_control_vertical_inset(),
            LIST_TRAILING_CONTROL_VERTICAL_INSET
        );
        assert_eq!(metrics.section_header_height(), LIST_SECTION_HEADER_HEIGHT);
        assert_eq!(metrics.section_footer_height(), LIST_SECTION_FOOTER_HEIGHT);
        assert_eq!(LIST_ONE_LINE_ROW_HEIGHT, 56.0);
        assert_eq!(LIST_HORIZONTAL_INSET, 16.0);
        assert_eq!(LIST_VERTICAL_INSET, 10.0);
        assert_eq!(LIST_DIVIDER_LEADING_INSET, 16.0);
        assert_eq!(LIST_DIVIDER_TRAILING_INSET, 16.0);
        assert_eq!(LIST_MOVE_CONTROL_WIDTH, 48.0);
        assert_eq!(LIST_DELETE_CONTROL_WIDTH, 48.0);
        assert_eq!(LIST_TRAILING_CONTROL_SPACING, 8.0);
        assert_eq!(LIST_TRAILING_CONTROL_VERTICAL_INSET, 4.0);
        assert_eq!(LIST_SECTION_HEADER_HEIGHT, 48.0);
        assert_eq!(LIST_SECTION_FOOTER_HEIGHT, 40.0);
    }

    /// The renderer's constants before the look carried them: a swipe
    /// dismisses at half a row, a reorder steps at a slot's midpoint, a
    /// drag starts past 8 points.
    #[test]
    fn gestures_keep_the_renderers_thresholds() {
        let gestures = gestures();

        assert_eq!(gestures.swipe_threshold, 0.5);
        assert_eq!(gestures.reorder_threshold, 0.5);
        assert_eq!(gestures.slop, 8.0);
    }

    /// A one-line row's 48dp move control splits into halves whose circles
    /// are the half's inscribed one.
    #[test]
    fn move_half_state_layer_is_half_a_one_line_controls_height() {
        assert_eq!(LIST_MOVE_STATE_LAYER_SIZE, 24.0);
    }

    /// The glyph sits on the edge the row uncovers: the right one while the
    /// row travels left, the left one while it travels right.
    #[test]
    fn swipe_glyph_follows_the_uncovered_edge() {
        let frame = Rect::new(0.0, 0.0, 300.0, 56.0);

        assert!(swipe_glyph(frame, -1.0).bounding_box().x0 > frame.center().x);
        assert!(swipe_glyph(frame, 1.0).bounding_box().x1 < frame.center().x);
    }

    /// The glyph grows as the swipe nears its threshold.
    #[test]
    fn swipe_glyph_grows_with_progress() {
        let frame = Rect::new(0.0, 0.0, 300.0, 56.0);

        assert!(
            swipe_glyph(frame, 1.0).bounding_box().width()
                > swipe_glyph(frame, 0.1).bounding_box().width()
        );
    }

    /// Each `ListStyle` produces distinct Material 3 metrics, style geometry,
    /// and chrome parts.
    #[test]
    fn list_styles_differentiate_metrics_and_chrome() {
        use super::{look, metrics_for_style};
        use crate::dimensions::{LIST_SIDEBAR_ROW_HEIGHT, SHAPE_CORNER_LARGE, SHAPE_CORNER_SMALL};
        use hydrolysis_style::Style as _;
        use hydrolysis_style::theme::{ListSeparatorMode, ListSpec, ListStyleMetrics};
        use waterui_controls::list::ListStyle;
        use waterui_core::Environment;
        use waterui_core::layout::LayoutDirection;

        let mut env = Environment::new();
        crate::Material3::defaults().install_tokens(&mut env);

        let plain = look(
            ListSpec::new(LayoutDirection::LeftToRight).with_style(ListStyle::Plain),
            &env,
        );
        let automatic = look(
            ListSpec::new(LayoutDirection::LeftToRight).with_style(ListStyle::Automatic),
            &env,
        );
        assert_eq!(plain.metrics(), automatic.metrics());
        assert_eq!(plain.metrics(), metrics());
        assert_eq!(plain.get_style_metrics(), Some(ListStyleMetrics::plain()));
        assert!(!plain.has_backdrop());
        assert!(!plain.has_section_card());
        assert!(!plain.has_selected_row());

        let inset = look(
            ListSpec::new(LayoutDirection::LeftToRight).with_style(ListStyle::Inset),
            &env,
        );
        assert!(inset.metrics().horizontal_inset() > plain.metrics().horizontal_inset());
        assert_eq!(inset.metrics(), metrics_for_style(ListStyle::Inset));
        let inset_style = inset.get_style_metrics().expect("inset style metrics");
        assert_eq!(inset_style.outer_horizontal_inset, 16.0);
        assert_eq!(inset_style.corner_radius, SHAPE_CORNER_SMALL);
        assert_eq!(inset_style.separators, ListSeparatorMode::WithinSection);

        let grouped = look(
            ListSpec::new(LayoutDirection::LeftToRight).with_style(ListStyle::Grouped),
            &env,
        );
        assert_eq!(grouped.metrics().divider_trailing_inset(), 0.0);
        assert!(
            grouped.metrics().section_header_height() < plain.metrics().section_header_height()
        );
        assert!(grouped.has_backdrop());
        assert!(grouped.has_section_card());
        let grouped_style = grouped.get_style_metrics().expect("grouped style metrics");
        assert_eq!(grouped_style.inter_section_gap, 12.0);
        assert_eq!(grouped_style.separators, ListSeparatorMode::WithinSection);

        let inset_grouped = look(
            ListSpec::new(LayoutDirection::LeftToRight).with_style(ListStyle::InsetGrouped),
            &env,
        );
        assert_eq!(
            inset_grouped.metrics().divider_trailing_inset(),
            LIST_DIVIDER_TRAILING_INSET
        );
        assert!(
            inset_grouped.metrics().section_header_height()
                < plain.metrics().section_header_height()
        );
        assert!(inset_grouped.has_backdrop());
        assert!(inset_grouped.has_section_card());
        let ig_style = inset_grouped
            .get_style_metrics()
            .expect("inset-grouped style metrics");
        assert_eq!(ig_style.outer_horizontal_inset, 16.0);
        assert_eq!(ig_style.corner_radius, SHAPE_CORNER_LARGE);
        assert_eq!(ig_style.inter_section_gap, 12.0);
        assert_eq!(ig_style.separators, ListSeparatorMode::WithinSection);

        let sidebar = look(
            ListSpec::new(LayoutDirection::LeftToRight).with_style(ListStyle::Sidebar),
            &env,
        );
        assert!(sidebar.metrics().one_line_row_height() < plain.metrics().one_line_row_height());
        assert!(sidebar.metrics().vertical_inset() < plain.metrics().vertical_inset());
        assert!(
            sidebar.metrics().section_footer_height() < plain.metrics().section_footer_height()
        );
        assert!(sidebar.has_backdrop());
        assert!(sidebar.has_selected_row());
        let sidebar_style = sidebar.get_style_metrics().expect("sidebar style metrics");
        assert_eq!(sidebar_style.outer_horizontal_inset, 12.0);
        assert_eq!(sidebar_style.corner_radius, LIST_SIDEBAR_ROW_HEIGHT * 0.5);
        assert_eq!(
            sidebar_style.default_min_row_height,
            Some(LIST_SIDEBAR_ROW_HEIGHT)
        );
        assert_eq!(sidebar_style.separators, ListSeparatorMode::None);
    }
}
