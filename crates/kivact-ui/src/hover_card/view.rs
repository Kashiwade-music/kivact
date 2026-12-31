//! Role: The hover card builder, its open timing and its rendering.

use crate::helpers::placement_over;
use crate::hover_card::look::{HoverCardTheme, VIEWPORT_MARGIN_VAR};
use kivact_core::state::{IntoText, IntoValue, Signal, Value, signal};
use kivact_core::style::use_theme;
use kivact_core::view::{
    Element, IntoView, Node, Role, SurfacePlacement, View, ViewFn, column, node, node_ref, overlay,
    show,
};
use kivact_interaction::{Delays, InteractionPolicy, use_hover_card};
use std::time::Duration;

use crate::hover_card::look::HoverCardSurfaceState;

/// Whether the trigger participates in focus opening.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FocusTrigger {
    #[default]
    /// Open when the existing trigger or preview gains focus.
    Auto,
    /// Also make the trigger keyboard focusable.
    Always,
    /// Only pointer or explicit opening requests open the preview.
    Never,
}
/// Whether the preview is open, and who decides it.
#[derive(Clone, Copy)]
enum CardOpen {
    /// The caller's binding is the sole authority.
    Controlled(Signal<bool>),
    /// The preview starts at this value and then follows its own behavior.
    Uncontrolled(bool),
}

// xtask-allow(state): independent: options of a builder, each written by its own modifier before the card is mounted
/// A floating preview with shared pointer corridor, focus, and dismissal
/// behavior. Built by [`hover_card`]; its modifiers go to its surface.
pub struct HoverCard {
    content: ViewFn,
    root: Node,
    placement: Option<SurfacePlacement>,
    timing: Delays,
    enabled: Value<bool>,
    focus: FocusTrigger,
    open: CardOpen,
    label: Option<Value<String>>,
}
/// A preview shown while the pointer is on its trigger or on itself; `content`
/// is built each time it opens. `.style(..)` styles the surface.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::hover_card;
/// use kivact::view::Placement;
///
/// fn author() -> impl IntoView {
///     hover_card(|| text("Joined in 2021"))
///         .placement(Placement::End)
///         .attach(button("@author"))
/// }
/// ```
#[track_caller]
pub fn hover_card<V: IntoView>(content: impl Fn() -> V + 'static) -> HoverCard {
    HoverCard {
        content: ViewFn::from(move |()| content()),
        root: node(),
        placement: None,
        timing: use_theme().get().ext::<InteractionPolicy>().hover_card,
        enabled: true.into_value(),
        focus: FocusTrigger::Auto,
        open: CardOpen::Uncontrolled(false),
        label: None,
    }
}
impl HoverCard {
    /// The side of the trigger it opens on: a
    /// [`Placement`](kivact_core::view::Placement), with an alignment and
    /// distances if they matter (`Placement::End.align(OverlayAlign::Start)`).
    /// What it leaves out comes from
    /// [`HoverCardTheme::placement`](crate::theme::HoverCardTheme::placement),
    /// by default centred below the trigger, 4 px away.
    pub fn placement(mut self, placement: impl Into<SurfacePlacement>) -> Self {
        self.placement = Some(placement.into());
        self
    }
    /// Override pointer entry delay; focus still opens immediately.
    pub fn open_delay(mut self, delay: Duration) -> Self {
        self.timing.open = delay;
        self
    }
    /// Override the delay after pointer and focus leave.
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.timing.close = delay;
        self
    }
    /// Use this binding as the sole authority for visibility.
    /// Pointer entry, departure and dismissal request writes; rejected writes
    /// are respected. An external close suppresses the current engagement.
    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.open = CardOpen::Controlled(open);
        self
    }
    /// Start visible until the first completed visit, unless an open binding is supplied.
    pub fn default_open(mut self, open: bool) -> Self {
        if !matches!(self.open, CardOpen::Controlled(_)) {
            self.open = CardOpen::Uncontrolled(open);
        }
        self
    }
    /// Gate all opening requests with a reactive condition.
    #[track_caller]
    pub fn enabled(mut self, enabled: impl IntoValue<bool>) -> Self {
        self.enabled = enabled.into_value();
        self
    }
    /// Use existing focusability, force a tab stop, or disable focus opening.
    pub fn focus_trigger(mut self, focus: FocusTrigger) -> Self {
        self.focus = focus;
        self
    }
    /// Give interactive content a dialog role and accessible name.
    #[track_caller]
    pub fn label(mut self, label: impl IntoText) -> Self {
        self.label = Some(label.into_text_value());
        self
    }
    /// Attach without replacing the trigger's role or existing handlers.
    pub fn attach<T: Element + IntoView>(self, trigger: T) -> View {
        let anchor = node_ref();
        let focus = self.focus;
        let requested = match self.open {
            CardOpen::Controlled(binding) => binding,
            CardOpen::Uncontrolled(initial) => signal(initial),
        };
        let behavior = use_hover_card(
            self.enabled,
            move || focus != FocusTrigger::Never,
            self.timing,
            requested,
        );
        let shown = behavior.is_open();
        let variants = self.root.authored().variants();
        let own_placement = self.placement;
        let trigger = trigger
            .node_ref(anchor)
            .with_node(|node| node.part(behavior.trigger()));
        let trigger = if focus == FocusTrigger::Always {
            trigger.focusable(true)
        } else {
            trigger
        };
        let modifiers = self.root.reusable_modifiers();
        let layer = show(shown, move || {
            let theme = use_theme().get();
            let of_theme = *theme.ext::<HoverCardTheme>().placement_value();
            let placement = placement_over(own_placement, of_theme);
            let part = kivact_core::custom::part(move |input| HoverCardSurfaceState {
                input,
                open: shown.get(),
                side: placement.side,
            });
            let state = part.state();
            let panel = crate::layer::with_recipe_style(
                column(crate::control_scope::outside_groups(&self.content)).part(part),
                |r: &HoverCardTheme| r.surface_recipe(),
                &variants,
                move || state.get(),
            )
            .absorb(modifiers());
            let layer = overlay(anchor, placement.side, panel)
                .placed(placement)
                .viewport_margin(theme.get(&VIEWPORT_MARGIN_VAR))
                .with_node(|node| node.part(behavior.content()));
            match self.label {
                Some(label) => layer.with_node(|node| node.role(Role::Dialog)).name(label),
                None => layer
                    .with_node(|node| node.role(Role::Group))
                    .name(kivact_core::i18n::message("hover_card.label", "Preview")),
            }
        });
        (trigger, layer).into_view()
    }
}

impl Element for HoverCard {
    fn node_mut(&mut self) -> &mut Node {
        &mut self.root
    }
}

impl IntoView for HoverCard {
    /// Nothing: a hover card is shown by the control it is
    /// [attached](HoverCard::attach) to.
    fn into_view(self) -> View {
        View::empty()
    }
}
