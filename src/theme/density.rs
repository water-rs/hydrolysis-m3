//! Material Design 3 density scale and environment overrides.
//!
//! Material Design 3 defines density as uniform `-4dp` height steps below the
//! baseline (`0`, `-1`, `-2`, `-3`). The scale is identical across platforms so
//! a given density produces the same layout metrics everywhere.

use waterui_core::env::Installed;
use waterui_core::plugin::Plugin;
use waterui_core::{Environment, View};

/// Material Design 3 density scale (`0`, `-1`, `-2`, `-3`).
///
/// Each step tighter than [`MaterialDensity::Default`] reduces density-aware
/// component heights by `4dp`, clamped to a per-component floor so labels,
/// icons, and indicators remain legible. Variants are ordered from least dense
/// ([`MaterialDensity::Default`]) to most dense ([`MaterialDensity::Dense`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum MaterialDensity {
    /// Material Design 3 density `0` (`0dp` height delta).
    #[default]
    Default,
    /// Material Design 3 density `-1` (`-4dp` height delta).
    Comfortable,
    /// Material Design 3 density `-2` (`-8dp` height delta).
    Compact,
    /// Material Design 3 density `-3` (`-12dp` height delta).
    Dense,
}

impl MaterialDensity {
    /// Returns the Material Design 3 density step (`0`, `-1`, `-2`, or `-3`).
    #[must_use]
    pub const fn step(self) -> i8 {
        match self {
            Self::Default => 0,
            Self::Comfortable => -1,
            Self::Compact => -2,
            Self::Dense => -3,
        }
    }

    /// Returns the vertical height adjustment in `dp` (`0.0`, `-4.0`, `-8.0`, or `-12.0`).
    ///
    /// Material Design 3 specifies `-4dp` per density step.
    #[must_use]
    pub const fn height_delta(self) -> f32 {
        match self {
            Self::Default => 0.0,
            Self::Comfortable => -4.0,
            Self::Compact => -8.0,
            Self::Dense => -12.0,
        }
    }

    /// Returns the vertical height adjustment in `dp` as `f64` (`0.0`, `-4.0`, `-8.0`, or `-12.0`).
    ///
    /// Material Design 3 specifies `-4dp` per density step.
    #[must_use]
    pub const fn height_delta_f64(self) -> f64 {
        match self {
            Self::Default => 0.0,
            Self::Comfortable => -4.0,
            Self::Compact => -8.0,
            Self::Dense => -12.0,
        }
    }

    /// Applies this density's vertical delta to `base`, floored at `min_height`.
    #[must_use]
    pub const fn adjust_height(self, base: f32, min_height: f32) -> f32 {
        (base + self.height_delta()).max(min_height)
    }

    /// Applies this density's vertical delta to `base` in `f64`, floored at `min_height`.
    #[must_use]
    pub const fn adjust_height_f64(self, base: f64, min_height: f64) -> f64 {
        (base + self.height_delta_f64()).max(min_height)
    }

    /// Reads the active [`MaterialDensity`] from `env`, defaulting to [`MaterialDensity::Default`].
    #[must_use]
    pub fn from_env(env: &Environment) -> Self {
        env.get::<Self>().copied().unwrap_or_default()
    }
}

impl Plugin for MaterialDensity {}

/// Applies a [`MaterialDensity`] override to a view subtree.
///
/// Descendants read the overridden density from the environment without
/// affecting sibling or ancestor views.
pub fn material_density<V: View>(density: MaterialDensity, view: V) -> impl View {
    Installed::new(view, density)
}

/// Extension methods for overriding [`MaterialDensity`] on a view subtree.
pub trait MaterialDensityExt: View + Sized {
    /// Overrides the [`MaterialDensity`] for this view and its descendants.
    fn material_density(self, density: MaterialDensity) -> impl View {
        material_density(density, self)
    }
}

impl<V: View + Sized> MaterialDensityExt for V {}

#[cfg(test)]
mod tests {
    use super::MaterialDensity;
    use waterui_core::Environment;
    use waterui_core::plugin::Plugin as _;

    #[test]
    fn density_steps_and_height_deltas_follow_md3_4dp_scale() {
        let cases = [
            (MaterialDensity::Default, 0_i8, 0.0_f32, 0.0_f64),
            (MaterialDensity::Comfortable, -1, -4.0, -4.0),
            (MaterialDensity::Compact, -2, -8.0, -8.0),
            (MaterialDensity::Dense, -3, -12.0, -12.0),
        ];

        for (density, step, delta_f32, delta_f64) in cases {
            assert_eq!(density.step(), step);
            assert_eq!(density.height_delta(), delta_f32);
            assert_eq!(density.height_delta_f64(), delta_f64);
        }

        assert_eq!(MaterialDensity::default(), MaterialDensity::Default);
        assert!(MaterialDensity::Default < MaterialDensity::Comfortable);
        assert!(MaterialDensity::Comfortable < MaterialDensity::Compact);
        assert!(MaterialDensity::Compact < MaterialDensity::Dense);
    }

    #[test]
    fn adjust_height_applies_delta_and_respects_floor() {
        assert_eq!(MaterialDensity::Default.adjust_height(40.0, 24.0), 40.0);
        assert_eq!(MaterialDensity::Comfortable.adjust_height(40.0, 24.0), 36.0);
        assert_eq!(MaterialDensity::Compact.adjust_height(40.0, 24.0), 32.0);
        assert_eq!(MaterialDensity::Dense.adjust_height(40.0, 24.0), 28.0);
        assert_eq!(MaterialDensity::Dense.adjust_height(32.0, 24.0), 24.0);

        assert_eq!(MaterialDensity::Default.adjust_height_f64(40.0, 24.0), 40.0);
        assert_eq!(
            MaterialDensity::Comfortable.adjust_height_f64(40.0, 24.0),
            36.0
        );
        assert_eq!(MaterialDensity::Compact.adjust_height_f64(40.0, 24.0), 32.0);
        assert_eq!(MaterialDensity::Dense.adjust_height_f64(40.0, 24.0), 28.0);
        assert_eq!(MaterialDensity::Dense.adjust_height_f64(32.0, 24.0), 24.0);
    }

    #[test]
    fn from_env_defaults_and_reads_installed_plugin() {
        let mut env = Environment::new();
        assert_eq!(MaterialDensity::from_env(&env), MaterialDensity::Default);

        MaterialDensity::Compact.install(&mut env);
        assert_eq!(MaterialDensity::from_env(&env), MaterialDensity::Compact);

        MaterialDensity::Dense.install(&mut env);
        assert_eq!(MaterialDensity::from_env(&env), MaterialDensity::Dense);
    }
}
