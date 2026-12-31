//! Role: The toast region builder, its toast cards and their dismiss controls.

use crate::ControlSize;
use crate::button::ButtonVariant;
use crate::layer::with_recipe_style;
use crate::recipe::Recipe;
use crate::toast::look::{ToastGroupState, ToastPlace, ToastTheme};
use crate::toast::swipe;
use kivact_core::custom::{Caller, part};
use kivact_core::state::{Signal, Value, memo, on_cleanup, signal};
use kivact_core::style::use_theme;
use kivact_core::task::spawn;
use kivact_core::view::{
    Element, IntoView, LiveRegion, Node, NodeRef, Variants, View, column, dynamic, for_each, icon,
    node, node_ref, text,
};
use kivact_interaction::{
    InteractionPolicy, SwipeDismissApi, SwipeDismissPolicy, SwipePhase, Toast, ToastId, ToastState,
    ToastSwipe, ToasterApi, Tone, use_button, use_swipe_dismiss,
};
use kivact_macros::component;

/// Where the toasts of `toaster` show: two live regions (polite and
/// assertive) that the region recipe places, by default at the window's
/// bottom right.
///
/// A toast shows its icon, title and description, its action as a button (which
/// dismisses the toast and runs the action) and a close button named by the
/// message `toast.close` ("Close"). Its time, Escape, and pausing under the
/// pointer and the focus are [`ToasterApi::item`]'s. A theme that draws the
/// toasts as one stack opens it while the region is hovered or focused, and
/// the time of all of them stops then. How many show at once is the application's
/// [`ToasterApi::max_visible`]; mounting the region changes nothing else in the
/// toaster. Mount one region near the root of the App.
///
/// ```no_run
/// use kivact::interaction::{Toast, use_toaster};
/// use kivact::prelude::*;
/// use kivact::ui::toast_region;
///
/// fn app() -> impl IntoView {
///     let toaster = use_toaster();
///     column((
///         button("Save").on_press(move || {
///             toaster.push(Toast::new("Saved"));
///         }),
///         toast_region(toaster),
///     ))
/// }
/// ```
#[component]
pub fn toast_region(toaster: ToasterApi, #[caller] caller: Caller) -> impl Element {
    let variants = caller.variants();
    let stack = ToastStack::new(toaster);
    let polite = toaster.visible(false);
    let (rows, groups) = (variants.clone(), variants.clone());
    let group = move |assertive: bool, live: LiveRegion| {
        let rows = rows.clone();
        let shown = toaster.visible(assertive);
        let items = for_each(
            shown,
            |id| *id,
            move |id| toast_row(toaster, stack, id.get_untracked(), &rows),
        );
        let part = toaster.region(live);
        let input = part.state();
        with_recipe_style(
            column(items).part(part),
            |r: &ToastTheme| r.group_recipe(),
            &groups,
            move || ToastGroupState {
                input: input.get(),
                assertive,
                count: shown.with(Vec::len),
                above: if assertive { polite.with(Vec::len) } else { 0 },
            },
        )
    };
    let region = part(|input| input);
    let anchor = node_ref();
    let state = region.state();
    {
        let hovered = anchor.hovered();
        let focused = anchor.focus_within();
        let theme = use_theme();
        toaster.hold_while(memo(move || {
            let is_stacked = theme.with(|theme| *theme.ext::<ToastTheme>().is_stacked());
            is_stacked && (hovered.get() || focused.get())
        }));
    }
    with_recipe_style(
        column((
            group(false, LiveRegion::Polite),
            group(true, LiveRegion::Assertive),
        ))
        .node_ref(anchor)
        .part(region),
        |r: &ToastTheme| r.region_recipe(),
        &variants,
        move || state.get(),
    )
}

/// The name in the theme's icon set of the icon `tone` draws, if the theme
/// has one. A neutral toast has none.
fn tone_icon(tone: Tone) -> Option<&'static str> {
    let name = match tone {
        Tone::Neutral => return None,
        Tone::Info => "toast-info",
        Tone::Success => "toast-success",
        Tone::Warning => "toast-warning",
        Tone::Danger => "toast-danger",
        Tone::Accent => "toast-accent",
    };
    kivact_core::style::use_theme()
        .get()
        .icons()
        .get(name)
        .map(|_| name)
}

/// The heights of the shown toasts, by which a stacked look places each row.
#[derive(Clone, Copy)]
struct ToastStack {
    toaster: ToasterApi,
    heights: Signal<Vec<(ToastId, Value<f64>)>>,
}

impl ToastStack {
    fn new(toaster: ToasterApi) -> Self {
        Self {
            toaster,
            heights: signal(Vec::new()),
        }
    }

    /// Count the height of `content` for the toast `id` while its row is mounted.
    fn measure(self, id: ToastId, content: NodeRef) -> Value<f64> {
        let rect = content.layout_rect();
        let height = memo(move || rect.get().map_or(0.0, |rect| rect.height));
        self.heights.update(|heights| heights.push((id, height)));
        on_cleanup(move || {
            self.heights
                .update(|heights| heights.retain(|(other, _)| *other != id));
        });
        height
    }

    /// The height of the newest toast, and of all newer than `id` together.
    fn above(self, id: ToastId) -> Value<(f64, f64)> {
        let shown = self.toaster.toasts();
        memo(move || {
            let heights = self.heights.get();
            let height = |id: ToastId| {
                let entry = heights.iter().find(|(other, _)| *other == id);
                entry.map_or(0.0, |(_, height)| height.get())
            };
            shown.with(|shown| {
                let newest_first = || shown.iter().rev().map(|(id, _)| *id);
                (
                    newest_first().next().map_or(0.0, height),
                    newest_first()
                        .take_while(|other| *other != id)
                        .map(height)
                        .sum(),
                )
            })
        })
    }
}

/// One toast's card in its row, with the gesture of its swipe when the theme
/// enables swiping.
fn toast_row(toaster: ToasterApi, stack: ToastStack, id: ToastId, variants: &Variants) -> View {
    let policy = use_theme().get().ext::<InteractionPolicy>().toast.clone();
    let card_ref = node_ref();
    let swipe = match &policy.swipe {
        ToastSwipe::Disabled => None,
        ToastSwipe::Enabled { edge, transition } => {
            // A task runs in the same turn once the effects have settled:
            // the card's style has committed its released look (the swipe
            // exit and the theme's transition) before the card is removed,
            // so the exit starts from the drag offset instead of jumping
            // through the drag's zero-length transition.
            let gesture = use_swipe_dismiss(
                SwipeDismissPolicy::toast(*edge, policy.swipe_slop),
                card_ref.rect(),
                move || {
                    spawn(async move { toaster.dismiss(id) });
                },
            );
            Some((gesture, *edge, transition.clone()))
        }
    };
    let gesture = swipe.as_ref().map(|(gesture, _, _)| *gesture);
    let part = match gesture {
        Some(gesture) => toaster.item_while(id, gesture.is_held()),
        None => toaster.item(id),
    };
    let state = part.state();
    let content_ref = node_ref();
    let height = stack.measure(id, content_ref);
    let above = stack.above(id);
    let parts = CardParts {
        toaster,
        id,
        gesture,
        state,
        variants: variants.clone(),
    };
    let content = {
        let parts = parts.clone();
        dynamic(toaster.content(id), move |toast| parts.content(&toast))
    };
    let content = parts.view(node().node_ref(content_ref).child(content), |r| {
        r.content_recipe()
    });
    let mut card = parts.view(node().node_ref(card_ref).part(part).child(content), |r| {
        r.toast_recipe()
    });
    let place = move || {
        let (front_height, newer_height) = above.get();
        ToastPlace {
            toast: state.get(),
            height: height.get(),
            front_height,
            newer_height,
            is_swiped: gesture.is_some_and(|gesture| {
                matches!(gesture.phase().get(), SwipePhase::Dismissed { .. })
            }),
        }
    };
    if let Some((gesture, edge, transition)) = swipe.clone() {
        card = card
            .part(gesture.control())
            .style(move || swipe::card_style(edge, gesture.phase().get(), &transition));
    }
    let row = with_recipe_style(
        column(card),
        |r: &ToastTheme| r.row_recipe(),
        variants,
        place,
    );
    match swipe {
        Some((gesture, _, exit)) => row
            .style(move || swipe::row_style(gesture.phase().get(), &exit))
            .into_view(),
        None => row.into_view(),
    }
}

/// What the parts inside one card read.
#[derive(Clone)]
struct CardParts {
    toaster: ToasterApi,
    id: ToastId,
    gesture: Option<SwipeDismissApi>,
    state: Value<ToastState>,
    variants: Variants,
}

impl CardParts {
    /// `node` with the look `pick` names.
    fn view<E: Element>(&self, node: E, pick: fn(&ToastTheme) -> &Recipe<ToastState>) -> E {
        let state = self.state;
        with_recipe_style(node, pick, &self.variants, move || state.get())
    }

    /// `node` as a control that a swipe does not start on.
    fn protect(&self, node: Node) -> Node {
        match self.gesture {
            Some(gesture) => node.part(gesture.protect()),
            None => node,
        }
    }

    /// The icon, the texts, the action and the close button of `toast`.
    fn content(&self, toast: &Toast) -> impl IntoView + use<> {
        let title = (!toast.title.is_empty())
            .then(|| self.view(text(toast.title.clone()), |r| r.title_recipe()));
        let description = toast
            .description
            .clone()
            .map(|description| self.view(text(description), |r| r.description_recipe()));
        (
            self.icon(toast),
            self.view(node().child((title, description)), |r| r.text_recipe()),
            self.action_button(toast),
            self.close_button(),
        )
    }

    /// A spinner while the toast is loading, else its own icon or the one of its tone.
    fn icon(&self, toast: &Toast) -> Option<View> {
        if toast.loading {
            let spinner = crate::spinner().size(ControlSize::Small);
            return Some(
                self.view(node().child(spinner), |r| r.icon_recipe())
                    .into_view(),
            );
        }
        let name = toast.icon_name.or_else(|| tone_icon(toast.tone))?;
        Some(self.view(icon(name), |r| r.icon_recipe()).into_view())
    }

    /// The action, which dismisses the toast and runs.
    fn action_button(&self, toast: &Toast) -> Option<crate::Button> {
        let (label, _) = toast.action.as_ref()?;
        let (toast, id) = (toast.clone(), self.id);
        let action = crate::button(label.clone())
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Small)
            .on_press(move || toast.activate(id));
        Some(match self.gesture {
            Some(gesture) => action.with_node(|node| node.part(gesture.protect())),
            None => action,
        })
    }

    fn close_button(&self) -> Node {
        let (toaster, id) = (self.toaster, self.id);
        let close = node()
            .part(use_button().control())
            .name(kivact_core::i18n::message("toast.close", "Close"))
            .on_press(move || toaster.dismiss(id))
            .child(icon("x"));
        self.view(self.protect(close), |r| r.close_recipe())
    }
}
