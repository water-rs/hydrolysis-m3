use core::time::Duration;

use hydrolysis_style::theme::SnackbarLook;
use waterui_animation::animation::Animation;
use waterui_core::Environment;
use waterui_layout::padding::EdgeInsets;

use crate::color::{InverseOnSurface, InversePrimary, InverseSurface};
use crate::elevation::{MaterialElevationLevel, shadows_for_level};
use crate::theme::typography;

const SNACKBAR_HORIZONTAL_PADDING: f32 = 16.0;
const SNACKBAR_VERTICAL_PADDING: f32 = 12.0;
const SNACKBAR_VIEWPORT_PADDING: f32 = 16.0;
const SNACKBAR_CONTENT_SPACING: f32 = 12.0;
const SNACKBAR_MIN_WIDTH: f32 = 288.0;
const SNACKBAR_MAX_WIDTH: f32 = 568.0;
const SNACKBAR_ACTION_TRAILING_PADDING: f32 = 8.0;
const SNACKBAR_SINGLE_LINE_HEIGHT: f32 = 48.0;
const SNACKBAR_STACK_GAP: f32 = 8.0;
/// `IconButtonTokens.IconSize` — the size Compose draws `Icons.Filled.Close` at
/// in the snackbar's `dismissAction` slot.
const SNACKBAR_CLOSE_ICON_SIZE: f32 = 24.0;
/// `IconButtonTokens.StateLayerSize` — the size Compose's `IconButton` measures.
const SNACKBAR_CLOSE_STATE_LAYER_SIZE: f32 = 40.0;
const SNACKBAR_CORNER_RADIUS: f32 = 4.0;
const SNACKBAR_MOTION_OFFSET_Y: f32 = 20.0;

#[must_use]
pub fn look(_env: &Environment) -> SnackbarLook {
    // `SnackbarTokens.ContainerElevation` is `ElevationTokens.Level3`.
    let (key, ambient) = shadows_for_level(MaterialElevationLevel::LEVEL3);
    SnackbarLook {
        container_color: InverseSurface.into(),
        supporting_text_color: InverseOnSurface.into(),
        action_label_color: InversePrimary.into(),
        supporting_text_font: typography::body_medium(),
        action_label_font: typography::label_large(),
        content_padding: EdgeInsets::symmetric(
            SNACKBAR_VERTICAL_PADDING,
            SNACKBAR_HORIZONTAL_PADDING,
        ),
        viewport_padding: EdgeInsets::all(SNACKBAR_VIEWPORT_PADDING),
        content_spacing: SNACKBAR_CONTENT_SPACING,
        min_width: SNACKBAR_MIN_WIDTH,
        max_width: SNACKBAR_MAX_WIDTH,
        action_trailing_padding: SNACKBAR_ACTION_TRAILING_PADDING,
        close_icon_size: SNACKBAR_CLOSE_ICON_SIZE,
        close_state_layer_size: SNACKBAR_CLOSE_STATE_LAYER_SIZE,
        single_line_min_height: SNACKBAR_SINGLE_LINE_HEIGHT,
        stack_gap: SNACKBAR_STACK_GAP,
        corner_radius: SNACKBAR_CORNER_RADIUS,
        background_glass: None,
        shadow_color: key.color,
        shadow_radius: key.radius,
        shadow_offset_y: key.offset_y,
        ambient_shadow_color: ambient.color,
        ambient_shadow_radius: ambient.radius,
        ambient_shadow_offset_y: ambient.offset_y,
        motion_offset_y: SNACKBAR_MOTION_OFFSET_Y,
        enter_animation: Animation::bezier(Duration::from_millis(250), 0.0, 0.0, 0.0, 1.0),
        exit_animation: Animation::bezier(Duration::from_millis(250), 0.0, 0.0, 0.0, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use core::time::Duration;

    use waterui_animation::animation::Animation;
    use waterui_core::Environment;

    use super::{
        SNACKBAR_CORNER_RADIUS, SNACKBAR_HORIZONTAL_PADDING, SNACKBAR_SINGLE_LINE_HEIGHT, look,
    };

    #[test]
    fn snackbar_look_matches_compose_snackbar_tokens() {
        let look = look(&Environment::new());

        assert_eq!(look.content_padding.leading(), SNACKBAR_HORIZONTAL_PADDING);
        assert_eq!(look.content_padding.trailing(), SNACKBAR_HORIZONTAL_PADDING);
        assert_eq!(look.single_line_min_height, SNACKBAR_SINGLE_LINE_HEIGHT);
        assert_eq!(look.corner_radius, SNACKBAR_CORNER_RADIUS);
        assert!(look.background_glass.is_none());
        assert_eq!(look.shadow_radius, 5.0);
        assert_eq!(look.shadow_offset_y, 1.25);
        assert_eq!(look.ambient_shadow_radius, 1.5);
        assert_eq!(look.ambient_shadow_offset_y, 0.3333);
        assert_eq!(
            look.enter_animation,
            Animation::bezier(Duration::from_millis(250), 0.0, 0.0, 0.0, 1.0)
        );
    }
}
