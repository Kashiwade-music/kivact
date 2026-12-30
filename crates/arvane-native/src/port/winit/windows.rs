//! Role: The open windows of the native loop, by app id and by winit id.

use crate::port::winit::foreign::ForeignConnections;
use crate::port::winit::open::outer_rect;
use crate::port::winit::window::WinitWindow;
use arvane_shell::{InjectedInput, WindowInput};
use kivact_types::{Rect, RequestId, WindowId, WindowMode};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use winit::window::WindowId as WinitWindowId;

/// One open window and the input state the loop keeps for it.
pub(super) struct NativeWindow {
    pub(super) window: WinitWindow,
    pub(super) input: WindowInput,
    /// Injected input batches and the request each finishes.
    pub(super) injected: VecDeque<(Vec<InjectedInput>, RequestId)>,
    /// The window it was declared in, and its kind: closing a modal window
    /// re-enables that parent.
    pub(super) parent: Option<(WindowId, WindowMode)>,
}

// xtask-allow(state): independent: placement is the platform capability fixed by WindowTable::new; foreign is the loop's foreign-child connections, written only through foreign_connections_mut while a window opens
/// The open windows of one running loop.
pub(super) struct WindowTable {
    by_id: BTreeMap<WindowId, NativeWindow>,
    ids: HashMap<WinitWindowId, WindowId>,
    pending_show: Vec<WindowId>,
    placement: bool,
    /// The loop's connection shared by foreign child windows.
    foreign: RefCell<ForeignConnections>,
}

impl WindowTable {
    /// An empty table; `placement` is whether the platform honours explicit
    /// window placement (false on Wayland).
    pub(super) fn new(placement: bool) -> Self {
        Self {
            by_id: BTreeMap::new(),
            ids: HashMap::new(),
            pending_show: Vec::new(),
            placement,
            foreign: RefCell::new(ForeignConnections::new()),
        }
    }

    /// Add a window and its winit id.
    pub(super) fn insert(&mut self, id: WindowId, winit_id: WinitWindowId, window: NativeWindow) {
        self.ids.insert(winit_id, id);
        self.by_id.insert(id, window);
    }

    /// The window with `id`, if it is open.
    pub(super) fn get(&self, id: WindowId) -> Option<&NativeWindow> {
        self.by_id.get(&id)
    }

    /// The window with `id`, if it is open.
    pub(super) fn get_mut(&mut self, id: WindowId) -> Option<&mut NativeWindow> {
        self.by_id.get_mut(&id)
    }

    /// The app id of the window with `winit_id`.
    pub(super) fn by_winit(&self, winit_id: WinitWindowId) -> Option<WindowId> {
        self.ids.get(&winit_id).copied()
    }

    /// Remove a window and its winit id.
    pub(super) fn remove(&mut self, id: WindowId) -> Option<NativeWindow> {
        let window = self.by_id.remove(&id)?;
        self.ids.remove(&window.window.window.id());
        Some(window)
    }

    /// The open windows, ascending by id.
    pub(super) fn ids(&self) -> Vec<WindowId> {
        self.by_id.keys().copied().collect()
    }

    /// Where the open windows declared in `parent` are, the newest last. A
    /// minimized window is at no place.
    pub(super) fn children_of(&self, parent: WindowId) -> Vec<Rect> {
        self.by_id
            .values()
            .filter(|native| native.parent.is_some_and(|(id, _)| id == parent))
            .map(|native| &native.window.window)
            .filter(|window| window.is_minimized() != Some(true))
            .filter_map(|window| outer_rect(window))
            .collect()
    }

    /// Show `id` when the current callback returns.
    pub(super) fn push_pending_show(&mut self, id: WindowId) {
        self.pending_show.push(id);
    }

    /// Take the windows to show once the current callback returned.
    pub(super) fn take_pending_show(&mut self) -> Vec<WindowId> {
        std::mem::take(&mut self.pending_show)
    }

    /// Whether the platform honours explicit window placement.
    pub(super) fn placement(&self) -> bool {
        self.placement
    }

    /// The loop's connection shared by foreign child windows.
    pub(super) fn foreign_connections_mut(&self) -> std::cell::RefMut<'_, ForeignConnections> {
        self.foreign.borrow_mut()
    }

    /// The first queued injection batch of the lowest open window id.
    pub(super) fn next_injected(&mut self) -> Option<(WindowId, Vec<InjectedInput>, RequestId)> {
        for (id, window) in &mut self.by_id {
            if let Some((inputs, request)) = window.injected.pop_front() {
                return Some((*id, inputs, request));
            }
        }
        None
    }
}
