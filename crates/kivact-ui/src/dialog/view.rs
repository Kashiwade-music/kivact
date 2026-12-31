//! Role: The dialog builder: its settings and the control it opens from.

use crate::dialog::look::DialogKind;
use crate::dialog::settings::Settings;
use crate::dialog::surface::{Behavior, Surface};
use crate::helpers::report_unused_options;
use crate::layer::over_inherited;
use kivact_core::state::{IntoText, IntoValue, Signal, Value};
use kivact_core::style::Length;
use kivact_core::view::{
    Element, IntoView, IntoViewFn, Node, NodeRef, Span, SurfacePlacement, Variants, View, node,
    node_ref, show,
};
use kivact_interaction::{DismissOn, FocusReturn, use_dialog, use_popup};
use std::rc::Rc;

// xtask-allow(state): independent: options of a builder, each written by its own modifier before the dialog is mounted
/// A themed dialog. Built by [`dialog`]; its modifiers go to its surface.
pub struct Dialog {
    settings: Settings,
    closable: Option<Value<bool>>,
    initial_focus: Option<NodeRef>,
    return_focus: Option<Value<NodeRef>>,
    root: Node,
    /// The looks of the field a picker belongs to.
    inherited: Variants,
}

/// A themed dialog, alert, sheet, drawer or popover: one builder for every
/// surface that opens over the page and holds its own content.
///
/// The builder is the view: give it a body with [`content`](Dialog::content)
/// and optional actions with [`footer`](Dialog::footer). Open it by writing
/// `open`, or from a button with [`attach`](Dialog::attach); a
/// [`DialogKind::Popover`] is placed at the button it is attached to and
/// needs one. `.description(..)` is the line under the title, and
/// `.style(..)` styles the surface: `.style(style().width(600))`. An option
/// the kind has no use for is reported as an error in a debug build.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::DialogKind;
///
/// fn rename(open: Signal<bool>) -> impl IntoView {
///     dialog("Rename", open)
///         .content(|| text("Choose a new name."))
///         .footer(move || button("Done").on_press(move || open.set(false)))
/// }
///
/// fn help() -> impl IntoView {
///     let open = signal(false);
///     dialog("Help", open)
///         .kind(DialogKind::Popover)
///         .content(|| text("Press Tab to move between fields."))
///         .attach(button("Help"))
/// }
/// ```
#[track_caller]
pub fn dialog(title: impl IntoText, open: Signal<bool>) -> Dialog {
    Dialog {
        settings: Settings {
            open,
            title: title.into_text_value(),
            hides_title: false.into_value(),
            kind: DialogKind::Modal,
            placement: None,
            modal: None,
            flush: false,
            handle: false,
            snap_points: Vec::new(),
            snap_point: None,
            dismiss: None,
            description_spans: None,
            closable: true.into_value(),
            media: None,
            content: None,
            footer: None,
        },
        closable: None,
        initial_focus: None,
        return_focus: None,
        root: node(),
        inherited: Variants::default(),
    }
}

impl Dialog {
    pub(crate) fn return_focus(mut self, target: Value<NodeRef>) -> Self {
        self.return_focus = Some(target);
        self
    }

    pub(crate) fn with_variants(mut self, variants: &Variants) -> Self {
        self.inherited.merge(variants);
        self
    }

    /// What the dialog is (default [`DialogKind::Modal`]).
    pub fn kind(mut self, kind: DialogKind) -> Self {
        self.settings.kind = kind;
        self
    }

    /// The line under the title in spans of its own styles, instead of a
    /// plain [`description`](Element::description).
    #[track_caller]
    pub fn description_spans(mut self, spans: impl IntoValue<Vec<Span>>) -> Self {
        self.settings.description_spans = Some(spans.into_value());
        self
    }

    /// Keep the title as the dialog's accessible name while leaving the
    /// visible heading out (while true; constant or reactive), for a panel
    /// whose content says what it is, such as a popover that holds a
    /// calendar. A header without a description or a media view is then
    /// left out too.
    #[track_caller]
    pub fn hide_title(mut self, hide: impl IntoValue<bool>) -> Self {
        self.settings.hides_title = hide.into_value();
        self
    }

    /// A view at the head of the header, before the title: an icon or an
    /// image that says what the dialog is about. It is built each time the
    /// dialog opens, in a box the `media` recipe styles.
    pub fn media<V: IntoView>(mut self, media: impl IntoViewFn<V>) -> Self {
        self.settings.media = Some(media.into_view_fn());
        self
    }

    /// The body, built in a fresh owner each time the dialog opens. It
    /// scrolls when the panel does not fit the window (a popover's does not).
    pub fn content<V: IntoView>(mut self, body: impl IntoViewFn<V>) -> Self {
        self.settings.content = Some(body.into_view_fn());
        self
    }

    /// The actions under the body, built each time the dialog opens; a
    /// footer that builds nothing is left out. It stays while the body
    /// scrolls.
    pub fn footer<V: IntoView>(mut self, footer: impl IntoViewFn<V>) -> Self {
        self.settings.footer = Some(footer.into_view_fn());
        self
    }

    /// Let the body reach the surface's edges: the theme's padding around it
    /// is left out, for a calendar, an image or a list with its own.
    pub fn flush(mut self, flush: bool) -> Self {
        self.settings.flush = flush;
        self
    }

    /// Show the close button in the corner, constant or reactive. A
    /// [`DialogKind::Modal`] and a [`DialogKind::Sheet`] have one unless this
    /// says false, the other kinds only when it says true. How else the
    /// dialog closes is [`dismiss`](Self::dismiss)'s.
    #[track_caller]
    pub fn closable(mut self, closable: impl IntoValue<bool>) -> Self {
        self.closable = Some(closable.into_value());
        self
    }

    /// Which requests close the dialog, besides its own buttons. By default
    /// Escape and a press outside, for a [`DialogKind::AlertModal`] Escape
    /// only. A [`DialogKind::Popover`] always closes on both.
    pub fn dismiss(mut self, dismiss: DismissOn) -> Self {
        self.settings.dismiss = Some(dismiss);
        self
    }

    /// Whether a [`DialogKind::Sheet`] or a [`DialogKind::Drawer`] keeps the
    /// rest of the window out of reach under a scrim (the default). One that
    /// is not modal leaves the page in use beside it.
    pub fn modal(mut self, modal: bool) -> Self {
        self.settings.modal = Some(modal);
        self
    }

    /// Show the grip a [`DialogKind::Drawer`] is dragged by. Without it a
    /// finger or a pen still swipes the panel; a mouse does not.
    pub fn drag_handle(mut self, handle: bool) -> Self {
        self.settings.handle = handle;
        self
    }

    /// Where a [`DialogKind::Drawer`] comes to rest, each as the length of it
    /// that is shown: `[Length::Px(496.0), pct(100)]`, the last one the full
    /// window (`pct` is of the window). A swipe goes to the nearest one, or
    /// closes the drawer. It opens at the first.
    pub fn snap_points(mut self, points: impl IntoIterator<Item = impl Into<Length>>) -> Self {
        self.settings.snap_points = points.into_iter().map(Into::into).collect();
        self
    }

    /// The index of the [snap point](Self::snap_points) the drawer is at,
    /// which a swipe writes and the caller may.
    pub fn snap_point(mut self, at: Signal<usize>) -> Self {
        self.settings.snap_point = Some(at);
        self
    }

    /// The side of its trigger a [`DialogKind::Popover`] opens on: a
    /// [`Placement`](kivact_core::view::Placement), with an alignment and
    /// distances if they matter (`Placement::Below.align(OverlayAlign::Start)`).
    /// What it leaves out comes from
    /// [`DialogTheme::placement`](crate::theme::DialogTheme::placement), by
    /// default centred below the trigger, 4 px away. The host flips it to the
    /// opposite side when the panel does not fit.
    pub fn placement(mut self, placement: impl Into<SurfacePlacement>) -> Self {
        self.settings.placement = Some(placement.into());
        self
    }

    /// Put the focus on this node of the content when the dialog opens,
    /// instead of on its first control.
    pub fn initial_focus(mut self, target: NodeRef) -> Self {
        self.initial_focus = Some(target);
        self
    }

    /// Open the dialog from `trigger` (a press, Enter or Space; a popover's
    /// trigger also closes it) and return the trigger with the dialog. The
    /// trigger publishes `expanded` and `controls`, keeps its own name and
    /// role (a button without a role becomes a `Role::Button`), and is where
    /// a [`DialogKind::Popover`] is placed and where the focus goes back to.
    pub fn attach<T: Element + IntoView>(self, trigger: T) -> View {
        self.render(Some(trigger))
    }

    fn behavior(&self, anchor: NodeRef) -> Behavior {
        let open = self.settings.open;
        let Some(mode) = self.settings.mode() else {
            let popup = use_popup(open)
                .anchor(anchor)
                .initial_focus_first()
                .focus_return(FocusReturn::anchor_value(
                    self.return_focus.unwrap_or_else(|| anchor.into_value()),
                ));
            return Behavior::Popover(match self.initial_focus {
                Some(target) => popup.initial_focus(target),
                None => popup,
            });
        };
        let mut dialog = use_dialog(open, mode);
        if let Some(target) = self.initial_focus {
            dialog = dialog.initial_focus(target);
        }
        if let Some(dismiss) = self.settings.dismiss {
            dialog = dialog.dismiss(dismiss);
        }
        if let Some(target) = self.return_focus {
            dialog = dialog.return_focus(target);
        }
        Behavior::Dialog(dialog)
    }

    fn render<T: Element + IntoView>(mut self, trigger: Option<T>) -> View {
        let at = self.root.authored().at();
        report_unused_options("dialog", at, &self.settings.unused());
        let anchor = node_ref();
        let behavior = self.behavior(anchor);
        let trigger = trigger.map(|mut trigger| {
            let role = trigger.node_mut().accessible_role();
            let part = behavior.trigger();
            let trigger = trigger.node_ref(anchor).with_node(|node| node.part(part));
            match role {
                Some(role) => trigger.with_node(|node| node.role(role)),
                None => trigger,
            }
            .into_view()
        });
        self.settings.closable = self.closable.unwrap_or_else(|| {
            matches!(self.settings.kind, DialogKind::Modal | DialogKind::Sheet(_)).into_value()
        });
        let surface = Rc::new(Surface {
            variants: over_inherited(&self.root.authored().variants(), &self.inherited),
            settings: self.settings,
            behavior,
            anchor,
            description: self.root.authored().description(),
            modifiers: Box::new(self.root.reusable_modifiers()),
        });
        let dialog = show(behavior.is_open(), move || surface.view());
        (trigger, dialog).into_view()
    }
}

impl Element for Dialog {
    fn node_mut(&mut self) -> &mut Node {
        &mut self.root
    }
}

impl IntoView for Dialog {
    fn into_view(self) -> View {
        self.render(None::<Node>)
    }
}
