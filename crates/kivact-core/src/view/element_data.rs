//! Role: The element type and the modifier contract of every element builder.
//!
//! `Node` and `Element` are defined here, below the element builders in
//! `view` (`overlay`, `virtual_list`) that hold a `Node` and implement
//! `Element`; `kivact::view` re-exports them and holds the primitives
//! that construct a `Node`.
//!
//! Invariant: what a node is (a box, a text, an image) is fixed by the
//! function that made it. A setting that only one kind of node can show
//! (`child`, `draw`, `fit`, ...) given to another kind is reported once at
//! mount as `ErrorKind::Unsupported`, located at the node, and dropped; it
//! never reaches the host.

use crate::state::Value;
use crate::view::part_data::PartBinding;
use crate::view::tree::Handlers;
use crate::view::{MouseButton, PointerId};
use kivact_runtime::driver::Runtime;
use kivact_runtime::{Owner, Trigger};
use kivact_style::asset::ImageFit;
use kivact_style::draw::RegionId;
use kivact_types::NodeId;
use kivact_types::cell::{Generation, ReportOnceSet};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::Location;
use std::rc::{Rc, Weak};

use kivact_engine::contract::NodeType;

use crate::state::{IntoText, IntoValue};
use crate::view::HandlerResult;
use crate::view::View;
use crate::view::descriptor::Mcx;
use crate::view::input::{FileEvent, KeyEvent, PointerEvent, WheelEvent};
use crate::view::node_ref::NodeRef;
use crate::view::span::Span;
use kivact_runtime::Prop as InputProp;
use kivact_runtime::{ErrorKind, IntoHandler, UiError};
use kivact_style::Style;

use super::exit_layout::ExitLayout;
use kivact_style::asset::Asset;
use kivact_style::draw::{Draw, IntrinsicSize, Size};

/// What a node shows.
pub(crate) enum Content {
    /// A flex container of its children.
    Box,
    /// A run of text.
    Plain(InputProp<String>),
    /// A paragraph of styled spans.
    Rich(InputProp<Vec<Span>>),
    /// An image.
    Image(InputProp<Asset>),
}

impl Content {
    pub(crate) fn kind(&self) -> NodeType {
        match self {
            Content::Box => NodeType::Box,
            Content::Plain(_) | Content::Rich(_) => NodeType::Text,
            Content::Image(_) => NodeType::Image,
        }
    }
}

/// An element: a box (`node()`, `column`, `row`, `stack`, `grid`,
/// `scroll`, `spacer`, `canvas`), a text (`text`, `rich_text`) or an image
/// (`image`). Its everyday modifiers (`style`, `name`, `on_press`, `draw`,
/// ...) are the methods of [`Element`] (in the prelude), which a
/// component holding a root `Node` implements to get them. The semantics a
/// node of your own declares ([`role`](Self::role), [`checked`](Self::checked),
/// [`expanded`](Self::expanded), [`selected`](Self::selected),
/// [`value_text`](Self::value_text)) and [`part`](Self::part) are its own
/// methods too, so `node().role(..)` needs no import; a component's builder
/// gets them, for its root, from [`Node`](crate::view::Node). The
/// settings that mean something only on one kind of node are its own methods
/// ([`child`](Self::child) for a box, [`fit`](Self::fit) and
/// [`monochrome`](Self::monochrome) for an image). Text properties (font, wrap, line clamp, alignment, overflow)
/// are style properties, inherited by the texts inside a node.
pub struct Node {
    pub(crate) content: Content,
    pub(crate) common: Common,
    pub(crate) children: Vec<View>,
    pub(crate) modifiers: Vec<Modifier>,
    /// Later caller patches visible to a part while its transformation runs.
    pub(crate) semantic_reads: Vec<crate::view::semantics_data::SemanticsPatch>,
    /// Where the node was created; `None` for a plain string child, which
    /// diagnostics show with the location of its nearest located ancestor.
    pub(crate) at: Option<&'static Location<'static>>,
}

impl Node {
    /// A node showing `content`, located at `at`.
    pub(crate) fn new(content: Content, at: Option<&'static Location<'static>>) -> Self {
        Node {
            content,
            common: Common::default(),
            children: Vec::new(),
            modifiers: Vec::new(),
            semantic_reads: Vec::new(),
            at,
        }
    }
}

impl Node {
    /// The modifiers of an element builder that mounts its own host node
    /// (`overlay`, `virtual_list`) and keeps them in a `Node` it holds for
    /// `Element`. The node's content and children are unused. A draw
    /// layer or size hint that such a builder cannot show is reported once,
    /// located at the builder, and dropped.
    pub(crate) fn into_modifiers(
        self,
        cx: &Mcx<'_>,
        what: &str,
        at: &'static Location<'static>,
    ) -> Common {
        let Node {
            mut common,
            children,
            ..
        } = self.resolve_modifiers();
        debug_assert!(
            children.is_empty(),
            "{what} keeps its modifiers in a Node and takes no children there"
        );
        let mut misused: Vec<&str> = Vec::new();
        if common.draw.take().is_some() {
            misused.push("draw");
        }
        if common.draw_over.take().is_some() {
            misused.push("draw_over");
        }
        if common.intrinsic.take().is_some() {
            misused.push("intrinsic_size");
        }
        if !misused.is_empty() {
            let list = misused
                .iter()
                .map(|m| format!("`.{m}(..)`"))
                .collect::<Vec<_>>()
                .join(", ");
            cx.rt.report(
                Some(cx.owner),
                UiError::new(
                    ErrorKind::Unsupported,
                    format!("{list} on {what}, which cannot show it; dropped"),
                    Some(at),
                ),
            );
        }
        common
    }
}

/// The everyday modifiers of every element: implemented by [`Node`] and by
/// every component builder that holds a root `Node`. A component implements
/// [`node_mut`](Self::node_mut) (one line), and `style`, `name`, `disabled`,
/// `test_id`, `on_key`, `on_press`, `draw`, ... all apply to its root. The
/// semantics that belong to what the component is (`role`, `checked`,
/// `expanded`, `selected`, `value_text`), attaching a part, the extra
/// semantics, handler layering and `draw_over` are the methods of
/// [`Node`](crate::view::Node): a component decides what its own
/// `checked` or `role` is, so a caller does not set them from outside.
///
/// ```
/// # use kivact_core as kivact;
/// use kivact::style::{style};
/// use kivact::view::{IntoView, Node, Element, node};
/// use kivact::view::View;
///
/// pub struct Card { root: Node }
///
/// impl Element for Card {
///     fn node_mut(&mut self) -> &mut Node { &mut self.root }
/// }
/// impl IntoView for Card {
///     fn into_view(self) -> View { self.root.into_view() }
/// }
///
/// fn card() -> Card { Card { root: node() } }
///
/// let _ = card().name("Profile").style(style().margin(4));
/// ```
///
/// `Node`, `Overlay` and `VirtualList` implement it too. A modifier written
/// after the component's own settings wins. `draw`
/// and `intrinsic_size` mean something on a box (and
/// `intrinsic_size` on an image too); on another node they are reported
/// once at mount (`ErrorKind::Unsupported`). `Node::{child, region,
/// fit, monochrome}` are not part of it: a component exposes
/// what its children and states mean through its own methods.
///
/// Every `on_*` handler runs untracked: a `get` in it reads the current
/// value and subscribes nothing, so it needs no `get_untracked`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an element: it needs IntoView and Element",
    note = "implement IntoView and Element for the builder holding your root Node"
)]
pub trait Element: crate::view::descriptor::IntoView + Sized {
    /// The root node the modifiers apply to.
    #[doc(hidden)]
    fn node_mut(&mut self) -> &mut Node;

    /// Transform the root node while retaining this component builder.
    fn with_node(mut self, f: impl FnOnce(Node) -> Node) -> Self {
        let root = self.node_mut();
        let placeholder = Node::new(Content::Box, None);
        *root = f(std::mem::replace(root, placeholder));
        self
    }

    /// Test identifier for the `*_by_test_id` queries. Takes any
    /// string (`"save"`, `format!("row-{id}")`). It is not scoped:
    /// a query matching several nodes fails and lists them all;
    /// narrow it with `Screen::within`.
    #[track_caller]
    fn test_id(mut self, id: impl Into<String>) -> Self {
        self.node_mut()
            .common
            .semantic(kivact_runtime::Prop::constant(id.into()), |s, value| {
                s.test_id = Some(value)
            });
        self
    }

    /// Bind `r` to this node once it is mounted. Several refs can be
    /// bound to one node (a component's own and the user's): each
    /// `.node_ref(..)` adds one, none replaces another.
    fn node_ref(mut self, r: NodeRef) -> Self {
        self.node_mut().common.node_ref.push(r);
        self
    }

    /// Animate from the last box of the node that had the same id (Framer
    /// Motion `layoutId`). Uses this node's `layout_transition`; without one
    /// nothing animates.
    fn layout_id(mut self, id: impl Into<String>) -> Self {
        self.node_mut().common.layout_id = Some(std::sync::Arc::from(id.into()));
        self
    }

    /// Add a style layer, constant or reactive. Layers merge in
    /// call order: a property set by a later layer wins, the
    /// properties it leaves unset keep their earlier values. A
    /// builder sets its own base style first, so `.style(..)`
    /// written after it overrides only what it sets. A closure that
    /// reads [`use_theme`](crate::style::use_theme) is
    /// recomputed when the theme visible at the node changes:
    /// `.style(move || use_theme().with(|t| style().padding(t.get(&kivact::style::space::MD_VAR))))`.
    #[track_caller]
    fn style(mut self, s: impl IntoValue<Style>) -> Self {
        self.node_mut()
            .common
            .push_style(s.into_prop(), Location::caller());
        self
    }

    /// Add a kit recipe's style layer (DevTools shows its name).
    #[doc(hidden)]
    fn recipe_style(mut self, name: RecipeName, s: impl IntoValue<Style>) -> Self {
        self.node_mut()
            .common
            .push_recipe_style(name, s.into_prop(), Location::caller());
        self
    }

    /// Choose a look of the component: a value of a variant type its theme's
    /// recipes know (`ButtonVariant::Ghost`, a kit's own enum). One value per
    /// type; a later one replaces an earlier one. A theme that does not know the
    /// type draws the plain look. It may be reactive (`move || ..`, a `Signal`).
    #[track_caller]
    fn variant<V: crate::view::Variant>(mut self, v: impl IntoValue<V>) -> Self {
        self.node_mut()
            .common
            .variants
            .get_or_insert_with(Default::default)
            .set(v.into_prop());
        self
    }

    /// Accessible name.
    #[track_caller]
    fn name(mut self, v: impl IntoText) -> Self {
        self.node_mut().common.set_name(v.into_text());
        self
    }

    /// Accessible description.
    #[track_caller]
    fn description(mut self, v: impl IntoText) -> Self {
        self.node_mut().common.set_description(v.into_text());
        self
    }

    /// Disabled state (semantics and the `disabled` style). A component
    /// reads it with
    /// [`accessible_disabled`](crate::view::Node::accessible_disabled)
    /// and gives it to its behavior, so this one definition disables the
    /// component's own input too.
    /// Suppresses activation, key and wheel callbacks, and pointer
    /// Down/Move/Up on this node; enabled descendants remain interactive.
    /// Pointer Enter/Leave remain available for explanations, and Cancel
    /// ends an existing drag when the capturing node becomes disabled.
    /// Unhandled wheels continue to enabled ancestors and native scrolling.
    #[track_caller]
    fn disabled(mut self, v: impl IntoValue<bool>) -> Self {
        self.node_mut().common.set_disabled(v.into_prop());
        self
    }

    /// Report an invalid value to assistive technology. A component that
    /// draws an invalid look reads it with
    /// [`accessible_invalid`](crate::view::Node::accessible_invalid).
    #[track_caller]
    fn invalid(mut self, value: impl IntoValue<bool>) -> Self {
        self.node_mut().common.set_invalid(value.into_prop());
        self
    }

    /// Set how this node lays out when it is the root of a removed subtree.
    /// Absolute, fixed and overlay nodes already occupy no slot in normal flow.
    fn exit_layout(mut self, layout: ExitLayout) -> Self {
        self.node_mut().common.exit_layout = Some(layout);
        self
    }

    /// Run after this node, when directly removed, is no longer drawn.
    /// The callback runs once even when the removal has no animation or an
    /// ancestor cuts the animation short. Create it outside the removed
    /// branch so its owner can still be alive when the exit finishes.
    #[track_caller]
    fn on_exit_complete<M>(mut self, callback: impl IntoHandler<(), M>) -> Self {
        // A callback whose owner was removed with the node answers `Disposed`
        // and does not run; a closure, or a callback of a live owner, runs.
        let handler = callback.into_handler();
        self.node_mut().common.exit_complete = Some(kivact_runtime::Handler::from_fn(move |()| {
            match handler.call(()) {
                Err(error) if matches!(error.kind(), ErrorKind::Disposed { .. }) => Ok(()),
                result => result.map(|_| ()),
            }
        }));
        self
    }

    /// Hide the node and its subtree.
    #[track_caller]
    fn hidden(mut self, v: impl IntoValue<bool>) -> Self {
        self.node_mut().common.set_hidden(v.into_prop());
        self
    }

    /// Whether the pointer hits the node and its subtree (default `true`).
    /// With `false` the pointer passes through them to what lies behind,
    /// as CSS `pointer-events: none`: no hover, press or wheel reaches
    /// them, which suits a floating card that follows the pointer.
    /// Keyboard focus and assistive technology are unaffected.
    fn hit_testable(mut self, on: impl IntoValue<bool>) -> Self {
        self.node_mut().common.hit_testable = Some(on.into_prop());
        self
    }

    /// Whether the node takes keyboard focus, overriding the builder's default.
    /// Reactive values support a roving tab stop without replacing nodes:
    /// only the selected tab or segment is a Tab stop, and the stop moves
    /// while the nodes stay.
    #[track_caller]
    fn focusable(mut self, on: impl IntoValue<bool>) -> Self {
        self.node_mut().common.set_focusable(on.into_prop());
        self
    }

    /// Keep an otherwise focusable control in keyboard focus order while it
    /// is disabled, so users can reach its label and any attached tooltip.
    /// Activation and editing remain disabled.
    fn focusable_when_disabled(mut self, on: impl IntoValue<bool>) -> Self {
        self.node_mut().common.focusable_when_disabled = Some(on.into_prop());
        self
    }

    /// Tab and Shift+Tab reach the key handlers while the node has focus.
    fn keeps_tab(mut self, on: impl IntoValue<bool>) -> Self {
        self.node_mut().common.keeps_tab = Some(on.into_prop());
        self
    }

    /// Give this group one Tab stop and move between its eligible controls
    /// with unhandled arrows along `orientation`, Home and End. A text field
    /// keeps arrows that still move its caret or selection.
    #[track_caller]
    fn roving_focus(mut self, orientation: impl IntoValue<crate::view::Orientation>) -> Self {
        use crate::view::node_ref::RovingMove;
        use crate::view::{Handled, Key, Modifiers, Orientation, ReadingDirection};
        let orientation = orientation.into_value();
        let direction = crate::view::use_direction();
        let reference = crate::view::node_ref();
        let common = &mut self.node_mut().common;
        common.roving_focus = Some(
            (move || kivact_engine::contract::RovingFocus {
                orientation: orientation.get(),
                rtl: direction == ReadingDirection::Rtl,
            })
            .into_prop(),
        );
        common.node_ref.push(reference);
        self.on_key(move |event| {
            if event.modifiers() != Modifiers::default() {
                return Handled::No;
            }
            let rtl = direction == ReadingDirection::Rtl;
            let movement = match (orientation.get_untracked(), event.key()) {
                (Orientation::Horizontal, Key::ArrowLeft) if !rtl => RovingMove::Previous,
                (Orientation::Horizontal, Key::ArrowRight) if rtl => RovingMove::Previous,
                (Orientation::Horizontal, Key::ArrowLeft | Key::ArrowRight) => RovingMove::Next,
                (Orientation::Vertical, Key::ArrowUp) => RovingMove::Previous,
                (Orientation::Vertical, Key::ArrowDown) => RovingMove::Next,
                (_, Key::Home) => RovingMove::First,
                (_, Key::End) => RovingMove::Last,
                _ => return Handled::No,
            };
            if reference.move_roving_focus(movement) {
                Handled::Yes
            } else {
                Handled::No
            }
        })
    }

    /// Handle keys reported by the host before existing key handlers,
    /// default activation and Escape dismissal. IME, Tab and editing keys
    /// consumed by the host do not reach this callback. A key starts at
    /// the focused node (inside the topmost open modal, else at that
    /// modal) and bubbles to its ancestors, stopping at an open modal;
    /// while nothing has the focus and no modal is open it starts at
    /// the App's view (the view passed to `App::run` or
    /// `kivact::test::render`, its first node when that is a
    /// fragment), so window-level shortcuts are handlers on that view.
    /// An Enter or Space that reached the App's view that way does not
    /// activate it.
    /// `No` continues, `Yes` consumes, `PreventDefault` continues without
    /// the default activation or dismissal, and an error stops and is
    /// reported once.
    /// Repeated customizations run most recently registered first.
    fn on_key<F, R>(mut self, f: F) -> Self
    where
        F: Fn(KeyEvent) -> R + 'static,
        R: HandlerResult,
    {
        self.node_mut().common.prepend_key(f);
        self
    }

    /// Key release handler; releases do not edit or activate controls.
    fn on_key_up<F, R>(mut self, f: F) -> Self
    where
        F: Fn(KeyEvent) -> R + 'static,
        R: HandlerResult,
    {
        self.node_mut().common.prepend_key_up(f);
        self
    }

    /// Run before existing pointer behavior, in node-local coordinates.
    /// `No` and `PreventDefault` continue, `Yes` consumes, and an error
    /// stops the chain.
    /// This controls the callback chain; host focus/capture/caret changes
    /// and its separate Activate action retain their native behavior.
    fn on_pointer<F, R>(mut self, f: F) -> Self
    where
        F: Fn(PointerEvent) -> R + 'static,
        R: HandlerResult,
    {
        self.node_mut().common.prepend_pointer(f);
        self
    }

    /// Run before existing wheel behavior and native scrolling.
    /// `No` continues, `Yes` consumes, `PreventDefault` continues without
    /// native scrolling, and an error stops the chain.
    fn on_wheel<F, R>(mut self, f: F) -> Self
    where
        F: Fn(WheelEvent) -> R + 'static,
        R: HandlerResult,
    {
        self.node_mut().common.prepend_wheel(f);
        self
    }

    /// Set the shared pointer, Enter/Space and accessibility Activate action.
    /// This replaces the existing caller action.
    /// Attached part defaults continue to run after the caller action.
    #[track_caller]
    fn on_press<M>(mut self, f: impl IntoHandler<(), M>) -> Self {
        let handler = f.into_handler();
        self.node_mut().common.set_press(move || handler.call(()));
        self
    }

    /// OS file drag handler, with node-local and window positions.
    fn on_file<F, R>(mut self, f: F) -> Self
    where
        F: Fn(FileEvent) -> R + 'static,
        R: HandlerResult,
    {
        self.node_mut()
            .common
            .handlers
            .file
            .replace_caller(move |event| f(event).into_outcome());
        self
    }

    /// Local draw layer behind the children (node-local coordinates).
    /// Callers use this layer; recipes and themes use `Style::paint`
    /// so style merging retains their drawing.
    fn draw(mut self, f: impl Fn(&mut Draw, Size) + 'static) -> Self {
        self.node_mut().common.draw = Some(Rc::new(f));
        self
    }

    /// Size hints used by layout when the node has no children to measure.
    fn intrinsic_size(mut self, s: IntrinsicSize) -> Self {
        self.node_mut().common.intrinsic = Some(s);
        self
    }
}

impl Element for Node {
    fn node_mut(&mut self) -> &mut Node {
        self
    }
}

pub(crate) type LayoutDrawFn = Rc<dyn Fn(&mut Draw, &kivact_editing::TextLayout)>;

pub(crate) type DrawFn = Rc<dyn Fn(&mut Draw, Size)>;

// xtask-allow(state): independent: each field is one builder modifier, written only by its own Element or Node modifier and moved out once at mount; drop_misused clears the ones a node kind cannot show, so every combination is a valid builder value
/// Modifiers shared by every element builder.
#[derive(Default)]
pub(crate) struct Common {
    pub(crate) deferred_parts:
        Vec<Box<dyn FnOnce(crate::view::element_data::Node) -> crate::view::element_data::Node>>,
    pub(crate) exit_layout: Option<super::exit_layout::ExitLayout>,
    pub(crate) exit_complete: Option<kivact_runtime::Handler<()>>,
    /// NodeRefs bound at mount (each once, in order).
    pub node_ref: Vec<crate::view::node_ref::NodeRef>,
    /// Style layers, merged in order (a later layer wins per property).
    pub style: Vec<StyleLayer>,
    /// Canonical authored semantic patches, in declaration order.
    pub semantics: Vec<crate::view::semantics_data::SemanticsPatch>,
    pub focusable_when_disabled: Option<InputProp<bool>>,
    pub keeps_tab: Option<InputProp<bool>>,
    pub roving_focus: Option<InputProp<kivact_engine::contract::RovingFocus>>,
    /// `Some(false)`: the pointer passes through the subtree.
    pub hit_testable: Option<InputProp<bool>>,
    /// Native pointer focus destination, resolved through the reference binding.
    pub(crate) focus_on_press: Option<crate::view::node_ref::NodeRef>,
    /// Event handlers.
    pub handlers: Handlers,
    pub(crate) text_editing: Option<Box<crate::view::editing_data::TextEditing>>,
    /// The IME session of a node that edits its own text.
    pub(crate) ime: Option<crate::view::ime_session::ImeSession>,
    /// Behavior requirements cannot be erased by later caller modifiers.
    pub(crate) part_constraints: crate::view::part_data::PartConstraints,
    /// The activation, text and accessibility-action defaults of attached
    /// parts, which remain defaults even after later customizations. Their
    /// key, pointer and wheel handlers are entries of `handlers`.
    pub(crate) part_actions: crate::view::tree::PartActions,
    /// This part opts its own defaults into unhandled canvas-region input.
    pub(crate) part_region_events: bool,
    /// Mount hooks and references of attached parts, in attachment order.
    pub(crate) part_bindings: Vec<crate::view::part_data::PartBinding>,
    /// An attached behavior requires the existing Overlay modal focus scope.
    pub(crate) part_modal: bool,
    /// Setup declarations; drawing supplies only geometry for these identities.
    pub(crate) regions: Vec<Declaration>,
    /// Draw layer behind the children.
    pub draw: Option<DrawFn>,
    /// Draw layer over the children.
    pub draw_over: Option<DrawFn>,
    pub draw_with_layout: Option<LayoutDrawFn>,
    /// Size hints for layout.
    pub intrinsic: Option<IntrinsicSize>,
    /// How an image fills its box (image nodes only).
    pub image_fit: Option<InputProp<ImageFit>>,
    /// Paint an image in the text color (image nodes only).
    pub monochrome: Option<InputProp<bool>>,
    /// Whether an animated image plays (image nodes only; default true).
    pub image_playing: Option<InputProp<bool>>,
    /// The shared-layout id: a node that departs with it leaves its box for
    /// the next node of the same id to animate from.
    pub layout_id: Option<std::sync::Arc<str>>,
    /// Creation location set by `.located_at_caller()`; replaces the builder's call site
    /// for every node the builder creates.
    pub at: Option<&'static Location<'static>>,
    /// The variant values given with `.variant(..)`, one per type.
    pub(crate) variants: Option<Box<crate::view::Variants>>,
}

/// The style layers and their origins are defined in [`style_layer`](crate::view::style_layer).
pub(crate) use crate::view::style_layer::{LayerFn, LayerOrigin, RecipeName, StyleLayer};

impl Common {
    /// A copy for another node. A part, a text editor and a canvas region stay
    /// with the node they were given to
    /// ([`Node::reusable_modifiers`] reports them).
    pub(crate) fn copy_authored(&self) -> Self {
        let Common {
            deferred_parts: _,
            exit_layout,
            exit_complete,
            node_ref,
            style,
            semantics,
            focusable_when_disabled,
            keeps_tab,
            roving_focus,
            hit_testable,
            focus_on_press,
            handlers,
            text_editing: _,
            ime,
            part_constraints,
            part_actions,
            part_region_events,
            part_bindings,
            part_modal,
            regions: _,
            draw,
            draw_over,
            draw_with_layout,
            intrinsic,
            image_fit,
            monochrome,
            image_playing,
            layout_id,
            at,
            variants,
        } = self;
        Common {
            deferred_parts: Vec::new(),
            exit_layout: *exit_layout,
            exit_complete: exit_complete.clone(),
            node_ref: node_ref.clone(),
            style: style.clone(),
            semantics: semantics.clone(),
            focusable_when_disabled: focusable_when_disabled.clone(),
            keeps_tab: keeps_tab.clone(),
            roving_focus: roving_focus.clone(),
            hit_testable: hit_testable.clone(),
            focus_on_press: *focus_on_press,
            handlers: handlers.clone(),
            text_editing: None,
            ime: *ime,
            part_constraints: part_constraints.clone(),
            part_actions: part_actions.clone(),
            part_region_events: *part_region_events,
            part_bindings: part_bindings.clone(),
            part_modal: *part_modal,
            regions: Vec::new(),
            draw: draw.clone(),
            draw_over: draw_over.clone(),
            draw_with_layout: draw_with_layout.clone(),
            intrinsic: *intrinsic,
            image_fit: image_fit.clone(),
            monochrome: monochrome.clone(),
            image_playing: image_playing.clone(),
            layout_id: layout_id.clone(),
            at: *at,
            variants: variants.clone(),
        }
    }

    /// How many of the first layers of `style` are base layers.
    pub(crate) fn base_count(&self) -> usize {
        self.style
            .iter()
            .take_while(|layer| {
                matches!(layer.origin, LayerOrigin::Base | LayerOrigin::BaseRecipe(_))
            })
            .count()
    }

    /// Insert a style layer after the base layers already inserted and before
    /// every other one: a builder's base style that a caller's `.style(..)`
    /// overrides whatever the order of the calls. Base layers merge in the
    /// order they were inserted.
    pub(crate) fn prepend_style(&mut self, s: InputProp<Style>, at: &'static Location<'static>) {
        let index = self.base_count();
        self.style.insert(
            index,
            StyleLayer {
                f: LayerFn::Plain(s.into_fn()),
                at: Some(at),
                origin: LayerOrigin::Base,
            },
        );
    }

    /// Append a style layer (`.style(..)`).
    pub(crate) fn push_style(&mut self, s: InputProp<Style>, at: &'static Location<'static>) {
        self.style.push(StyleLayer {
            f: LayerFn::Plain(style_fn(s)),
            at: Some(at),
            origin: LayerOrigin::Caller,
        });
    }

    /// Append a kit recipe's style layer.
    pub(crate) fn push_recipe_style(
        &mut self,
        name: RecipeName,
        s: InputProp<Style>,
        at: &'static Location<'static>,
    ) {
        self.style.push(StyleLayer {
            f: LayerFn::Plain(style_fn(s)),
            at: Some(at),
            origin: LayerOrigin::Recipe(name),
        });
    }

    /// Insert a kit recipe's base style layer at the end of the base group.
    pub(crate) fn prepend_recipe_style(
        &mut self,
        name: RecipeName,
        s: InputProp<Style>,
        at: &'static Location<'static>,
    ) {
        let index = self.base_count();
        self.style.insert(
            index,
            StyleLayer {
                f: LayerFn::Plain(s.into_fn()),
                at: Some(at),
                origin: LayerOrigin::BaseRecipe(name),
            },
        );
    }
}

pub(super) type Collection = Box<dyn FnOnce(&Mcx<'_>, Rc<Registry>, usize)>;

/// Setup declarations keep builder order across static and keyed collections.
pub(crate) enum Declaration {
    Static(RegionId, Box<Common>),
    Collection(Collection),
}

/// Which target of a node attached-part input goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TargetId {
    /// The node itself.
    Root,
    /// One adoption of a canvas region (a re-adopted region is a new target).
    Region {
        region: RegionId,
        generation: Generation,
    },
}

pub(super) struct Target {
    pub(super) id: TargetId,
    pub(super) owner: Owner,
    pub(super) runtime: Weak<Runtime>,
    /// The lists hold the target's observers and part defaults (the node's
    /// region fallback too, for the node's own target).
    pub(super) handlers: Handlers,
    pub(super) actions: crate::view::tree::PartActions,
    pub(super) bindings: Vec<PartBinding>,
    pub(super) constraints: Constraints,
}

impl Target {
    /// The canvas region this target is, if it is not the node itself.
    pub(super) fn region(&self) -> Option<RegionId> {
        match self.id {
            TargetId::Root => None,
            TargetId::Region { region, .. } => Some(region),
        }
    }

    pub(super) fn live(&self) -> bool {
        self.runtime.upgrade().is_some() && self.owner.is_alive()
    }
    pub(super) fn enabled(&self) -> bool {
        self.live()
            && !self.constraints.disabled.get_untracked()
            && !self.constraints.hidden.get_untracked()
    }
}

pub(super) struct Adopted {
    pub(super) owner: Owner,
    pub(super) common: Common,
    pub(super) target: Rc<Target>,
    pub(super) binding: Cell<RegionBinding>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RegionBinding {
    Unbound,
    Bound,
}

pub(super) enum RegionEntry {
    Pending,
    Adopted(Rc<Adopted>),
    Shadowed { by: RegionKey },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct RegionKey(pub(super) Generation);

pub(super) struct Entry {
    pub(super) id: RegionId,
    pub(super) generation: Generation,
    pub(super) item_owner: Owner,
    pub(super) template: Common,
    pub(super) state: RefCell<RegionEntry>,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) groups: Vec<Vec<Rc<Entry>>>,
    pub(super) active: Vec<Rc<Entry>>,
    pub(super) by_id: HashMap<RegionId, Rc<Target>>,
    pub(super) duplicates: ReportOnceSet<RegionId>,
    pub(super) duplicate_keys: ReportOnceSet<u64>,
    pub(super) next: Generation,
    pub(super) retired: Vec<Owner>,
}

/// Whether the node of a registry has finished mounting.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RegistryPhase {
    /// Adopted regions wait for `Registry::bind` to bind their references and hooks.
    Mounting,
    /// A region adopted from now on binds at once.
    Mounted,
}

// xtask-allow(state): independent: state is the region tables (adopt, retire and cleanup in mount/regions); phase is the mount phase, written only by Registry::bind; gestures is the pointer gesture record of mount/part_pointer; each adopted region keeps its own binding, so phase never contradicts state
/// One canvas identity owns this lookup for its entire mounted lifetime.
pub(crate) struct Registry {
    pub(super) node: NodeId,
    /// The node's own target; its owner, runtime and final constraints are the registry's.
    pub(super) root: Rc<Target>,
    pub(super) at: &'static Location<'static>,
    pub(super) state: RefCell<State>,
    pub(super) revision: Trigger,
    pub(super) changed: Trigger,
    pub(super) phase: Cell<RegistryPhase>,
    /// The pointer gestures on the node and its regions (`mount::part_pointer`).
    pub(super) gestures: RefCell<Gestures>,
}

/// The pointer gestures of a node with parts (`mount::part_pointer`).
#[derive(Default)]
pub(super) struct Gestures {
    pub(super) hover: PrimaryHover,
    /// The capture of each pointer with a button held, in press order.
    pub(super) captures: Vec<Capture>,
    /// The last event of a primary pointer.
    pub(super) last: Option<PointerEvent>,
}

/// Where the primary pointer is.
#[derive(Default)]
pub(super) enum PrimaryHover {
    #[default]
    Outside,
    /// Inside the node, over this enabled target (or none).
    Inside(Option<Rc<Target>>),
}

pub(super) struct Capture {
    pub(super) pointer: PointerId,
    pub(super) state: PartCapture,
    /// Last sample, retained only to deliver cancellation.
    pub(super) last: PointerEvent,
}

#[derive(Default)]
pub(super) enum PartCapture {
    #[default]
    None,
    Captured {
        target: CaptureTarget,
        buttons: kivact_types::PointerButtons,
    },
}

pub(super) enum CaptureTarget {
    Part(Rc<Target>),
    Region(RegionId),
    Fallback {
        button: MouseButton,
        target: Rc<Target>,
    },
}

/// Final values are shared by publication, input gating, and every bind hook.
#[derive(Clone, Copy)]
pub(super) struct Constraints {
    pub(super) disabled: Value<bool>,
    pub(super) hidden: Value<bool>,
    pub(super) focusable: Value<bool>,
    pub(super) eligible: Value<bool>,
    pub(super) caller_disabled: Value<bool>,
    pub(super) caller_hidden: Value<bool>,
}

/// Deferred transformations, interleaved with caller modifier segments.
pub(crate) enum Modifier {
    Caller(Box<Common>),
    Part(Box<dyn FnOnce(Node) -> Node>),
}

/// The closure of a style layer. A style that never changes is kept for the
/// node's lifetime, so it is kept without the spare capacity its builder
/// grew (a few hundred bytes per node).
fn style_fn(s: InputProp<Style>) -> Rc<dyn Fn() -> Style> {
    match s.fixed() {
        Some(mut style) => {
            kivact_style::internal::shrink(&mut style);
            Rc::new(move || style.clone())
        }
        None => s.into_fn(),
    }
}
