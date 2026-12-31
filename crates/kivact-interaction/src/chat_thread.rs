//! Role: The handle that moves a chat thread's log and tells where it is.
//!
//! The log follows its end through [`follow_end`](crate::use_follow_end). A
//! new turn (an item with an anchor that joins a log on screen) is put at the
//! start of the view instead, and [`ChatThreadApi::turn_space`] is the room
//! the log needs under it to be able to scroll that far.

use crate::follow_end::{FollowEndApi, FollowOptions, Motion, follow};
use crate::options_cell::OptionsCell;
use kivact_core::state::{Signal, Value, effect_on, memo, on_cleanup, on_mount, signal};
use kivact_core::view::{NodeRef, node_ref};

/// How far an item must be inside the view to count as visible, in pixels: an
/// item that only touches its edge is not.
const EDGE: f64 = 0.5;

/// What an item means for the view when it joins the log.
#[derive(Clone, Copy, PartialEq)]
enum ItemKind {
    /// A message like any other.
    Plain,
    /// The start of a turn that was there when the log appeared.
    EarlierTurn,
    /// The start of a turn that joined a log on screen, with its ticket.
    NewTurn(u64),
}

/// An item of the log that can be named and scrolled to.
#[derive(Clone, PartialEq)]
struct Item {
    id: String,
    node: NodeRef,
    kind: ItemKind,
}

/// A command to show an item. Its ticket tells two for the same item apart.
#[derive(Clone, Copy, PartialEq)]
struct Request {
    ticket: u64,
    node: NodeRef,
}

// xtask-allow(state): record: items is written by the mounted items, requested and next_ticket only by the commands; the later ticket wins
/// The handle of a chat thread: commands that scroll its log and facts about
/// where it is. Made by [`use_chat_thread`] and copied freely.
#[derive(Clone, Copy)]
pub struct ChatThreadApi {
    viewport: NodeRef,
    content: NodeRef,
    messages: NodeRef,
    follow: FollowEndApi,
    options: OptionsCell<FollowOptions>,
    items: Signal<Vec<Item>>,
    requested: Signal<Option<Request>>,
    /// The next ticket of a request or a new turn: the later one wins.
    next_ticket: Signal<u64>,
}

/// Make the handle of one chat thread. Give it to
/// `kivact::ui::chat_thread(..).api(thread)`. Setup only.
///
/// ```no_run
/// use kivact::interaction::use_chat_thread;
/// use kivact::prelude::*;
/// use kivact::ui::{chat_thread, chat_thread_item};
///
/// fn log() -> impl IntoView {
///     let thread = use_chat_thread();
///     column((
///         button("Back to the question").on_press(move || {
///             thread.scroll_to_item("question");
///         }),
///         chat_thread((
///             chat_thread_item("question", text("What is a signal?")),
///             chat_thread_item("answer", text("A value that views follow.")),
///         ))
///         .api(thread)
///         .style(style().height(240)),
///     ))
/// }
/// ```
#[track_caller]
pub fn use_chat_thread() -> ChatThreadApi {
    let (viewport, content, messages) = (node_ref(), node_ref(), node_ref());
    let options = OptionsCell::new(FollowOptions::default());
    let api = ChatThreadApi {
        viewport,
        content,
        messages,
        follow: follow(viewport, content, options),
        options,
        items: signal(Vec::new()),
        requested: signal(None),
        next_ticket: signal(0),
    };
    // The place of an item may be known only after the next layout, so a
    // request waits for it. The machine carries out each ticket once.
    let requested = memo(move || {
        let request = api.requested.get()?;
        Some((request.ticket, api.offset_of(request.node)?))
    });
    effect_on(requested, move |place: &Option<(u64, f64)>| {
        if let Some((ticket, offset)) = *place {
            api.follow.place(ticket, offset, Motion::Glide);
        }
    });
    // A new turn waits until the log is long enough to put it at the start.
    let turn = memo(move || {
        let (ticket, node) = api.new_turn()?;
        let (offset, end) = (api.offset_of(node)?, api.follow.end().get()?);
        (offset <= end + 0.5).then_some((ticket, offset))
    });
    effect_on(turn, move |place: &Option<(u64, f64)>| {
        if let Some((ticket, offset)) = *place {
            api.follow.place(ticket, offset, Motion::Jump);
        }
    });
    api
}

impl ChatThreadApi {
    /// Scroll to the start of the log. The log no longer follows its end.
    pub fn scroll_to_start(self) {
        self.follow.go_to(0.0);
    }

    /// Scroll to the end of the log, which follows new content from then on.
    pub fn scroll_to_end(self) {
        self.follow.jump_to_end();
    }

    /// Put the item `id` at the start of the view, or as near to it as the
    /// log can scroll. Returns whether the log has such an item: a
    /// `chat_thread_item(id, ..)`.
    pub fn scroll_to_item(self, id: impl Into<String>) -> bool {
        let id = id.into();
        let node = self.items.with_untracked(|items| {
            let item = items.iter().find(|item| item.id == id);
            item.map(|item| item.node)
        });
        let Some(node) = node else {
            return false;
        };
        let ticket = self.take_ticket();
        self.requested.set(Some(Request { ticket, node }));
        true
    }

    /// Whether earlier messages are above the view. Setup only.
    #[track_caller]
    pub fn can_scroll_to_start(self) -> Value<bool> {
        let offset = self.viewport.scroll_offset();
        let options = self.options.value();
        memo(move || offset.get().y > options.get().reattach.max(1.0))
    }

    /// Whether newer messages are below the view. Setup only.
    #[track_caller]
    pub fn can_scroll_to_end(self) -> Value<bool> {
        let distance = self.follow.distance();
        let options = self.options.value();
        memo(move || distance.get() > options.get().reattach)
    }

    /// The ids of the items in view, from the top. The rects of all items are
    /// watched while something reads it. Setup only.
    #[track_caller]
    pub fn visible_items(self) -> Value<Vec<String>> {
        memo(move || {
            let Some(view) = self.viewport.rect().get() else {
                return Vec::new();
            };
            let mut shown: Vec<(f64, String)> = self.items.with(|items| {
                items
                    .iter()
                    .filter_map(|item| {
                        let rect = item.node.rect().get()?;
                        (rect.bottom() > view.y + EDGE && rect.y < view.bottom() - EDGE)
                            .then(|| (rect.y, item.id.clone()))
                    })
                    .collect()
            });
            shown.sort_by(|a, b| a.0.total_cmp(&b.0));
            shown.into_iter().map(|(_, id)| id).collect()
        })
    }

    /// The distance from the view to the end of the log, in pixels. It
    /// changes on every frame of a scroll.
    pub fn distance_to_end(self) -> Value<f64> {
        self.follow.distance()
    }

    /// The scrolling viewport, for its rect and its offset.
    pub fn viewport_ref(self) -> NodeRef {
        self.viewport
    }

    /// The node in the viewport that holds the messages and the
    /// [`turn_space`](Self::turn_space): a component that draws the log binds it.
    pub fn content_ref(self) -> NodeRef {
        self.content
    }

    /// The node around the messages alone, bound by the component too.
    pub fn messages_ref(self) -> NodeRef {
        self.messages
    }

    /// Set how the log follows its end: scrolling to within `slack` pixels of
    /// it resumes following, and a change of `history_revision` says that the
    /// same batch puts earlier messages before the others. Setup only.
    #[track_caller]
    pub fn follow_with(self, slack: impl Into<f64>, history_revision: Option<Value<u64>>) {
        let reattach = slack.into();
        self.options.update(|options| {
            *options = FollowOptions {
                reattach,
                history: history_revision,
            };
        });
    }

    /// Register an item for as long as the caller lives, and return the
    /// reference to bind to its node. An item that `begins_turn` is put at the
    /// start of the view when it joins a log on screen. Setup only.
    #[track_caller]
    pub fn item(self, id: impl Into<String>, begins_turn: bool) -> NodeRef {
        let (id, node) = (id.into(), node_ref());
        on_mount(move || {
            let kind = if !begins_turn {
                ItemKind::Plain
            } else if self.viewport.rect().get_untracked().is_none() {
                ItemKind::EarlierTurn
            } else {
                ItemKind::NewTurn(self.take_ticket())
            };
            self.items
                .update(|items| items.push(Item { id, node, kind }));
        });
        on_cleanup(move || {
            self.items
                .update(|items| items.retain(|item| item.node != node));
        });
        node
    }

    /// Whether the last turn joined the log while it was on screen. Setup only.
    #[track_caller]
    pub fn has_new_turn(self) -> Value<bool> {
        memo(move || self.new_turn().is_some())
    }

    /// The room under the messages that lets the new turn reach the start of
    /// the view, in pixels. It shrinks as the answer grows. Setup only.
    #[track_caller]
    pub fn turn_space(self) -> Value<f64> {
        memo(move || self.measured_turn_space().unwrap_or(0.0))
    }

    fn take_ticket(self) -> u64 {
        let ticket = self.next_ticket.get_untracked();
        self.next_ticket.set(ticket + 1);
        ticket
    }

    /// The ticket and the node of the lowest turn, if it is a new one
    /// (tracked). Earlier history that joins above it changes nothing.
    fn new_turn(self) -> Option<(u64, NodeRef)> {
        let lowest = self.items.with(|items| {
            items
                .iter()
                .filter(|item| item.kind != ItemKind::Plain)
                .filter_map(|item| Some((item.node.rect().get()?.y, item.kind, item.node)))
                .max_by(|a, b| a.0.total_cmp(&b.0))
        });
        match lowest? {
            (_, ItemKind::NewTurn(ticket), node) => Some((ticket, node)),
            _ => None,
        }
    }

    fn measured_turn_space(self) -> Option<f64> {
        let (_, turn) = self.new_turn()?;
        let (view, messages, turn) = (
            self.viewport.rect().get()?,
            self.messages.rect().get()?,
            turn.rect().get()?,
        );
        let space = view.height - (messages.bottom() - turn.y);
        Some(steady(space.max(0.0)))
    }

    /// The offset that puts `node` at the start of the view (tracked). Both
    /// rects move with the scroll, so it stays the same during one.
    fn offset_of(self, node: NodeRef) -> Option<f64> {
        let (content, item) = (self.content.rect().get()?, node.rect().get()?);
        Some(steady((item.y - content.y).max(0.0)))
    }
}

/// `length` without the rounding noise of the scroll offset in the two rects it
/// comes from.
fn steady(length: f64) -> f64 {
    (length * 64.0).round() / 64.0
}
