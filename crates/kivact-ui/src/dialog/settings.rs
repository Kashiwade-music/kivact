//! Role: The parts and options of a dialog, as its caller described them.

use crate::dialog::drawer::SnapPoints;
use crate::dialog::look::DialogKind;
use kivact_core::state::{Signal, Value};
use kivact_core::style::Length;
use kivact_core::view::{Span, SurfacePlacement, ViewFn};
use kivact_interaction::{DialogMode, DismissOn};

/// The parts of a dialog, as its caller described them.
pub(super) struct Settings {
    pub(super) open: Signal<bool>,
    pub(super) title: Value<String>,
    pub(super) hides_title: Value<bool>,
    pub(super) kind: DialogKind,
    /// A popover's place, as far as the caller gave it.
    pub(super) placement: Option<SurfacePlacement>,
    /// Whether a sheet or a drawer is modal, unless it says nothing.
    pub(super) modal: Option<bool>,
    pub(super) flush: bool,
    pub(super) handle: bool,
    /// The lengths a drawer rests at; empty without snap points.
    pub(super) snap_points: Vec<Length>,
    pub(super) snap_point: Option<Signal<usize>>,
    pub(super) dismiss: Option<DismissOn>,
    /// The description in spans of its own styles, instead of the dialog's
    /// plain one.
    pub(super) description_spans: Option<Value<Vec<Span>>>,
    pub(super) closable: Value<bool>,
    pub(super) media: Option<ViewFn>,
    pub(super) content: Option<ViewFn>,
    pub(super) footer: Option<ViewFn>,
}

impl Settings {
    /// The behavior of the dialog; `None` for a popover, which is a popup.
    pub(super) fn mode(&self) -> Option<DialogMode> {
        match self.kind {
            DialogKind::Modal => Some(DialogMode::Modal),
            DialogKind::AlertModal => Some(DialogMode::AlertModal),
            DialogKind::Sheet(edge) | DialogKind::Drawer(edge) => Some(DialogMode::Drawer {
                edge,
                modal: self.modal.unwrap_or(true),
            }),
            DialogKind::Popover => None,
        }
    }

    /// Whether the page is out of reach while the dialog is open.
    pub(super) fn is_modal(&self) -> bool {
        self.mode().is_some_and(DialogMode::is_modal)
    }

    /// Where a drawer comes to rest, if anywhere but fully open.
    pub(super) fn snaps(&self) -> Option<SnapPoints> {
        (!self.snap_points.is_empty()).then(|| SnapPoints {
            lengths: self.snap_points.clone(),
            at: self.snap_point,
        })
    }

    /// The options the caller gave that this kind of dialog has no use for.
    pub(super) fn unused(&self) -> Vec<&'static str> {
        let popover = self.kind == DialogKind::Popover;
        let drawer = matches!(self.kind, DialogKind::Drawer(_));
        let along_edge = drawer || matches!(self.kind, DialogKind::Sheet(_));
        let has_snap_points = !self.snap_points.is_empty();
        let uses = [
            (
                self.dismiss.is_some() && popover,
                ".dismiss(..) is for every kind but a Popover, which closes when the focus leaves",
            ),
            (
                self.modal.is_some() && !along_edge,
                ".modal(..) is for a Sheet or a Drawer",
            ),
            (
                self.placement.is_some() && !popover,
                ".placement(..) is for a Popover",
            ),
            (self.handle && !drawer, ".drag_handle(..) is for a Drawer"),
            (
                has_snap_points && !drawer,
                ".snap_points(..) is for a Drawer",
            ),
            (
                self.snap_point.is_some() && !(drawer && has_snap_points),
                ".snap_point(..) is for a Drawer with .snap_points(..)",
            ),
        ];
        let unused = uses.into_iter().filter(|(unused, _)| *unused);
        unused.map(|(_, what)| what).collect()
    }
}
