//! Role: The sidebar's panel: its header, content, footer, rail and width handle.

use super::look::SidebarTheme;
use super::look::themed;
use super::pressable::pressable;
use super::resize::{ResizeCx, resize_handle};
use super::state::{
    PanelCx, PanelMotion, PlaceCx, SidebarCollapsible, SidebarCx, SidebarFrameState, SidebarPlace,
    SidebarState, current,
};
use kivact_core::i18n::message;
use kivact_core::state::{Value, callback, memo, provide, try_use_context};
use kivact_core::style::{ScrollbarWidth, style};
use kivact_core::view::{Element, Node, Role, View, column, node, scroll};
use kivact_macros::component;

/// The panel of a sidebar: a header, content that scrolls, and a footer.
///
/// Inside a [`sidebar_provider`](super::sidebar_provider) it opens and closes
/// with the provider. Anywhere else (within a page, a dialog or another
/// sidebar) it is a plain column that stays open; `icon_only` makes such a
/// column show the icons of its rows alone, with their labels as tooltips.
///
/// `rail` puts a thin strip on the inner edge; a press on it opens and closes
/// the sidebar. `bordered(false)` leaves out the line between the provider's
/// panel and the page; `header_divider` draws one under the header, within
/// the header's height.
#[component]
pub fn sidebar(
    header: Option<View>,
    content: Option<View>,
    footer: Option<View>,
    #[prop(default = false)] rail: bool,
    #[prop(default = true)] bordered: bool,
    #[prop(default = false)] header_divider: bool,
    #[prop(default = false)] icon_only: bool,
) -> impl Element {
    let cx = current();
    let place = try_use_context::<PlaceCx>().unwrap_or(PlaceCx::Nested);
    let state = panel_state(cx, place, icon_only, bordered);
    let motion = match (place, cx) {
        (PlaceCx::Provider(SidebarPlace::Docked), Some(cx)) => cx.motion,
        (PlaceCx::Provider(SidebarPlace::Fixed), Some(cx)) => cx.motion,
        _ => PanelMotion::resting(!icon_only),
    };
    let docked = matches!(place, PlaceCx::Provider(SidebarPlace::Docked));
    let state = if header_divider {
        memo(move || SidebarState {
            header_divider,
            ..state.get()
        })
    } else {
        state
    };
    let rail = cx.filter(|_| rail && docked).map(|cx| rail_node(cx, state));
    let resize = try_use_context::<ResizeCx>()
        .filter(|_| docked)
        .map(|resize| resize_handle(resize.0, state));
    let text_share = memo(move || match state.with(|state| state.collapsible) {
        SidebarCollapsible::Icon => motion.get().openness,
        SidebarCollapsible::Offcanvas | SidebarCollapsible::None => 1.0,
    });
    let frame = memo(move || {
        let PanelMotion { openness, width } = motion.get();
        SidebarFrameState {
            panel: state.get(),
            openness,
            width,
        }
    });
    let is_away = memo(move || {
        state.with(|state| state.collapsible) == SidebarCollapsible::Offcanvas
            && motion.get().openness == 0.0
    });
    let body = provide(PanelCx { state, text_share }, move || {
        provide(PlaceCx::Nested, move || {
            sections(state, header, content, footer)
        })
    });
    let panel = themed(
        node().hidden(is_away),
        |r: &SidebarTheme| r.panel_recipe(),
        state,
    )
    .child(body);
    let container = themed(node(), |r: &SidebarTheme| r.container_recipe(), frame)
        .child(panel)
        .child(rail)
        .child(resize);
    themed(node(), |r: &SidebarTheme| r.sidebar_recipe(), frame).child(container)
}

/// The state of a panel: the provider's own beside the page, or an open
/// column's in the sheet and anywhere else.
fn panel_state(
    cx: Option<SidebarCx>,
    place: PlaceCx,
    icon_only: bool,
    bordered: bool,
) -> Value<SidebarState> {
    match (place, cx) {
        (PlaceCx::Provider(SidebarPlace::Sheet), Some(cx)) => memo(move || SidebarState {
            place: SidebarPlace::Sheet,
            side: cx.docked.with(|docked| docked.side),
            ..SidebarState::OPEN
        }),
        (PlaceCx::Provider(_), Some(cx)) => memo(move || SidebarState {
            bordered,
            ..cx.docked.get()
        }),
        _ if icon_only => SidebarState {
            open: false,
            collapsible: SidebarCollapsible::Icon,
            ..SidebarState::OPEN
        }
        .constant(),
        _ => SidebarState::OPEN.constant(),
    }
}

/// The sections of the panel, top to bottom.
fn sections(
    state: Value<SidebarState>,
    header: Option<View>,
    content: Option<View>,
    footer: Option<View>,
) -> (Option<Node>, Option<impl Element>, Option<Node>) {
    let header =
        header.map(|view| themed(column(view), |r: &SidebarTheme| r.header_recipe(), state));
    let content = content.map(|view| {
        let view = scroll(view).style(style().scrollbar_width(ScrollbarWidth::None));
        themed(view, |r: &SidebarTheme| r.content_recipe(), state)
    });
    let footer =
        footer.map(|view| themed(column(view), |r: &SidebarTheme| r.footer_recipe(), state));
    (header, content, footer)
}

/// The strip on the inner edge: a press toggles the sidebar, and a hover shows a thin line.
fn rail_node(cx: SidebarCx, state: Value<SidebarState>) -> Node {
    let rail = pressable(node(), Role::Button, callback(move |()| cx.toggle()));
    let rail = rail
        .name(message("sidebar.toggle", "Toggle Sidebar"))
        .focusable(false);
    themed(rail, |r: &SidebarTheme| r.rail_recipe(), state).child(themed(
        node(),
        |r: &SidebarTheme| r.rail_line_recipe(),
        state,
    ))
}
