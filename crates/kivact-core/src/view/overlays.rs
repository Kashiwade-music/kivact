//! Role: Overlay stacking and popup management.
//!
//! Overlays and modals on the core side: the overlay builder, the modal
//! focus restore and the routing of keys the client applies while overlays
//! are open. The engine is the one authority for modals (`kivact-engine`,
//! `model/modal.rs`): it confines input, Tab order and focus, dismisses on
//! an outside press, and answers through its `Reader` which node an event
//! may reach (`admit_input`), the topmost shown modal (`active_modal`),
//! the overlay an Escape dismisses (`dismiss_target`) and whether a focus
//! restore may land (`can_take_focus`). Core keeps no index of overlays
//! and no admission state; its one modal job is queueing the restore
//! request when a modal overlay unmounts.
//!
//! Invariants:
//! - Admission is the engine's, asked once per event right before the event
//!   is dispatched (`crate::client::dispatch`): while a modal overlay is
//!   shown, `Activate`, `A11y`, `Wheel`, `File`, `TextChanged` and pointer
//!   presses, entries and hovers aimed at a node outside the topmost shown
//!   modal are dropped. The end of a drag that began before the modal
//!   opened (held moves, `Up`, `Cancel` to the node that got its `Down`)
//!   and `Leave` still are admitted; the end of any other drag outside the
//!   modal is not.
//! - Pointer, wheel and key handler chains that start inside the topmost
//!   shown modal stop at it (`ViewNodes::modal_boundary`, [`KeyRoute::stop`]): no
//!   handler behind the modal runs for input inside it.
//! - A key goes to the node the host names, else the focused node, else
//!   the topmost open modal, else the App's view (the first host node the
//!   App mounted below the root), else the root; a target outside the
//!   modal is replaced by the modal ([`key_route`]), and the key bubbles to
//!   the ancestors from there. Starting at the App's view when neither a
//!   focus nor a modal exists is the contract that makes a top-level
//!   `on_key` a window-wide shortcut. A key that reached the App's view
//!   only because nothing has the focus does not activate it (no Enter or
//!   Space activation, [`KeyRoute::activates`]).
//! - An Escape (no modifiers, not a repeat) that no key handler returned
//!   `Handled::Yes` for dismisses the topmost shown overlay offering
//!   `Dismiss`, inside the modal when one is shown ([`escape_dismisses`],
//!   `Reader::dismiss_target`).
//! - A modal overlay gives the focus back to the node that had it when the
//!   overlay mounted, once it unmounts: the restore is a cleanup of the
//!   owner it was mounted under, like every node's unmount. A focus request
//!   of the App wins, and a node that went away, is hidden, disabled or
//!   outside a modal that stays open does not get it back (the one restore
//!   rule of `crate::view::requests`, the engine's `Reader::can_take_focus`).

use std::panic::Location;
use std::rc::Rc;

use kivact_engine::api::PropValue;
use kivact_engine::contract::NodeType;
use kivact_runtime::HandlerResult;
use kivact_runtime::Owner;
use kivact_runtime::driver::EffectKind;
use kivact_runtime::driver::Runtime;
use kivact_runtime::{ErrorKind, UiError};
use kivact_types::{A11yRequest, NodeId, OverlayProps};

use kivact_runtime::{IntoValue, Prop as InputProp};

use crate::view::descriptor::{IntoView, Mcx, View, view_fn};
use crate::view::element_data::{Content, Element, Node};
use crate::view::input::{DismissReason, Key, KeyEvent, Modifiers};
use crate::view::mount::mount_host;
use crate::view::node_ref::{self, NodeRef};
use crate::view::state::ViewState;
use crate::view::{A11yAction, focus, requests};
use kivact_style::draw::Point;

/// Placement of an overlay relative to its anchor. When the overlay does
/// not fit on that side, the host flips it to the opposite one (`Below` ↔
/// `Above`, `Start` ↔ `End`); it is then kept inside the window.
///
/// `Below`: Below the anchor.
///
/// `Above`: Above the anchor.
///
/// `Start`: Before the anchor in the reading direction.
///
/// `End`: After the anchor in the reading direction.
///
/// `Center`: Centered on the anchor.
#[doc(inline)]
pub use kivact_types::Placement;

/// Alignment of an overlay along its anchor's edge: where the overlay sits
/// on the side [`Placement`] chose. It is not the flex `Align` of a
/// container's children.
///
/// With `Placement::Below`, `Start` lines the overlay's start edge up with
/// the anchor's, `Center` centres it on the anchor and `End` lines its end
/// edge up with the anchor's. A start or end that would overflow the window
/// flips to the other one when that fits.
///
/// `Start`: At the anchor's start edge.
///
/// `Center`: Centred on the anchor.
///
/// `End`: At the anchor's end edge.
#[doc(inline)]
pub use kivact_types::OverlayAlign;

/// Where a surface opens: a [`Placement`] side, with an optional
/// [`OverlayAlign`] and offset (`Placement::Below.align(..).offset(..)`).
/// A bare `Placement` converts into one.
#[doc(inline)]
pub use kivact_types::SurfacePlacement;

/// Where an overlay is placed, chosen by its constructor: the reactive source
/// of [`kivact_types::OverlayAt`] (the same two cases).
enum Place {
    /// [`overlay`]: against the node `node` is bound to; `at_least_width`,
    /// how much wider than it, from [`Overlay::at_least_anchor_width`] and
    /// [`Overlay::wider_than_anchor`].
    Anchor {
        node: NodeRef,
        at_least_width: Option<InputProp<f64>>,
    },
    /// [`overlay_at`]: at a window point, constant or reactive.
    /// `width_misuse`: the name of the anchor width setting called on it and
    /// where, reported once at mount and ignored (a point has no width).
    Point {
        point: InputProp<Point>,
        width_misuse: Option<(&'static str, &'static Location<'static>)>,
    },
}

// xtask-allow(state): independent: viewport_margin, keep_anchor_clear and modal are separate builder settings, each written only by its own by-value builder; node_mut, the only &mut self method, lends root and writes none of them
/// Out-of-flow layer (popup, menu, tooltip). Built by [`overlay`] and
/// [`overlay_at`].
pub struct Overlay {
    place: Place,
    placement: InputProp<Placement>,
    align: InputProp<OverlayAlign>,
    offset: InputProp<f64>,
    align_offset: InputProp<f64>,
    /// The nodes [`Overlay::line_up`] puts over each other: inside, outside.
    line_up: Option<(NodeRef, NodeRef)>,
    viewport_margin: Option<InputProp<f64>>,
    keep_anchor_clear: bool,
    modal: bool,
    child: View,
    /// Holds the modifiers (`Element`); its content and children are unused.
    root: Node,
    at: &'static Location<'static>,
}

/// Show `child` in an out-of-flow layer placed relative to the node bound to
/// `anchor` (a popup, menu or tooltip). The host flips it to the other side
/// of the anchor when it does not fit and keeps it inside the window; with
/// an unbound anchor it is centered in the window. `.align(..)` lines it up
/// with the anchor's start, centre or end, `.offset(px)` leaves a gap,
/// `.modal()` blocks input to the rest of the window while it is
/// shown, and `.on_dismiss(f)` closes it on an outside press or Escape.
///
/// ```
/// # use kivact_core as kivact;
/// use kivact::state::{signal};
/// use kivact::view::{IntoView, Element, Role, node, node_ref, show, text};
/// use kivact::view::{OverlayAlign, Placement, overlay};
/// fn menu_button() -> impl IntoView {
///     let open = signal(false);
///     let button = node_ref();
///     (
///         node()
///             .node_ref(button)
///             .role(Role::Button)
///             .on_press(move || open.set(true)),
///         // .menu--right { top: calc(100% + 6px); right: 0 }
///         show(open, move || {
///             overlay(button, Placement::Below, text("Menu"))
///                 .align(OverlayAlign::End)
///                 .offset(6)
///                 .on_dismiss(move |_| open.set(false))
///         }),
///     )
/// }
/// ```
///
/// An overlay is the floating layer of a component (menus, popovers,
/// tooltips, dialogs): placed at an anchor, flipped and kept in the
/// window, with Dismiss and modal semantics. A box that stays put in the
/// window (a toast stack, an off-canvas sidebar and its scrim) is
/// `style().position(Position::Fixed)` with insets instead.
#[track_caller]
pub fn overlay(
    anchor: NodeRef,
    placement: impl IntoValue<Placement>,
    child: impl IntoView,
) -> Overlay {
    Overlay {
        place: Place::Anchor {
            node: anchor,
            at_least_width: None,
        },
        placement: placement.into_prop(),
        align: InputProp::constant(OverlayAlign::Start),
        offset: InputProp::constant(0.0),
        align_offset: InputProp::constant(0.0),
        line_up: None,
        viewport_margin: None,
        keep_anchor_clear: false,
        modal: false,
        child: child.into_view(),
        root: Node::new(Content::Box, None),
        at: Location::caller(),
    }
}

/// Show `child` in an out-of-flow layer placed at a window point (a
/// context menu at the pointer: `PointerEvent::window_pos`; a pie menu
/// centered on it with `Placement::Center`), constant or reactive. It
/// flips and stays inside the window like [`overlay`]; the press that
/// dismisses it is any press outside its subtree.
///
/// ```
/// # use kivact_core as kivact;
/// use kivact::state::{signal};
/// use kivact::view::{IntoView, MouseButton, Node, Element, show_some};
/// use kivact::geometry::{Point};
/// use kivact::view::{Placement, PointerEvent};
/// use kivact::view::{View, overlay_at};
/// fn with_context_menu(area: Node, menu: impl Fn() -> View + 'static) -> impl IntoView {
///     let at = signal(None::<Point>);
///     (
///         area.on_pointer(move |e: PointerEvent| {
///             if let kivact::view::PointerPhase::Down(press) = e.phase()
///                 && press.button == kivact::view::MouseButton::Secondary
///             {
///                 at.set(Some(e.window_pos()));
///             }
///         }),
///         show_some(at, move |p| {
///             overlay_at(p, Placement::Below, menu()).on_dismiss(move |_| at.set(None))
///         }),
///     )
/// }
/// ```
#[track_caller]
pub fn overlay_at(
    point: impl IntoValue<Point>,
    placement: impl IntoValue<Placement>,
    child: impl IntoView,
) -> Overlay {
    Overlay {
        place: Place::Point {
            point: point.into_prop(),
            width_misuse: None,
        },
        placement: placement.into_prop(),
        align: InputProp::constant(OverlayAlign::Start),
        offset: InputProp::constant(0.0),
        align_offset: InputProp::constant(0.0),
        line_up: None,
        viewport_margin: None,
        keep_anchor_clear: false,
        modal: false,
        child: child.into_view(),
        root: Node::new(Content::Box, None),
        at: Location::caller(),
    }
}

impl Overlay {
    /// Where along the anchor's side it sits: its start (the default),
    /// centre or end. `overlay(menu_button, Placement::Below, ..)
    /// .align(OverlayAlign::End)` lines its right edge up with the button's
    /// (CSS `right: 0`); a submenu `overlay(item, Placement::End, ..)` sits
    /// top-aligned with its item by default. A start or end that would
    /// overflow the window flips to the other one when that fits.
    pub fn align(mut self, align: impl IntoValue<OverlayAlign>) -> Self {
        self.align = align.into_prop();
        self
    }

    /// The gap between the anchor and the overlay in logical px (CSS
    /// `top: calc(100% + 6px)` is `.offset(6)` below the anchor); it
    /// follows the overlay when it flips to the other side.
    pub fn offset(mut self, px: impl IntoValue<f64>) -> Self {
        self.offset = px.into_prop();
        self
    }

    /// Move the overlay along the anchor's side from where its alignment puts
    /// it, in logical px: inwards from an aligned edge, forwards when centred.
    pub fn align_offset(mut self, px: impl IntoValue<f64>) -> Self {
        self.align_offset = px.into_prop();
        self
    }

    /// Take the alignment, the gap and the move along the side that
    /// `placement` asks for; what it leaves open keeps the overlay's own.
    pub fn placed(self, placement: SurfacePlacement) -> Self {
        let layer = match placement.align {
            Some(align) => self.align(align),
            None => self,
        };
        let layer = match placement.offset {
            Some(offset) => layer.offset(offset),
            None => layer,
        };
        match placement.align_offset {
            Some(align_offset) => layer.align_offset(align_offset),
            None => layer,
        }
    }

    /// Lay the overlay over its anchor so that `inside`, a node of the
    /// overlay, covers `outside`: their start edges and vertical centres meet.
    /// It is then kept inside the window. While either is bound to no node the
    /// overlay is on its side of the anchor. A select's list uses it to open
    /// with the chosen option on the trigger's text.
    pub fn line_up(mut self, inside: NodeRef, outside: NodeRef) -> Self {
        self.line_up = Some((inside, outside));
        self
    }

    /// Inset the available window area by this many logical pixels.
    /// Overrides the theme's `Theme::overlay_margin`.
    pub fn viewport_margin(mut self, px: impl IntoValue<f64>) -> Self {
        self.viewport_margin = Some(px.into_prop());
        self
    }

    /// Prefer placements that leave the anchor clear when viewport fitting is active.
    pub fn keep_anchor_clear(mut self) -> Self {
        self.keep_anchor_clear = true;
        self
    }

    /// Block input to the rest of the window while the overlay is shown.
    pub fn modal(mut self) -> Self {
        self.modal = true;
        self
    }

    /// Make the overlay at least as wide as its anchor (CSS
    /// `min-width: var(--anchor-width)`): the host raises its minimum width
    /// to the anchor's layout width before laying it out, in the same frame,
    /// and follows the anchor when its width changes. A wider content
    /// keeps its width; a percentage or `auto` minimum width of the overlay
    /// gives way to the anchor's. On an overlay placed at a point
    /// ([`overlay_at`]) it is reported once at mount
    /// (`ErrorKind::Unsupported`) and ignored; with an unbound anchor it does
    /// nothing. A select's list under its trigger uses it.
    #[track_caller]
    pub fn at_least_anchor_width(self) -> Self {
        self.anchor_width("at_least_anchor_width", InputProp::constant(0.0))
    }

    /// [`at_least_anchor_width`](Self::at_least_anchor_width) and `extra` px
    /// more, constant or reactive (CSS
    /// `min-width: calc(var(--anchor-width) + extra)`). An `extra` that is
    /// not finite counts as 0.
    #[track_caller]
    pub fn wider_than_anchor(self, extra: impl IntoValue<f64>) -> Self {
        self.anchor_width("wider_than_anchor", extra.into_prop())
    }

    /// `method`, the setting the caller wrote: at least `extra` px wider than
    /// the anchor.
    #[track_caller]
    fn anchor_width(mut self, method: &'static str, extra: InputProp<f64>) -> Self {
        match &mut self.place {
            Place::Anchor { at_least_width, .. } => *at_least_width = Some(extra),
            Place::Point { width_misuse, .. } => *width_misuse = Some((method, Location::caller())),
        }
        self
    }

    /// Ask to close: `f` runs with the [`DismissReason`] when a pointer
    /// press lands outside the overlay and outside its anchor (the host),
    /// when Escape reaches no key handler that returns `Handled::Yes` and
    /// this is the topmost overlay offering it (the core), and on an
    /// assistive technology's Dismiss action (hosts expose only nodes with
    /// a role to assistive technology: give the overlay one, such as
    /// `Role::Menu` or `Role::Dialog`, for its Dismiss to reach it).
    /// Closing is up to `f` (usually it sets the signal that shows the
    /// overlay; ignore the reason with `|_|`). A transactional editor can
    /// commit on an outside press and restore its original value on Escape.
    /// Registering it again replaces the earlier handler, as for
    /// `.a11y_action(A11yAction::Dismiss, ..)`.
    pub fn on_dismiss<F, R>(mut self, f: F) -> Self
    where
        F: Fn(DismissReason) -> R + 'static,
        R: HandlerResult,
    {
        self.root
            .common
            .offer_a11y_event(A11yAction::Dismiss, move |event| f(dismiss_reason(&event)));
        self
    }

    /// Append a popup controller's dismissal behavior after an existing
    /// callback. An error prevents the appended behavior. Ordinary dismissal
    /// registration still replaces this single accessibility action.
    pub fn on_dismiss_default<F, R>(mut self, f: F) -> Self
    where
        F: Fn(DismissReason) -> R + 'static,
        R: HandlerResult,
    {
        let action = A11yAction::Dismiss;
        let entries = &mut self.root.common.handlers.a11y;
        let previous = entries
            .iter()
            .find(|(a, _)| *a == action)
            .map(|(_, h)| h.clone());
        let handler = kivact_runtime::Handler::from_fn(move |event| {
            let reason = dismiss_reason(&event);
            if let Some(previous) = &previous {
                previous.call(event)?;
            }
            f(reason).into_outcome().map(|_| ())
        });
        match entries.iter_mut().find(|(a, _)| *a == action) {
            Some(entry) => entry.1 = handler,
            None => entries.push((action, handler)),
        }
        self
    }
}

/// The reason of a dismissal request: only `Dismiss` requests reach the
/// Dismiss handler slot.
fn dismiss_reason(event: &crate::view::A11yEvent) -> DismissReason {
    match event.request {
        A11yRequest::Dismiss(reason) => reason,
        _ => unreachable!("invariant: the Dismiss slot receives only Dismiss requests"),
    }
}

impl Element for Overlay {
    fn node_mut(&mut self) -> &mut Node {
        &mut self.root
    }
}

/// The theme's overlay margin, read in the theme in effect (tracked).
fn theme_overlay_margin() -> f64 {
    kivact_style::use_theme()
        .get()
        .get(&kivact_style::control::OVERLAY_MARGIN_VAR)
}

/// Report an anchor width setting on an overlay placed at a point.
fn report_width_misuse(cx: &Mcx<'_>, place: &Place) {
    if let Place::Point {
        width_misuse: Some((method, loc)),
        ..
    } = place
    {
        cx.rt.report(
            Some(cx.owner),
            UiError::new(
                ErrorKind::Unsupported,
                format!(
                    "`.{method}()` on an overlay placed at a point (`overlay_at`): a point has no width; ignored"
                ),
                Some(loc),
            ),
        );
    }
}

/// The nodes of [`Overlay::line_up`] once both are bound.
fn bound_line_up((inside, outside): &(NodeRef, NodeRef)) -> Option<kivact_types::LineUp> {
    Some(kivact_types::LineUp {
        inside: node_ref::node_value(inside)?,
        outside: node_ref::node_value(outside)?,
    })
}

impl IntoView for Overlay {
    fn into_view(self) -> View {
        view_fn(move |cx| {
            let Overlay {
                place,
                placement,
                align,
                offset,
                align_offset,
                line_up,
                viewport_margin,
                keep_anchor_clear,
                modal,
                child,
                root,
                at,
            } = self;
            let mut common = root.into_modifiers(cx, "an overlay", at);
            let part_modal = std::mem::take(&mut common.part_modal);
            let modal = modal || part_modal;
            report_width_misuse(cx, &place);
            let id = mount_host(cx, NodeType::Overlay, common, Some(at));
            let weak = cx.weak();
            cx.effect(EffectKind::Render, at, move || {
                let at_place = match &place {
                    Place::Anchor {
                        node,
                        at_least_width,
                    } => kivact_types::OverlayAt::Anchor {
                        node: node_ref::node_value(node),
                        at_least_width: at_least_width.as_ref().map(InputProp::get),
                    },
                    Place::Point { point, .. } => {
                        kivact_types::OverlayAt::Point(kivact_runtime::Prop::get(point))
                    }
                };
                if let Some(rt) = weak.upgrade() {
                    let props = OverlayProps {
                        at: at_place,
                        placement: placement.get(),
                        align: align.get(),
                        offset: offset.get(),
                        align_offset: align_offset.get(),
                        line_up: line_up.as_ref().and_then(bound_line_up),
                        fit: Some(kivact_types::OverlayFit {
                            margin: viewport_margin
                                .as_ref()
                                .map_or_else(theme_overlay_margin, InputProp::get),
                            keep_anchor_clear,
                            rtl: crate::view::use_direction() == crate::view::ReadingDirection::Rtl,
                        }),
                        modal,
                    };
                    ViewState::tree_mut(&rt).update(
                        id,
                        PropValue::Overlay(props),
                        rt.running_effect(),
                    );
                }
            });
            child.mount_into(cx, id);
            if modal {
                restore_focus_on_unmount(cx.rt, cx.window, cx.owner, id);
            }
            id
        })
    }
}

/// When the modal overlay `id` (mounted under `owner`) unmounts, give the
/// focus back to the node that had it now, if that node is still live and
/// the focus is inside the removed overlay or nowhere. A node removed,
/// hidden, disabled or made unfocusable in the meantime, or outside the
/// modal that stays open, gets no request and no error, and a
/// `NodeRef::focus` the App asks for in the same turn wins
/// (`requests::flush_focus`, `Reader::can_take_focus`).
fn restore_focus_on_unmount(
    rt: &Rc<Runtime>,
    window: kivact_types::WindowId,
    owner: Owner,
    id: NodeId,
) {
    let Some(opener) = focus::focused(rt, window) else {
        return;
    };
    let visible = ViewState::of(rt)
        .focus_keys(window)
        .is_some_and(|keys| keys.focus.get_untracked().is_some_and(|key| key.visible));
    let scope = ModalScope {
        rt: Rc::downgrade(rt),
        window,
        opener,
        id,
        visible,
    };
    owner.store("ModalScope", Rc::new(scope), Location::caller());
}
struct ModalScope {
    rt: std::rc::Weak<Runtime>,
    window: kivact_types::WindowId,
    opener: kivact_types::FocusTarget,
    id: NodeId,
    visible: bool,
}
impl Drop for ModalScope {
    fn drop(&mut self) {
        let Self {
            rt: weak,
            window,
            opener,
            id,
            visible,
        } = self;
        let (window, opener, id, visible) = (*window, *opener, *id, *visible);
        let Some(rt) = weak.upgrade() else { return };
        let back = {
            let tree = ViewState::tree(&rt);
            let inside = |target: kivact_types::FocusTarget| {
                let f = target.node;
                // Already deleted with the overlay, or still under it.
                !tree.contains(f)
                    || std::iter::successors(Some(f), |n| tree.reader().parent(*n)).any(|n| n == id)
            };
            tree.contains(opener.node) && focus::focused(&rt, window).is_none_or(inside)
        };
        if back {
            requests::request_restore_focus(&rt, opener, None, visible);
        }
    }
}

/// Where a key goes and where its handler chain stops (see [`key_route`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyRoute {
    /// The node the host named, else the focused node; no modal is open, so
    /// the chain runs to the root.
    Focused { target: NodeId },
    /// A modal is shown: the named or focused node inside it, else the modal
    /// itself; the chain stops at `modal`.
    Modal { target: NodeId, modal: NodeId },
    /// Nothing is named or focused and no modal is open: the App's view (else
    /// the root) sees the key, so window-level shortcuts work; an unhandled
    /// Enter or Space does not activate it.
    Unfocused { view: NodeId },
}

impl KeyRoute {
    /// The first node of the chain.
    pub(crate) fn target(self) -> NodeId {
        match self {
            Self::Focused { target } | Self::Modal { target, .. } => target,
            Self::Unfocused { view } => view,
        }
    }

    /// The topmost shown modal, where the chain stops.
    pub(crate) fn stop(self) -> Option<NodeId> {
        match self {
            Self::Modal { modal, .. } => Some(modal),
            Self::Focused { .. } | Self::Unfocused { .. } => None,
        }
    }

    /// Whether an unhandled Enter or Space activates the target: not when the
    /// key reached the App's view (or the root) only because nothing has the
    /// focus and no modal is open.
    pub(crate) fn activates(self) -> bool {
        !matches!(self, Self::Unfocused { .. })
    }
}

/// The route of a key the host aimed at `named` in `window`: that node, else
/// the focused node, else the topmost open modal, else the App's view (so
/// window-level shortcuts on it see keys while nothing has the focus),
/// else the root; a target outside the open modal is replaced by the
/// modal, and the chain stops at the modal.
pub(crate) fn key_route(
    rt: &Runtime,
    window: kivact_types::WindowId,
    named: Option<NodeId>,
) -> KeyRoute {
    let focused = focus::focused(rt, window).map(|f| f.node);
    let tree = ViewState::tree(rt);
    let modal = tree.reader().active_modal(window);
    let chosen = named.or(focused);
    match modal {
        Some(modal) => KeyRoute::Modal {
            target: chosen
                .filter(|t| tree.is_within(*t, modal))
                .unwrap_or(modal),
            modal,
        },
        None => match chosen {
            Some(target) => KeyRoute::Focused { target },
            None => {
                let root = tree.root(window).unwrap_or(NodeId(1));
                KeyRoute::Unfocused {
                    view: tree
                        .reader()
                        .children(root)
                        .first()
                        .copied()
                        .unwrap_or(root),
                }
            }
        },
    }
}

/// The overlay a key in `window` no handler returned `Handled::Yes` for
/// dismisses: an Escape without modifiers that is not a repeat goes to the
/// topmost shown overlay offering `Dismiss` (inside the modal when one is
/// shown), as the engine decides.
pub(crate) fn escape_dismisses(
    rt: &Runtime,
    window: kivact_types::WindowId,
    e: &KeyEvent,
) -> Option<NodeId> {
    if e.repeat() || e.key() != Key::Escape || e.modifiers() != Modifiers::default() {
        return None;
    }
    ViewState::tree(rt).reader().dismiss_target(window)
}
