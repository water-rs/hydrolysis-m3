//! The Material 3 table look.
//!
//! Material ships no table component, so these values have no token to
//! match: the `surface` background, the `outline-variant` hairlines and the
//! 56dp header / 52dp row rhythm of the Material data-table spec are
//! `WaterUI`'s own choice.

use hydrolysis_style::draw::kurbo::{Line, Stroke};
use hydrolysis_style::draw::{Draw as _, Paint};
use hydrolysis_style::theme::{Custom, Driven, TableLook, TableMetrics};
use waterui_core::Environment;

use crate::color::{OutlineVariant, Surface};
use crate::controls::button::solid_paint;
use crate::dimensions::{
    TABLE_CELL_HORIZONTAL_PADDING, TABLE_CELL_VERTICAL_INSET, TABLE_HEADER_HEIGHT,
    TABLE_MIN_COLUMN_WIDTH, TABLE_OUTLINE_WIDTH, TABLE_ROW_HEIGHT,
};
use crate::theme::density::MaterialDensity;

/// Minimum density-adjusted height for table headers and rows.
const TABLE_DENSITY_MIN_HEIGHT: f32 = 32.0;
/// Minimum vertical inset a table cell keeps under density compression.
const TABLE_DENSITY_MIN_VERTICAL_INSET: f32 = 4.0;

pub const fn metrics() -> TableMetrics {
    TableMetrics::new(
        TABLE_MIN_COLUMN_WIDTH,
        TABLE_CELL_HORIZONTAL_PADDING,
        TABLE_CELL_VERTICAL_INSET,
        TABLE_HEADER_HEIGHT,
        TABLE_ROW_HEIGHT,
        TABLE_OUTLINE_WIDTH,
    )
}

/// Table layout metrics adjusted for `density`.
#[must_use]
pub const fn metrics_for_density(density: MaterialDensity) -> TableMetrics {
    let base = metrics();
    let header_height = density.adjust_height(base.header_height(), TABLE_DENSITY_MIN_HEIGHT);
    let row_height = density.adjust_height(base.row_height(), TABLE_DENSITY_MIN_HEIGHT);
    let row_delta = row_height - base.row_height();
    let cell_vertical_inset = row_delta
        .mul_add(0.5, base.cell_vertical_inset())
        .max(TABLE_DENSITY_MIN_VERTICAL_INSET);
    TableMetrics::new(
        base.min_column_width(),
        base.cell_horizontal_padding(),
        cell_vertical_inset,
        header_height,
        row_height,
        base.outline_width(),
    )
}

/// The look of a table: `surface` behind the body and the header, cells
/// bordered and columns separated by `outline-variant` hairlines.
pub fn look(env: &Environment) -> TableLook {
    let density = MaterialDensity::from_env(env);
    TableLook::new(
        metrics_for_density(density),
        fill(env),
        fill(env),
        cell_border(env),
        column_separator(env),
    )
}

fn fill(env: &Environment) -> Custom<(), (Driven<Paint>,)> {
    Custom::new((solid_paint(Surface, env),), |recorder, frame, (paint,)| {
        recorder.fill(frame, paint);
    })
}

fn cell_border(env: &Environment) -> Custom<(), (Driven<Paint>,)> {
    Custom::new(
        (solid_paint(OutlineVariant, env),),
        |recorder, frame, (paint,)| {
            recorder.stroke(frame, Stroke::new(f64::from(TABLE_OUTLINE_WIDTH)), paint);
        },
    )
}

/// The line between the two ends of the zero-width rect it draws over.
fn column_separator(env: &Environment) -> Custom<(), (Driven<Paint>,)> {
    Custom::new(
        (solid_paint(OutlineVariant, env),),
        |recorder, frame, (paint,)| {
            recorder.stroke(
                Line::new((frame.x0, frame.y0), (frame.x1, frame.y1)),
                Stroke::new(f64::from(TABLE_OUTLINE_WIDTH)),
                paint,
            );
        },
    )
}

#[cfg(test)]
mod tests {
    use super::metrics;
    use crate::dimensions::{
        TABLE_CELL_HORIZONTAL_PADDING, TABLE_CELL_VERTICAL_INSET, TABLE_HEADER_HEIGHT,
        TABLE_MIN_COLUMN_WIDTH, TABLE_OUTLINE_WIDTH, TABLE_ROW_HEIGHT,
    };

    #[test]
    /// Compose Material 3 ships no table component, so these metrics have no
    /// upstream token to match. They follow the Material data-table spec's
    /// 56dp header / 52dp row rhythm and are `WaterUI`'s own choice.
    fn table_metrics_are_waterui_specific() {
        let metrics = metrics();

        assert_eq!(metrics.min_column_width(), TABLE_MIN_COLUMN_WIDTH);
        assert_eq!(
            metrics.cell_horizontal_padding(),
            TABLE_CELL_HORIZONTAL_PADDING
        );
        assert_eq!(metrics.cell_vertical_inset(), TABLE_CELL_VERTICAL_INSET);
        assert_eq!(metrics.header_height(), TABLE_HEADER_HEIGHT);
        assert_eq!(metrics.row_height(), TABLE_ROW_HEIGHT);
        assert_eq!(metrics.outline_width(), TABLE_OUTLINE_WIDTH);
        assert_eq!(TABLE_MIN_COLUMN_WIDTH, 72.0);
        assert_eq!(TABLE_CELL_HORIZONTAL_PADDING, 32.0);
        assert_eq!(TABLE_CELL_VERTICAL_INSET, 16.0);
        assert_eq!(TABLE_HEADER_HEIGHT, 56.0);
        assert_eq!(TABLE_ROW_HEIGHT, 52.0);
        assert_eq!(TABLE_OUTLINE_WIDTH, 1.0);
    }
}
