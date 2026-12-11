//! Material Design 3 list components composed from `WaterUI` primitives.

use core::fmt::{self, Debug};

use crate::view_ext::ViewExt as _;
use hydrolysis_style::theme::Chrome;
use nami::{Binding, Computed, SignalExt as _, binding, signal::IntoSignal, zip};
use waterui_accessibility::AccessibilityState;
use waterui_controls::label::{ErasedLabel, IntoLabel, Label};
use waterui_controls::list::{ContentTags, List as WaterList, ListContent, ListItemSink, Untagged};
use waterui_core::dynamic::watch;
use waterui_core::handler::{AnyViewBuilder, Handler, SharedAction};
use waterui_core::{AnyView, Environment, Str, View};
use waterui_graphics::color::Color;
use waterui_interaction::interaction::{InteractionState, StateValue};
use waterui_layout::{HorizontalAlignment, padding::EdgeInsets};
use waterui_layout::{
    spacer::spacer,
    stack::{hstack, vstack},
};
use waterui_shape::{RoundedRectangle, ShapeExt as _};

use crate::color::{OnSecondaryContainer, OnSurface, OnSurfaceVariant, SecondaryContainer};
use crate::dimensions::{LIST_ONE_LINE_ROW_HEIGHT, LIST_VERTICAL_INSET};
use crate::semantics::{interaction_chrome, label_plain_text};
use crate::theme::density::MaterialDensity;
use crate::theme::typography;

const LIST_CONTAINER_TOP_SPACE: f32 = 8.0;
const LIST_CONTAINER_BOTTOM_SPACE: f32 = 8.0;
const LIST_ITEM_TWO_LINE_CONTAINER_HEIGHT: f32 = 72.0;
const LIST_ITEM_ONE_LINE_DENSITY_MIN_HEIGHT: f32 = 32.0;
const LIST_ITEM_TWO_LINE_DENSITY_MIN_HEIGHT: f32 = 48.0;
const LIST_ITEM_SLOT_GAP: f32 = 16.0;
/// `md.comp.list.list-item.leading-icon.expressive.size`.
const LIST_ITEM_LEADING_ICON_SIZE: f32 = 20.0;
/// `md.comp.list.list-item.trailing-icon.expressive.size`.
const LIST_ITEM_TRAILING_ICON_SIZE: f32 = 20.0;

/// A Material Design 3 list.
pub struct MaterialList<Content> {
    content: Content,
}

impl<Content> Debug for MaterialList<Content> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MaterialList").finish_non_exhaustive()
    }
}

impl<Content> MaterialList<Content> {
    /// Creates a Material list with the provided list item children.
    #[must_use]
    pub const fn new(content: Content) -> Self {
        Self { content }
    }
}

impl<Content> View for MaterialList<Content>
where
    Content: ListContent + 'static,
{
    fn body(self, _env: &Environment) -> impl View {
        WaterList::content(self.content).padding_with(EdgeInsets::new(
            LIST_CONTAINER_TOP_SPACE,
            0.0,
            LIST_CONTAINER_BOTTOM_SPACE,
            0.0,
        ))
    }
}

/// A Material Design 3 list item.
#[derive(Clone)]
pub struct MaterialListItem {
    headline: Label<ErasedLabel>,
    accessibility_label: Str,
    supporting_text: Option<Label<ErasedLabel>>,
    trailing_supporting_text: Option<Label<ErasedLabel>>,
    leading: Option<AnyViewBuilder<AnyView>>,
    trailing: Option<AnyViewBuilder<AnyView>>,
    action: Option<SharedAction>,
    selected: Option<Computed<bool>>,
}

impl Debug for MaterialListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MaterialListItem")
            .field("headline", &self.headline)
            .field("supporting_text", &self.supporting_text)
            .field("trailing_supporting_text", &self.trailing_supporting_text)
            .finish_non_exhaustive()
    }
}

impl MaterialListItem {
    /// Creates a one-line Material list item.
    #[must_use]
    pub fn new<M>(headline: impl IntoLabel<M>) -> Self {
        let headline = headline.into_label().erase();
        let accessibility_label = label_plain_text(&headline);
        Self {
            headline,
            accessibility_label,
            supporting_text: None,
            trailing_supporting_text: None,
            leading: None,
            trailing: None,
            action: None,
            selected: None,
        }
    }

    /// Adds supporting text and uses the two-line list item height.
    #[must_use]
    pub fn supporting_text<M>(mut self, text: impl IntoLabel<M>) -> Self {
        self.supporting_text = Some(text.into_label().erase());
        self
    }

    /// Adds trailing supporting text.
    #[must_use]
    pub fn trailing_supporting_text<M>(mut self, text: impl IntoLabel<M>) -> Self {
        self.trailing_supporting_text = Some(text.into_label().erase());
        self
    }

    /// Adds a leading icon or visual slot.
    #[must_use]
    pub fn leading<V>(mut self, leading: V) -> Self
    where
        V: Clone + View + 'static,
    {
        self.leading = Some(AnyViewBuilder::new(move || {
            AnyView::new(
                leading
                    .clone()
                    .foreground(OnSurfaceVariant)
                    .size(LIST_ITEM_LEADING_ICON_SIZE, LIST_ITEM_LEADING_ICON_SIZE),
            )
        }));
        self
    }

    /// Adds a trailing icon or visual slot.
    #[must_use]
    pub fn trailing<V>(mut self, trailing: V) -> Self
    where
        V: Clone + View + 'static,
    {
        self.trailing = Some(AnyViewBuilder::new(move || {
            AnyView::new(
                trailing
                    .clone()
                    .foreground(OnSurfaceVariant)
                    .size(LIST_ITEM_TRAILING_ICON_SIZE, LIST_ITEM_TRAILING_ICON_SIZE),
            )
        }));
        self
    }

    /// Sets the action performed when the list item is tapped.
    #[must_use]
    pub fn action<F, Args>(mut self, action: F) -> Self
    where
        F: Handler<Args, ()> + 'static,
    {
        self.action = Some(SharedAction::new(action));
        self
    }

    /// Marks the list item selected: the container fills
    /// `md.comp.list.list-item.selected.container.color`
    /// (secondary-container) and assistive technology announces it.
    #[must_use]
    pub fn selected(mut self, is_selected: impl IntoSignal<bool>) -> Self {
        self.selected = Some(is_selected.into_computed());
        self
    }

    const fn content_min_height(has_supporting_text: bool, density: MaterialDensity) -> f32 {
        let (base_height, min_height) = if has_supporting_text {
            (
                LIST_ITEM_TWO_LINE_CONTAINER_HEIGHT,
                LIST_ITEM_TWO_LINE_DENSITY_MIN_HEIGHT,
            )
        } else {
            (
                LIST_ONE_LINE_ROW_HEIGHT,
                LIST_ITEM_ONE_LINE_DENSITY_MIN_HEIGHT,
            )
        };
        let height = density.adjust_height(base_height, min_height);
        let vertical_inset = crate::layout::list::row_vertical_inset_for_density(
            LIST_ONE_LINE_ROW_HEIGHT,
            LIST_VERTICAL_INSET,
            density,
        );
        vertical_inset.mul_add(-2.0, height).max(0.0)
    }

    fn row_view(self, env: &Environment) -> AnyView {
        let content_min_height = Self::content_min_height(
            self.supporting_text.is_some(),
            MaterialDensity::from_env(env),
        );
        let headline = self
            .headline
            .font(typography::body_large())
            .foreground(OnSurface);
        let text_content = match self.supporting_text {
            Some(supporting_text) => AnyView::new(
                vstack((
                    headline,
                    supporting_text
                        .font(typography::body_medium())
                        .foreground(OnSurfaceVariant),
                ))
                .alignment(HorizontalAlignment::Leading)
                .spacing(0.0),
            ),
            None => AnyView::new(headline),
        };
        let trailing_content = match (self.trailing_supporting_text, self.trailing) {
            (Some(text), Some(trailing)) => AnyView::new(
                hstack((
                    text.font(typography::label_small())
                        .foreground(OnSurfaceVariant),
                    trailing.build(),
                ))
                .spacing(LIST_ITEM_SLOT_GAP),
            ),
            (Some(text), None) => AnyView::new(
                text.font(typography::label_small())
                    .foreground(OnSurfaceVariant),
            ),
            (None, Some(trailing)) => trailing.build(),
            (None, None) => AnyView::new(()),
        };
        let content = match self.leading {
            Some(leading) => AnyView::new(
                hstack((leading.build(), text_content, spacer(), trailing_content))
                    .spacing(LIST_ITEM_SLOT_GAP),
            ),
            None => AnyView::new(hstack((text_content, spacer(), trailing_content)).spacing(0.0)),
        };
        let item = content
            .min_height(content_min_height)
            .a11y_label(self.accessibility_label);

        // md.comp.list.list-item.container.*-state.expressive.shape: the
        // container and its state layer rest at corner-extra-small (8), morph
        // to corner-medium (12) hovered and corner-large (16)
        // pressed/focused/dragged.
        let radii = |r: f64| hydrolysis_style::draw::kurbo::RoundedRectRadii::from(r);
        let state_layer_radii = StateValue::new(radii(8.0))
            .when(InteractionState::DRAGGED, radii(16.0))
            .when(InteractionState::PRESSED, radii(16.0))
            .when(InteractionState::FOCUSED, radii(16.0))
            .when(InteractionState::HOVERED, radii(12.0));

        let state = binding(InteractionState::empty());
        // md.comp.list.list-item.selected.container.color = secondary-container
        // — the report's SELECTED bit drives both the fill and its morphing
        // corners; unselected items stay transparent.
        let container = watch(state.clone(), |state: InteractionState| {
            let fill = if state.contains(InteractionState::SELECTED) {
                Color::from(SecondaryContainer)
            } else {
                Color::transparent()
            };
            RoundedRectangle::new(list_item_corner_radius(state)).fill(fill)
        });
        // md.comp.list.list-item.selected.*.state-layer.color =
        // on-secondary-container while selected, on-surface otherwise.
        let layer_color = crate::semantics::conditional_color(
            state.map(|state| state.contains(InteractionState::SELECTED)),
            OnSecondaryContainer,
            OnSurface,
        );
        let style = interaction_chrome(layer_color, state_layer_radii);

        match self.action {
            Some(action) => {
                let mut item = AnyView::new(item.on_tap(move |env: Environment| {
                    action.run(&env);
                }));
                // `Selected` is installed only for an explicit selection: a
                // selecting `List` inserts the scope per row, and a constant
                // `false` here would shadow it.
                if let Some(selected) = self.selected {
                    item = AnyView::new(item.selected(selected));
                }
                AnyView::new(
                    item.interaction_state(&state)
                        .background(container)
                        .install(style),
                )
            }
            None => match self.selected {
                Some(selected) => Self::selected_item(AnyView::new(item), selected, &state, style),
                None => AnyView::new(
                    item.interaction_state(&state)
                        .background(container)
                        .install(style),
                ),
            },
        }
    }

    /// A non-interactive item has no control to claim `Selected` or write the
    /// report, so its selected fill and the selected accessibility trait
    /// follow the `selected` signal directly.
    fn selected_item(
        item: AnyView,
        selected: Computed<bool>,
        state: &Binding<InteractionState>,
        style: Chrome,
    ) -> AnyView {
        let a11y = selected.map(|selected| AccessibilityState::new().selected(selected));
        let fill = watch(zip::zip(state.clone(), selected), |(state, selected)| {
            let fill = if selected || state.contains(InteractionState::SELECTED) {
                Color::from(SecondaryContainer)
            } else {
                Color::transparent()
            };
            RoundedRectangle::new(list_item_corner_radius(state)).fill(fill)
        });
        AnyView::new(
            item.interaction_state(state)
                .a11y_state(a11y)
                .background(fill)
                .install(style),
        )
    }
}

/// A Material list item is a row whose content is the item itself.
impl ListContent for MaterialListItem {
    type Row = Self;

    fn collect_items<R, W>(self, sink: &mut ListItemSink<R>, wrap: W)
    where
        R: View,
        W: Fn(Self::Row) -> R + Clone + 'static,
    {
        sink.push_row(AnyViewBuilder::new(move || wrap(self.clone())));
    }
}

impl<Tag> ContentTags<Tag> for MaterialListItem {
    type Presence = Untagged;
}

impl View for MaterialListItem {
    fn body(self, env: &Environment) -> impl View {
        self.row_view(env)
    }
}

/// `md.comp.list.list-item.container.*-state.expressive.shape` for `state`.
fn list_item_corner_radius(state: InteractionState) -> f32 {
    if state.intersects(
        InteractionState::PRESSED | InteractionState::FOCUSED | InteractionState::DRAGGED,
    ) {
        16.0
    } else if state.contains(InteractionState::HOVERED) {
        12.0
    } else {
        8.0
    }
}

/// Creates a Material Design 3 list.
#[must_use]
pub const fn material_list<Content>(content: Content) -> MaterialList<Content> {
    MaterialList::new(content)
}

/// Creates a Material Design 3 list item.
#[must_use]
pub fn material_list_item<M>(headline: impl IntoLabel<M>) -> MaterialListItem {
    MaterialListItem::new(headline)
}

#[cfg(test)]
mod tests {
    use super::{
        LIST_CONTAINER_BOTTOM_SPACE, LIST_CONTAINER_TOP_SPACE, LIST_ITEM_LEADING_ICON_SIZE,
        LIST_ITEM_TRAILING_ICON_SIZE, LIST_ITEM_TWO_LINE_CONTAINER_HEIGHT,
    };
    use crate::dimensions::{LIST_ONE_LINE_ROW_HEIGHT, LIST_VERTICAL_INSET};

    #[test]
    fn material_list_tokens_match_compose_list_tokens() {
        assert_eq!(LIST_CONTAINER_TOP_SPACE, 8.0);
        assert_eq!(LIST_CONTAINER_BOTTOM_SPACE, 8.0);
        assert_eq!(LIST_ONE_LINE_ROW_HEIGHT, 56.0);
        assert_eq!(LIST_ITEM_TWO_LINE_CONTAINER_HEIGHT, 72.0);
        assert_eq!(LIST_VERTICAL_INSET, 10.0);
        assert_eq!(LIST_ITEM_LEADING_ICON_SIZE, 20.0);
        assert_eq!(LIST_ITEM_TRAILING_ICON_SIZE, 20.0);
    }

    /// A selecting `List` inserts the `Selected` scope per row — the item
    /// must not shadow it: selecting a row has its press target report
    /// `InteractionState::SELECTED`.
    #[test]
    fn list_selection_reports_selected() {
        use crate::view_ext::ViewExt as _;
        use nami::Signal as _;
        use nami::binding;
        use nami::collection::SignalCollection;
        use std::cell::RefCell;
        use waterui_controls::list::List;
        use waterui_core::handler::AnyViewBuilder;
        use waterui_core::id::SelfId;
        use waterui_core::{AnyView, Environment};
        use waterui_interaction::interaction::InteractionState;

        let report = binding(InteractionState::empty());
        let selection = binding(None::<u64>);
        let selection_for_list = selection.clone();
        let view = RefCell::new(Some(AnyView::new(
            List::for_each(
                SignalCollection::new((0..3_u64).map(SelfId::new).collect::<Vec<_>>()),
                move |row| {
                    let index = row.into_inner();
                    super::material_list_item(format!("Row {index}")).action(|| {})
                },
            )
            .selection(&selection_for_list)
            // Rows are the outermost controls under the list's per-row
            // `Selected` scope, so a report on the list tracks the first
            // row's interaction state — select it, not a later row.
            .interaction_state(&report),
        )));
        let mut runtime = hydrolysis::HeadlessRuntime::new_for_tests(
            Environment::new(),
            AnyViewBuilder::<AnyView>::new(move || {
                view.borrow_mut()
                    .take()
                    .expect("the test view is built once")
            }),
            800,
            600,
            crate::Material3::default(),
        );
        for _ in 0..4 {
            let _ = runtime.pump(false);
        }
        assert!(!report.snapshot().contains(InteractionState::SELECTED));

        selection.set(Some(0));
        for _ in 0..2 {
            let _ = runtime.pump(false);
        }
        assert!(
            report.snapshot().contains(InteractionState::SELECTED),
            "selecting a row must mark it SELECTED"
        );
    }
}
