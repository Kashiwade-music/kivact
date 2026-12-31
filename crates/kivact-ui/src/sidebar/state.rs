//! Role: The sidebar's enums, the provider's context and the states its parts read.
//!
//! The provider's [`SidebarCx`] reaches everything below it. A panel (`sidebar()`)
//! gives its own [`SidebarState`] to the parts inside it, so a panel within a
//! page or within another panel keeps its own width whatever the provider's
//! sidebar does. A part outside every panel reads an open sidebar.

use crate::ControlSize;
use kivact_core::state::{IntoValue, Signal, Value, try_use_context};
use kivact_core::view::Variant;
use kivact_macros::Prop;

/// The width of a sidebar the user can drag, between `min` and `max`.
///
/// `width` is the application's state, so it can persist the width.
#[derive(Clone, Copy, Debug)]
pub struct SidebarResize {
    /// The width in px. The sidebar shows it kept between `min` and `max`.
    pub width: Signal<f64>,
    /// The narrowest width.
    pub min: f64,
    /// The widest width.
    pub max: f64,
}

/// The side of the page a sidebar sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SidebarSide {
    /// At the left edge.
    #[default]
    Left,
    /// At the right edge.
    Right,
}

/// How a sidebar is framed. Give it to the provider with `.variant(..)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum SidebarVariant {
    /// A full-height panel with a border on the inner edge.
    #[default]
    Sidebar,
    /// A panel 8 px inside the edges, with an outline and a shadow.
    Floating,
    /// A panel on the sidebar's color, with the page as a card beside it.
    Inset,
}

impl Variant for SidebarVariant {}

impl SidebarVariant {
    /// Whether the panel keeps 8 px to the edges (`Floating` and `Inset`).
    pub(crate) fn is_framed(self) -> bool {
        self != SidebarVariant::Sidebar
    }
}

/// What a closed sidebar does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SidebarCollapsible {
    /// It slides out of view completely.
    #[default]
    Offcanvas,
    /// It shrinks to a column of icons with tooltips.
    Icon,
    /// It cannot be closed.
    None,
}

/// The look of a [`sidebar_menu_button`](super::sidebar_menu_button). Give it with `.variant(..)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum SidebarMenuButtonVariant {
    /// No edge: a fill while hovered, pressed or active.
    #[default]
    Default,
    /// On the page color, with a line around it.
    Outline,
}

impl Variant for SidebarMenuButtonVariant {}

/// Where a menu row with `open` shows its chevron, and what opens the sub list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SidebarChevron {
    /// At the end of the row; the whole row opens the list.
    #[default]
    End,
    /// Before the icon, as in a file tree; the whole row opens the list.
    Start,
    /// A button of its own at the end; the row keeps its own press.
    Action,
    /// A button over the icon, shown while the row is hovered; the row keeps its own press.
    Icon,
}

impl SidebarChevron {
    /// Whether the chevron is a button beside the row's own.
    pub(crate) fn is_button(self) -> bool {
        matches!(self, SidebarChevron::Action | SidebarChevron::Icon)
    }
}

/// Where a panel is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarPlace {
    /// Beside the page: it opens and closes with the provider.
    Docked,
    /// In the sheet a narrow window shows over the page.
    Sheet,
    /// Anywhere else, or a sidebar that cannot close: a plain column.
    Fixed,
}

/// What the provider shares with everything below it.
#[derive(Clone, Copy)]
pub(crate) struct SidebarCx {
    pub(crate) open: Signal<bool>,
    /// Whether the window is too narrow for a sidebar beside the page.
    pub(crate) narrow: Value<bool>,
    /// Whether the sheet of a narrow window is open; false in a wide one.
    pub(crate) sheet: Signal<bool>,
    /// The state of the provider's own panel while it is docked.
    pub(crate) docked: Value<SidebarState>,
    /// How far that panel is open while it moves, and how wide.
    pub(crate) motion: Value<PanelMotion>,
}

/// What changes with every frame while a panel opens, closes or is resized.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PanelMotion {
    /// 0 closed, 1 open.
    pub(crate) openness: f64,
    /// The width of the open panel in px; `None` is the theme's.
    pub(crate) width: Option<f64>,
}

impl PanelMotion {
    /// A panel at rest: open, or a column of icons.
    pub(crate) fn resting(open: bool) -> Value<Self> {
        let motion = Self {
            openness: if open { 1.0 } else { 0.0 },
            width: None,
        };
        (move || motion).into_value()
    }
}

impl SidebarCx {
    /// The open state in use: the sheet's in a narrow window.
    fn target(self) -> Signal<bool> {
        if self.narrow.get_untracked() {
            self.sheet
        } else {
            self.open
        }
    }

    /// Open or close the sidebar, unless it cannot close.
    pub(crate) fn set_open(self, open: bool) {
        if self.docked.with_untracked(|state| state.collapsible) != SidebarCollapsible::None {
            self.target().set(open);
        }
    }

    pub(crate) fn toggle(self) {
        self.set_open(!self.target().get_untracked());
    }
}

/// What a `sidebar()` below is.
#[derive(Clone, Copy)]
pub(crate) enum PlaceCx {
    /// The provider's own panel, at this place.
    Provider(SidebarPlace),
    /// A column of its own, within a panel or the page.
    Nested,
}

/// The panel around a part.
#[derive(Clone, Copy)]
pub(crate) struct PanelCx {
    pub(crate) state: Value<SidebarState>,
    /// See [`text_share`].
    pub(crate) text_share: Value<f64>,
}

/// The provider above the current owner.
pub(crate) fn current() -> Option<SidebarCx> {
    try_use_context::<SidebarCx>()
}

/// The state of the panel around the current owner, or an open panel's outside one.
pub(crate) fn panel_state() -> Value<SidebarState> {
    try_use_context::<PanelCx>().map_or_else(|| SidebarState::OPEN.constant(), |cx| cx.state)
}

/// How much of a row's text shows in the panel around the current owner: 1 all
/// of it, 0 in a column of icons. It changes while such a column opens or
/// closes.
pub(crate) fn text_share() -> Value<f64> {
    try_use_context::<PanelCx>().map_or_else(|| (|| 1.0).into_value(), |cx| cx.text_share)
}

/// The sidebar of the provider above the current owner. Get it with [`use_sidebar`].
#[derive(Clone, Copy)]
pub struct SidebarHandle {
    cx: SidebarCx,
}

impl SidebarHandle {
    /// Whether the sidebar is open: the docked panel, or the sheet in a narrow window.
    pub fn is_open(self) -> Value<bool> {
        let cx = self.cx;
        (move || {
            if cx.narrow.get() {
                cx.sheet.get()
            } else {
                cx.docked.with(|state| state.open)
            }
        })
        .into_value()
    }

    /// Whether the sidebar is a column of icons.
    pub fn is_icon_only(self) -> Value<bool> {
        let cx = self.cx;
        (move || !cx.narrow.get() && cx.docked.with(SidebarState::is_icon_only)).into_value()
    }

    /// Whether the window is so narrow that the sidebar is a sheet over the page.
    pub fn is_sheet(self) -> Value<bool> {
        self.cx.narrow
    }

    /// Open the sidebar.
    pub fn show(self) {
        self.cx.set_open(true);
    }

    /// Close the sidebar, unless it cannot close.
    pub fn hide(self) {
        self.cx.set_open(false);
    }

    /// Open the sidebar if it is closed, else close it.
    pub fn toggle(self) {
        self.cx.toggle();
    }
}

/// The sidebar of the nearest provider above, or `None` outside one.
pub fn use_sidebar() -> Option<SidebarHandle> {
    current().map(|cx| SidebarHandle { cx })
}

/// What the parts of a sidebar's panel read. It says where the panel is or is
/// going; the parts that move with it get a [`SidebarFrameState`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidebarState {
    /// Where the panel is.
    pub place: SidebarPlace,
    /// Whether the sidebar is open.
    pub open: bool,
    /// What closing does.
    pub collapsible: SidebarCollapsible,
    /// The side of the page.
    pub side: SidebarSide,
    /// The frame.
    pub variant: SidebarVariant,
    /// Whether a line parts a docked, unframed panel from the page.
    pub bordered: bool,
    /// Whether a line parts the header from the content.
    pub header_divider: bool,
}

/// What the parts that make room for a panel read: they follow it while it
/// opens, closes or is resized.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidebarFrameState {
    pub panel: SidebarState,
    /// How far the panel is open while it moves: 0 closed, 1 open.
    pub openness: f64,
    /// The width of the open panel in px; `None` is the theme's.
    pub width: Option<f64>,
}

impl SidebarState {
    /// An open panel with the defaults.
    pub(crate) const OPEN: Self = Self {
        place: SidebarPlace::Fixed,
        open: true,
        collapsible: SidebarCollapsible::None,
        side: SidebarSide::Left,
        variant: SidebarVariant::Sidebar,
        bordered: false,
        header_divider: false,
    };

    /// This state as a value that never changes.
    pub(crate) fn constant(self) -> Value<Self> {
        (move || self).into_value()
    }

    /// Whether the panel is a column of icons, or on its way to one.
    pub fn is_icon_only(&self) -> bool {
        self.collapsible == SidebarCollapsible::Icon && !self.open
    }
}

/// What the chevron in the label row of a group reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidebarGroupState {
    /// The panel around the group.
    pub panel: SidebarState,
    /// Whether the group is open, or `None` when it cannot close.
    pub expanded: Option<bool>,
}

/// What the label row of a group reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidebarGroupLabelState {
    pub group: SidebarGroupState,
    /// How much of the text shows while a column of icons opens or closes: 1
    /// all of it, 0 in the column of icons.
    pub text_share: f64,
}

/// What a row of a sidebar menu and the parts around it read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidebarItemState {
    /// Whether the row is the current page.
    pub active: bool,
    /// The panel around the row.
    pub panel: SidebarState,
    /// How many 20 px controls stand at the end of the row, beside its button.
    pub actions: usize,
    /// Whether the reading direction is right to left.
    pub rtl: bool,
    /// Whether the row is disabled: it takes no press.
    pub disabled: bool,
    /// The row's size.
    pub size: ControlSize,
    /// Whether the row's sub list is open, or `None` when it always shows.
    pub expanded: Option<bool>,
    /// Where the chevron of the sub list is.
    pub chevron: SidebarChevron,
    /// Whether the row's menu is open.
    pub menu_open: bool,
}

impl SidebarItemState {
    /// Whether the row shows its icon alone, or is on its way to it.
    pub fn is_icon_only(&self) -> bool {
        self.panel.is_icon_only()
    }
}

/// What the button of a menu row reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidebarMenuButtonState {
    pub item: SidebarItemState,
    /// How much of the text shows while a column of icons opens or closes: 1
    /// all of it, 0 in the column of icons.
    pub text_share: f64,
}

/// What a [`sidebar_action`](super::sidebar_action) reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidebarActionState {
    /// Whether it waits for its row to be hovered or focused before it shows.
    pub on_hover: bool,
    /// Whether what it opens is open.
    pub expanded: bool,
}

/// The value `share` of the way from `from` to `to`.
pub(super) fn between(from: f64, to: f64, share: f64) -> f64 {
    from + (to - from) * share
}
