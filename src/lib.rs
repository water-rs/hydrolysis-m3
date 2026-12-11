#![cfg_attr(
    test,
    allow(clippy::float_cmp, reason = "tests assert exact widget-metric values")
)]
//! Material Design 3 widget metrics and drawing primitives.
//!
//! This crate is a style package: [`Material3`] implements the
//! widget chrome contract from `hydrolysis_style::theme` and the
//! [`hydrolysis_style::Style`] contract the rendered Hydrolysis runtime is
//! constructed with — `hydrolysis::run(app, Material3::defaults())`.

pub mod button_group;
pub mod chip;
pub mod color;
pub mod drag_handle;
pub mod elevation;
pub mod fab;
pub mod fab_menu;
pub mod icon_button;
pub mod material_badge;
pub mod material_card;
pub mod material_divider;
#[cfg(feature = "list")]
pub mod material_list;
#[cfg(feature = "menu")]
pub mod material_menu;
#[cfg(feature = "navigation")]
pub mod material_navigation;
pub mod material_snackbar;
#[cfg(feature = "navigation")]
pub mod material_tabs;
pub mod navigation_bar;
pub mod navigation_drawer;
pub mod navigation_rail;
pub mod segmented_button;
pub mod toolbar;
pub mod tooltip;

#[cfg(test)]
mod layout_test_support;

mod action;
mod controls;
mod icon_paths;
mod icons;
mod layout;
pub mod material_shapes;
#[cfg(feature = "navigation")]
mod navigation;
mod semantics;
pub mod split_button;
mod theme;
mod view_ext;

#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub(crate) use controls::input;
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub(crate) use controls::picker;
#[cfg(feature = "picker")]
pub(crate) use controls::radio;
#[cfg(feature = "picker")]
pub(crate) use controls::segmented;
#[cfg(feature = "slider")]
pub(crate) use controls::slider;
#[cfg(feature = "stepper")]
pub(crate) use controls::stepper;
#[cfg(feature = "toggle")]
pub(crate) use controls::toggle;
pub(crate) use controls::{button, progress};

#[cfg(feature = "list")]
pub(crate) use layout::list;
#[cfg(feature = "menu")]
pub(crate) use layout::menu;
#[cfg(feature = "table")]
pub(crate) use layout::table;
pub(crate) use layout::{badge, card, code, dialog, scroll, sheet, snackbar};

#[cfg(feature = "navigation")]
pub(crate) use navigation::{navigation as navigation_chrome, tabs};
pub(crate) use theme::dimensions;

use core::cell::OnceCell;
use hydrolysis_style::draw::BlendSpace;
#[cfg(feature = "toggle")]
use hydrolysis_style::draw::WorkingColor;

pub use hydrolysis_style::theme::{
    BadgeLook, BadgeMetrics, ButtonLook, ButtonSpec, CardLayout, CardLook, CodeLook, CodeMetrics,
    DialogLook, FloatingElevation, FloatingLook, FloatingOverride, FloatingStyle, IndicatorLook,
    InteractionFocusBinding, LinearProgressLook, ModalInteraction, ProgressSpec,
    ScrollIndicatorLook, SheetLook, SnackbarLook, TooltipLook, WidgetTheme,
};
#[cfg(feature = "toggle")]
pub use hydrolysis_style::theme::{CheckboxLook, SwitchLook, ToggleSpec};
#[cfg(any(
    feature = "text-field",
    feature = "secure-field",
    feature = "date-picker",
    feature = "color-picker"
))]
pub use hydrolysis_style::theme::{
    InputFieldMetrics, TextCaretMotion, TextFieldLook, TextFieldSpec,
};
#[cfg(feature = "list")]
pub use hydrolysis_style::theme::{
    ListDividerMetrics, ListLook, ListMetrics, ListRowMetrics, ListSectionMetrics,
    ListSeparatorMode, ListSpec, ListStyleMetrics, ListTrailingControlMetrics,
};
#[cfg(feature = "menu")]
pub use hydrolysis_style::theme::{MenuLook, MenuSpec};
#[cfg(any(feature = "picker", feature = "date-picker"))]
pub use hydrolysis_style::theme::{MenuPickerLook, PickerSpec};
#[cfg(feature = "navigation")]
pub use hydrolysis_style::theme::{
    NavigationBarLook, NavigationMetrics, NavigationMotion, NavigationSpec, TabItemGeometry,
    TabItemLayout, TabsLook, TabsMetrics, TabsSpec,
};
#[cfg(feature = "picker")]
pub use hydrolysis_style::theme::{
    RadioGroupLook, SegmentedLook, SegmentedSpec, WheelPickerLayout, WheelPickerLook,
};
#[cfg(feature = "slider")]
pub use hydrolysis_style::theme::{SliderLook, SliderSpec};
#[cfg(feature = "stepper")]
pub use hydrolysis_style::theme::{StepperLook, StepperSpec};
#[cfg(feature = "table")]
pub use hydrolysis_style::theme::{TableLook, TableMetrics};
use nami::{Computed, Signal};
use waterui_controls::card::CardStyle;
use waterui_controls::theme::{self as waterui_theme, ColorScheme, ColorSettings, Theme};
use waterui_core::{Environment, plugin::Plugin as _};

pub use button_group::{
    ButtonGroup, ConnectedButton, ConnectedButtonGroup, GroupButton, button_group,
    connected_button, connected_button_group, group_button,
};
pub use chip::{
    AssistChip, FilterChip, InputChip, OutlinedChip, SuggestionChip, assist_chip, filter_chip,
    input_chip, suggestion_chip,
};
pub use drag_handle::{VerticalDragHandle, vertical_drag_handle};
pub use elevation::{MaterialElevation, MaterialElevationLevel, material_elevation};
pub use fab::{
    ExtendedFab, Fab, FabSize, FabSizeTokens, FabVariantTokens, PrimaryFab, SecondaryFab,
    SurfaceFab, TertiaryFab, extended_fab, fab,
};
pub use fab_menu::{FabMenuItem, FloatingActionButtonMenu, fab_menu, fab_menu_item};
pub use icon_button::{
    FilledIconButton, FilledTonalIconButton, IconButton, IconButtonSize, IconButtonSizeTokens,
    IconButtonVariantTokens, OutlinedIconButton, SelectedOutlinedIconButton,
    SelectedStandardIconButton, StandardIconButton, filled_icon_button, filled_tonal_icon_button,
    icon_button, outlined_icon_button,
};
pub use material_badge::{MaterialBadge, material_badge};
pub use material_card::{MaterialCard, material_card};
pub use material_color_utils::dynamic::{
    color_spec::{Platform as MaterialColorPlatform, SpecVersion as MaterialColorSpecVersion},
    variant::Variant as MaterialColorVariant,
};
/// The ARGB seed color the Material You generators take (`Argb(0xAARRGGBB)`),
/// re-exported so `Material3::with_seed` / `MaterialColorSource::new` are callable
/// without naming the color-utils crate directly.
pub use material_color_utils::utils::color_utils::Argb;
pub use material_divider::{MaterialDivider, material_divider};
#[cfg(feature = "list")]
pub use material_list::{MaterialList, MaterialListItem, material_list, material_list_item};
#[cfg(feature = "menu")]
pub use material_menu::{
    MaterialMenu, MaterialMenuCommand, MaterialMenuItem, MaterialMenuItemBuilder, material_menu,
    material_menu_divider, material_menu_icon_label, material_menu_item, material_sub_menu,
};
#[cfg(feature = "navigation")]
pub use material_navigation::{
    MaterialNavigationView, material_large_top_app_bar, material_navigation_view,
    material_scrolled_app_bar, material_small_top_app_bar,
};
pub use material_snackbar::{MaterialSnackbar, material_snackbar};
#[cfg(feature = "navigation")]
pub use material_tabs::{MaterialTab, MaterialTabs, material_tab, material_tabs};
pub use navigation_bar::{NavigationBar, NavigationTab, navigation_bar, navigation_tab};
pub use navigation_drawer::{
    NavigationDrawer, NavigationDrawerItem, navigation_drawer, navigation_drawer_item,
};
pub use navigation_rail::{
    NavigationRail, NavigationRailItem, NavigationRailLayout, navigation_rail, navigation_rail_item,
};
pub use segmented_button::{
    OutlinedSegmentedButton, OutlinedSegmentedButtonSet, SegmentedButtonShape,
    outlined_segmented_button, outlined_segmented_button_set,
};
pub use split_button::{
    FilledSplitButton, SplitButton, SplitButtonVariantTokens, TonalSplitButton, split_button,
};
pub use theme::colors::{
    MaterialColorMode, MaterialColorScheme, MaterialColorSchemes, MaterialColorSource,
    MaterialContrastLevel, MaterialRoleColor,
};
pub use theme::density::{MaterialDensity, MaterialDensityExt, material_density};
/// The Material Design 3 motion token scale — the duration and easing tokens
/// this theme's component motion is built from, re-exported so app and backend
/// code can animate on the same scale instead of re-deriving the numbers.
pub use theme::motion::tokens as motion_tokens;
pub use toolbar::{
    DockedToolbar, FloatingToolbar, FloatingToolbarStyle, docked_toolbar, floating_toolbar,
};
pub use tooltip::{PlainTooltip, RichTooltip, TooltipAnchor, plain_tooltip, rich_tooltip};

#[derive(Debug)]
/// Material Design 3 style for the Hydrolysis runtime.
///
/// `Material3` is both the [`WidgetTheme`] the backend resolves widget chrome
/// through and the [`hydrolysis_style::Style`] whose `install_tokens` writes the
/// Material color and typography tokens into the environment:
/// `hydrolysis::run(app, Material3::defaults())`.
///
/// A dynamic `Material3` ([`Material3::defaults`]) binds to the color-scheme
/// signal of the first environment `install_tokens` installs it into and
/// follows that signal for the rest of its lifetime; every later environment
/// the same instance is installed into is rebound to that signal, so paint
/// and tokens can never diverge. Cloning produces a fresh, unbound style: the
/// clone binds to the first environment *it* is installed into, never to the
/// original's signal.
pub struct Material3 {
    colors: Material3Colors,
    density: MaterialDensity,
}

impl Clone for Material3 {
    fn clone(&self) -> Self {
        Self {
            colors: self.colors.clone(),
            density: self.density,
        }
    }
}

#[derive(Debug)]
#[allow(
    clippy::large_enum_variant,
    reason = "a `Material3` holds exactly one of these; the variant size difference is immaterial and boxing would add needless indirection"
)]
enum Material3Colors {
    /// One fixed color scheme, resolved at construction.
    Static(MaterialColorScheme),
    /// A light/dark pair that follows the environment's color-scheme signal;
    /// the signal binds on the first `install_tokens` and stays bound.
    Dynamic {
        light: MaterialColorScheme,
        dark: MaterialColorScheme,
        scheme: OnceCell<Computed<ColorScheme>>,
    },
}

impl Clone for Material3Colors {
    fn clone(&self) -> Self {
        match self {
            Self::Static(colors) => Self::Static(*colors),
            Self::Dynamic { light, dark, .. } => Self::Dynamic {
                light: *light,
                dark: *dark,
                scheme: OnceCell::new(),
            },
        }
    }
}

impl Material3 {
    /// The default Material Design 3 style: baseline light/dark color roles
    /// that follow the app's color-scheme signal.
    #[must_use]
    pub const fn defaults() -> Self {
        Self {
            colors: Material3Colors::Dynamic {
                light: MaterialColorScheme::baseline_light(),
                dark: MaterialColorScheme::baseline_dark(),
                scheme: OnceCell::new(),
            },
            density: MaterialDensity::Default,
        }
    }

    /// The dark Material Design 3 baseline color scheme.
    #[must_use]
    pub const fn dark() -> Self {
        Self::with_colors(MaterialColorScheme::baseline_dark())
    }

    /// A Material Design 3 style from explicit Material color roles.
    #[must_use]
    pub const fn with_colors(colors: MaterialColorScheme) -> Self {
        Self {
            colors: Material3Colors::Static(colors),
            density: MaterialDensity::Default,
        }
    }

    /// A Material Design 3 style generated from a Material You seed color.
    #[must_use]
    pub fn with_seed(seed: Argb) -> Self {
        Self::with_seed_mode(seed, MaterialColorMode::Light)
    }

    /// A Material Design 3 style generated from a seed color and mode.
    #[must_use]
    pub fn with_seed_mode(seed: Argb, mode: MaterialColorMode) -> Self {
        Self::with_source(MaterialColorSource::new(seed), mode)
    }

    /// A Material Design 3 style generated from a complete Material You source.
    #[must_use]
    pub fn with_source(source: MaterialColorSource, mode: MaterialColorMode) -> Self {
        Self::with_colors(source.scheme(mode))
    }

    /// A Material Design 3 style picking one scheme from a paired
    /// light/dark Material You scheme set.
    #[must_use]
    pub const fn with_color_schemes(
        schemes: &MaterialColorSchemes,
        mode: MaterialColorMode,
    ) -> Self {
        Self::with_colors(schemes.scheme(mode))
    }

    /// Return the Material color roles this style resolves to.
    ///
    /// For the dynamic constructors the roles follow the color-scheme signal
    /// bound during `install_tokens`; a `Material3` that was never installed
    /// has no signal to read and this method panics.
    #[must_use]
    pub fn colors(&self) -> MaterialColorScheme {
        self.colors.current()
    }

    /// Sets the global Material Design 3 density scale for this style.
    #[must_use]
    pub const fn with_density(mut self, density: MaterialDensity) -> Self {
        self.density = density;
        self
    }

    /// Returns the global Material Design 3 density scale configured on this style.
    #[must_use]
    pub const fn density(&self) -> MaterialDensity {
        self.density
    }
}

impl Material3Colors {
    fn current(&self) -> MaterialColorScheme {
        match self {
            Self::Static(colors) => *colors,
            Self::Dynamic {
                light,
                dark,
                scheme,
            } => material_scheme_for_color_scheme(
                *light,
                *dark,
                scheme
                    .get()
                    .expect("a `Material3` reads its color scheme only after `install_tokens`")
                    .snapshot(),
            ),
        }
    }
}

impl hydrolysis_style::Style for Material3 {
    /// Writes the Material color and typography tokens into `env`, over the
    /// framework defaults the runtime installs first.
    ///
    /// A dynamic scheme binds on first install: it takes `env`'s color-scheme
    /// signal if one is installed, else binds a constant [`ColorScheme::Light`]
    /// signal. On every install the bound signal is written into `env`, so an
    /// environment carrying a different signal is rebound to it and the tokens
    /// always match what the style paints.
    fn install_tokens(&self, env: &mut Environment) {
        match &self.colors {
            Material3Colors::Static(colors) => insert_static_tokens(env, *colors),
            Material3Colors::Dynamic {
                light,
                dark,
                scheme,
            } => {
                let scheme = scheme.get_or_init(|| {
                    waterui_theme::installed_color_scheme(env)
                        .unwrap_or_else(|| Computed::constant(ColorScheme::Light))
                });
                Theme::new().color_scheme(scheme.clone()).install(env);
                insert_dynamic_tokens(env, scheme, *light, *dark);
            }
        }
        env.insert(self.density);
    }
}

/// Installs the `WaterUI` theme tokens and Material component themes for one
/// fixed color scheme.
fn insert_static_tokens(env: &mut Environment, colors: MaterialColorScheme) {
    let color_scheme = match colors.mode {
        MaterialColorMode::Light => ColorScheme::Light,
        MaterialColorMode::Dark => ColorScheme::Dark,
    };
    Theme::new()
        .color_scheme(color_scheme)
        .colors(
            ColorSettings::new()
                .background(colors.background.working())
                .surface(colors.surface.working())
                .surface_variant(colors.surface_variant.working())
                .border(colors.outline.working())
                .foreground(colors.on_surface.working())
                .muted_foreground(colors.on_surface_variant.working())
                .accent(colors.primary.working())
                .accent_foreground(colors.on_primary.working())
                .accent_container(colors.primary_container.working())
                .tertiary(colors.tertiary.working())
                .tertiary_container(colors.tertiary_container.working())
                .selection_container(colors.secondary_container.working())
                .selection_foreground(colors.on_secondary_container.working())
                .error(colors.error.working())
                .error_foreground(colors.on_error.working()),
        )
        .install(env);
    theme::typography::defaults(env);
    env.insert(colors);
}

/// Installs the paired light/dark schemes bound to `scheme`, the
/// environment's color-scheme signal.
fn insert_dynamic_tokens(
    env: &mut Environment,
    scheme: &Computed<ColorScheme>,
    light: MaterialColorScheme,
    dark: MaterialColorScheme,
) {
    project_color_tokens(env, light, dark);
    theme::typography::defaults(env);
    let initial = material_scheme_for_color_scheme(light, dark, scheme.snapshot());
    env.insert(initial);
    env.insert(MaterialColorSchemes::new(
        MaterialColorSource::default(),
        light,
        dark,
    ));
}

/// Projects each `WaterUI` color token onto the Material role that carries it,
/// as a derivation that follows the color scheme installed on any subtree.
fn project_color_tokens(
    env: &mut Environment,
    light: MaterialColorScheme,
    dark: MaterialColorScheme,
) {
    macro_rules! project {
        ($($token:ident => $role:ident),* $(,)?) => {
            $(
                project_color_token::<waterui_theme::color::$token>(
                    env,
                    light,
                    dark,
                    |colors| colors.$role,
                );
            )*
        };
    }

    project! {
        Background => background,
        Surface => surface,
        SurfaceVariant => surface_variant,
        Border => outline,
        Foreground => on_surface,
        MutedForeground => on_surface_variant,
        Accent => primary,
        AccentForeground => on_primary,
        AccentContainer => primary_container,
        Tertiary => tertiary,
        TertiaryContainer => tertiary_container,
        SelectionContainer => secondary_container,
        SelectionForeground => on_secondary_container,
        Error => error,
        ErrorForeground => on_error,
    }
}

fn project_color_token<T: waterui_theme::ColorSlot>(
    env: &mut Environment,
    light: MaterialColorScheme,
    dark: MaterialColorScheme,
    role: fn(MaterialColorScheme) -> MaterialRoleColor,
) {
    waterui_theme::install_color_derivation::<T>(
        env,
        waterui_theme::ColorDerivation::new(move |scheme| {
            role(material_scheme_for_color_scheme(light, dark, scheme)).working()
        }),
    );
}

const fn material_scheme_for_color_scheme(
    light: MaterialColorScheme,
    dark: MaterialColorScheme,
    scheme: ColorScheme,
) -> MaterialColorScheme {
    match scheme {
        ColorScheme::Light => light,
        ColorScheme::Dark => dark,
    }
}

impl Default for Material3 {
    fn default() -> Self {
        Self::defaults()
    }
}

impl WidgetTheme for Material3 {
    fn blend_space(&self) -> BlendSpace {
        BlendSpace::SrgbEncoded
    }

    fn button(&self, spec: &ButtonSpec, env: &Environment) -> ButtonLook {
        if spec.icon_only() {
            icon_button::look(spec, env)
        } else {
            button::look(spec, env)
        }
    }

    #[cfg(feature = "toggle")]
    fn switch(&self, spec: &ToggleSpec, env: &Environment) -> SwitchLook {
        toggle::switch(spec, env)
    }

    #[cfg(feature = "toggle")]
    fn checkbox(&self, spec: &ToggleSpec, env: &Environment) -> CheckboxLook {
        toggle::checkbox(spec, env)
    }

    #[cfg(feature = "stepper")]
    fn stepper(&self, spec: &StepperSpec, env: &Environment) -> StepperLook {
        stepper::look(spec, env)
    }

    #[cfg(any(
        feature = "text-field",
        feature = "secure-field",
        feature = "date-picker",
        feature = "color-picker"
    ))]
    fn text_field(&self, spec: &TextFieldSpec, env: &Environment) -> TextFieldLook {
        input::look(spec, env)
    }

    #[cfg(feature = "menu")]
    fn menu(&self, spec: &MenuSpec, env: &Environment) -> MenuLook {
        menu::look(*spec, env)
    }

    #[cfg(any(feature = "picker", feature = "date-picker"))]
    fn menu_picker(&self, spec: &PickerSpec, env: &Environment) -> MenuPickerLook {
        picker::look(spec, env)
    }

    #[cfg(feature = "picker")]
    fn radio_group(&self, spec: &PickerSpec, env: &Environment) -> RadioGroupLook {
        radio::look(spec, env)
    }

    #[cfg(feature = "picker")]
    fn segmented_picker(&self, spec: &SegmentedSpec, env: &Environment) -> SegmentedLook {
        segmented::look(spec, env)
    }

    #[cfg(feature = "picker")]
    fn wheel_picker(&self, spec: &PickerSpec, env: &Environment) -> WheelPickerLook {
        picker::wheel(spec, env)
    }

    #[cfg(feature = "slider")]
    fn slider(&self, spec: &SliderSpec, env: &Environment) -> SliderLook {
        slider::look(spec, env)
    }

    fn linear_progress(&self, spec: &ProgressSpec, env: &Environment) -> LinearProgressLook {
        progress::linear(spec, env)
    }

    fn circular_progress(&self, spec: &ProgressSpec, env: &Environment) -> IndicatorLook {
        progress::circular(spec, env)
    }

    fn loading_indicator(&self, spec: &ProgressSpec, env: &Environment) -> IndicatorLook {
        progress::loading(spec, env)
    }

    #[cfg(feature = "navigation")]
    fn navigation_bar(&self, _spec: &NavigationSpec, env: &Environment) -> NavigationBarLook {
        navigation_chrome::look(env)
    }

    #[cfg(feature = "navigation")]
    fn tabs(&self, _spec: &TabsSpec, env: &Environment) -> TabsLook {
        tabs::look(env)
    }

    fn scroll_indicator(&self, env: &Environment) -> ScrollIndicatorLook {
        scroll::look(env)
    }

    fn badge(&self, env: &Environment) -> BadgeLook {
        badge::look(env)
    }

    fn card(&self, style: CardStyle, env: &Environment) -> CardLook {
        card::look(style, env)
    }

    fn code(&self, env: &Environment) -> CodeLook {
        code::look(env)
    }

    fn snackbar(&self, env: &Environment) -> SnackbarLook {
        snackbar::look(env)
    }

    fn tooltip(&self, env: &Environment) -> TooltipLook {
        tooltip::look(env)
    }

    fn dialog(&self, env: &Environment) -> DialogLook {
        dialog::look(env)
    }

    fn sheet(&self, env: &Environment) -> SheetLook {
        sheet::look(env)
    }

    fn floating(&self, env: &Environment) -> FloatingLook {
        FloatingLook::from_style(&fab::theme(), env)
    }

    #[cfg(feature = "list")]
    fn list(&self, spec: &ListSpec, env: &Environment) -> ListLook {
        list::look(*spec, env)
    }

    #[cfg(feature = "table")]
    fn table(&self, env: &Environment) -> TableLook {
        table::look(env)
    }
}

#[cfg(feature = "toggle")]
fn lerp_channel(start: f32, end: f32, t: f32) -> f32 {
    (end - start).mul_add(t, start)
}

#[cfg(feature = "toggle")]
fn lerp_color(start: WorkingColor, end: WorkingColor, t: f32) -> WorkingColor {
    let t = t.clamp(0.0, 1.0);
    let [r0, g0, b0, a0] = start.components;
    let [r1, g1, b1, a1] = end.components;
    WorkingColor::new([
        lerp_channel(r0, r1, t),
        lerp_channel(g0, g1, t),
        lerp_channel(b0, b1, t),
        lerp_channel(a0, a1, t),
    ])
}
