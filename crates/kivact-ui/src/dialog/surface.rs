//! Role: One opening of a dialog: its scrim, its panel and the panel's parts.

use crate::control_scope::outside_groups;
use crate::dialog::drawer::{DrawerMotion, drawer_motion};
use crate::dialog::look::{DialogKind, DialogState, DialogTheme, DrawerState};
use crate::dialog::settings::Settings;
use crate::helpers::placement_over;
use crate::layer::with_recipe_style;
use crate::recipe::Recipe;
use kivact_core::custom::{Part, part, view_is_empty};
use kivact_core::geometry::Edge;
use kivact_core::i18n::message;
use kivact_core::state::{Value, provide, try_use_context};
use kivact_core::style::{Position, Style, pct, style, use_theme};
use kivact_core::view::{
    Element, IntoView, Node, NodeRef, Placement, Role, SurfacePlacement, Variants, View, column,
    icon, node, node_ref, overlay, rich_text, row, scroll, show, text,
};
use kivact_interaction::{DialogApi, PopupApi, PopupState};
use std::rc::Rc;

/// The room a scrolling body leaves around it for the focus ring of its first
/// and last control.
const RING_ROOM: f64 = 4.0;

/// Provided to the content of a modal dialog: the page is already covered.
#[derive(Clone, Copy)]
struct UnderScrim;

/// Provided to the content of every kind: the dialog around it, which
/// `dialog_close` closes.
#[derive(Clone, Copy)]
pub(super) struct Enclosing(pub(super) Behavior);

/// The behavior a dialog's kind is built on: a dialog, or a popup for a
/// popover.
#[derive(Clone, Copy)]
pub(super) enum Behavior {
    Dialog(DialogApi),
    Popover(PopupApi),
}
impl Behavior {
    pub(super) fn trigger(self) -> Part<PopupState> {
        match self {
            Self::Dialog(d) => d.trigger(),
            Self::Popover(p) => p.trigger(),
        }
    }
    fn title(self) -> Part<PopupState> {
        match self {
            Self::Dialog(d) => d.title(),
            Self::Popover(p) => p.title(),
        }
    }
    fn description(self) -> Part<PopupState> {
        match self {
            Self::Dialog(d) => d.description(),
            Self::Popover(p) => p.description(),
        }
    }
    pub(super) fn close_trigger(self) -> Part<PopupState> {
        match self {
            Self::Dialog(d) => d.close_trigger(),
            Self::Popover(p) => p.close_trigger(),
        }
    }
    fn content(self) -> Part<PopupState> {
        match self {
            Self::Dialog(d) => d.content(),
            Self::Popover(p) => p.content(),
        }
    }
    pub(super) fn is_open(self) -> Value<bool> {
        match self {
            Self::Dialog(d) => d.is_open(),
            Self::Popover(p) => p.is_open(),
        }
    }
}

/// What builds the surface each time the dialog opens.
pub(super) struct Surface {
    pub(super) settings: Settings,
    pub(super) behavior: Behavior,
    pub(super) anchor: NodeRef,
    pub(super) variants: Variants,
    /// The line under the title the caller gave, if any.
    pub(super) description: Option<Value<String>>,
    /// A copy of the caller's modifiers for the panel.
    pub(super) modifiers: Box<dyn Fn() -> Node>,
}

/// What every part of one opening tells its recipes besides its own state.
#[derive(Clone)]
struct Look {
    fixed: DialogState,
    open: Value<bool>,
    /// The drawer without its swipe, or with it for the parts that follow it.
    drawer: Option<Value<DrawerState>>,
    variants: Variants,
}

impl Look {
    /// `root` with `part`, drawn by the recipe `pick` chooses.
    fn part<E: Element>(
        &self,
        root: E,
        part: Part<PopupState>,
        pick: fn(&DialogTheme) -> &Recipe<DialogState>,
    ) -> E {
        let state = part.state();
        let (fixed, drawer) = (self.fixed, self.drawer);
        with_recipe_style(
            root.with_node(|node| node.part(part)),
            pick,
            &self.variants,
            move || {
                let state = state.get();
                DialogState {
                    input: state.input,
                    open: state.open,
                    drawer: drawer.map_or(fixed.drawer, |drawer| drawer.get()),
                    ..fixed
                }
            },
        )
    }

    /// `root` drawn by the recipe `pick` chooses, following its own input.
    fn plain<E: Element>(&self, root: E, pick: fn(&DialogTheme) -> &Recipe<DialogState>) -> E {
        let open = self.open;
        let part = part(move |input| PopupState {
            input,
            open: open.get(),
        });
        self.part(root, part, pick)
    }

    /// The look of the parts that follow the swipe of a drawer.
    fn following(&self, motion: Option<DrawerMotion>) -> Self {
        Self {
            drawer: motion.map(|motion| motion.state),
            ..self.clone()
        }
    }
}

impl Surface {
    /// The scrim and the panel.
    pub(super) fn view(self: &Rc<Self>) -> View {
        let settings = &self.settings;
        let panel_ref = node_ref();
        let motion = match settings.kind {
            DialogKind::Drawer(edge) => Some(drawer_motion(
                edge,
                panel_ref,
                settings.open,
                settings.snaps(),
                settings.handle,
            )),
            _ => None,
        };
        let placement = placement_over(
            settings.placement,
            *use_theme().get().ext::<DialogTheme>().placement_value(),
        );
        let look = Look {
            fixed: DialogState {
                input: Default::default(),
                open: true,
                kind: settings.kind,
                side: placement.side,
                has_media: settings.media.is_some(),
                flush: settings.flush,
                drawer: DrawerState::default(),
            },
            open: self.behavior.is_open(),
            drawer: motion.map(|motion| motion.resting),
            variants: self.variants.clone(),
        };
        let covered = try_use_context::<UnderScrim>().is_some();
        let scrim = (settings.is_modal() && !covered).then(|| {
            look.following(motion)
                .plain(node(), |r: &DialogTheme| r.scrim_recipe())
        });
        let (surface, modal) = (self.clone(), settings.is_modal());
        let enclosing = Enclosing(self.behavior);
        let panel = move || {
            let panel = surface.panel(&look, panel_ref, motion);
            surface.placed(panel, placement)
        };
        // What is opened from inside a drawer stacks on it, and what is
        // opened from inside a modal is over its scrim.
        let panel = move || match motion {
            Some(motion) => provide(motion.stack, panel),
            None => panel(),
        };
        let panel = move || provide(enclosing, panel);
        let panel = if modal {
            provide(UnderScrim, panel)
        } else {
            panel()
        };
        (scrim, panel).into_view()
    }

    /// The panel with its parts, the caller's modifiers over the recipe's look.
    fn panel(&self, look: &Look, panel_ref: NodeRef, motion: Option<DrawerMotion>) -> Node {
        let handle = motion
            .filter(|_| self.settings.handle)
            .map(|motion| motion.handle(look.open, look.fixed, &look.variants));
        let parts = (
            handle,
            self.header(look),
            self.body(look),
            self.footer(look),
            self.close_button(look),
        );
        let panel = look
            .following(motion)
            .plain(column(parts), |r: &DialogTheme| r.surface_recipe())
            .node_ref(panel_ref);
        let panel = match self.settings.kind {
            DialogKind::Sheet(edge) | DialogKind::Drawer(edge) => panel.style(along_edge(edge)),
            _ => panel,
        };
        let panel = match motion {
            Some(motion) => motion.panel(panel),
            None => panel,
        };
        panel.absorb((self.modifiers)())
    }

    /// The media, the title and the description; nothing when all are left out.
    fn header(&self, look: &Look) -> View {
        let settings = &self.settings;
        let (title, hidden) = (settings.title, settings.hides_title);
        let heading = {
            let (look, behavior) = (look.clone(), self.behavior);
            move || {
                look.part(text(title), behavior.title(), |r: &DialogTheme| {
                    r.title_recipe()
                })
            }
        };
        let line = match settings.description_spans {
            Some(spans) => Some(rich_text(spans)),
            None => self.description.map(text),
        };
        let description = line.map(|line| {
            look.part(line, self.behavior.description(), |r: &DialogTheme| {
                r.description_recipe()
            })
        });
        let media = settings.media.as_ref().map(|media| {
            look.plain(node().child(outside_groups(media)), |r: &DialogTheme| {
                r.media_recipe()
            })
        });
        let header = |look: &Look, parts: View| {
            look.plain(column(parts), |r: &DialogTheme| r.header_recipe())
        };
        if description.is_some() || media.is_some() {
            let heading = show(move || !hidden.get(), heading);
            header(look, (media, heading, description).into_view()).into_view()
        } else {
            let look = look.clone();
            show(
                move || !hidden.get(),
                move || header(&look, heading().into_view()),
            )
            .into_view()
        }
    }

    /// The content in its box, which scrolls unless it is a popover's.
    fn body(&self, look: &Look) -> Option<View> {
        let content = outside_groups(self.settings.content.as_ref()?);
        let body = look
            .plain(node().child(content), |r: &DialogTheme| r.body_recipe())
            .style(style().flex_grow(1).flex_shrink(0));
        if self.settings.kind == DialogKind::Popover {
            return Some(body.into_view());
        }
        let bounds = style().flex_grow(1).min_height(0);
        let bounds = if self.settings.flush {
            bounds
        } else {
            bounds.margin_y(-RING_ROOM).padding_y(RING_ROOM)
        };
        let viewport = look.plain(scroll(body).style(bounds), |r: &DialogTheme| {
            r.body_scroll_recipe()
        });
        Some(viewport.into_view())
    }

    fn footer(&self, look: &Look) -> Option<Node> {
        let footer = outside_groups(self.settings.footer.as_ref()?);
        (!view_is_empty(&footer))
            .then(|| look.plain(row(footer), |r: &DialogTheme| r.footer_recipe()))
    }

    fn close_button(&self, look: &Look) -> View {
        let (look, behavior) = (look.clone(), self.behavior);
        show(self.settings.closable, move || {
            let button = node()
                .name(message("dialog.close", "Close"))
                .child(icon("x"));
            look.part(button, behavior.close_trigger(), |r: &DialogTheme| {
                r.close_recipe()
            })
        })
        .into_view()
    }

    /// The panel in its layer: at its trigger, at an edge or in the middle.
    fn placed(&self, panel: Node, placement: SurfacePlacement) -> View {
        let popover = self.settings.kind == DialogKind::Popover;
        // The other kinds stand in the window, not at their trigger.
        let (anchor, side) = if popover {
            (self.anchor, placement.side)
        } else {
            (node_ref(), Placement::Center)
        };
        let surface = self.behavior.content();
        let layer = overlay(anchor, side, panel)
            .with_node(move |node| {
                let node = node.part(surface);
                if popover {
                    node.role(Role::Dialog)
                } else {
                    node
                }
            })
            .name(self.settings.title);
        if popover {
            layer.placed(placement).into_view()
        } else {
            layer.into_view()
        }
    }
}

/// The edge a sheet or a drawer is fixed to. A side one's width is its
/// surface recipe's; a top or bottom one spans the window.
fn along_edge(edge: Edge) -> Style {
    let fixed = style().position(Position::Fixed);
    match edge {
        Edge::Left => fixed.left(0).top(0).bottom(0),
        Edge::Right => fixed.right(0).top(0).bottom(0),
        Edge::Top => fixed.left(0).right(0).top(0).width(pct(100)),
        Edge::Bottom => fixed.left(0).right(0).bottom(0).width(pct(100)),
    }
}
