//! Role: The provider lays the sidebar beside or over the page and shares its state.

use super::look::{SidebarTheme, themed};
use super::resize::ResizeCx;
use super::state::{
    PanelMotion, PlaceCx, SidebarCollapsible, SidebarCx, SidebarFrameState, SidebarPlace,
    SidebarResize, SidebarSide, SidebarState, SidebarVariant,
};
use crate::dialog::DialogKind;
use crate::dialog::look::{DialogState, DialogTheme, DrawerState};
use crate::layer::with_base_recipe_style;
use kivact_core::custom::Caller;
use kivact_core::geometry::Edge;
use kivact_core::i18n::message;
use kivact_core::motion::{Easing, Transition, animated};
use kivact_core::platform::{CommandKey, capabilities, window_size};
use kivact_core::state::{IntoValue, Signal, Value, memo, on_cleanup, provide, signal};
use kivact_core::style::{FlexDirection, style};
use kivact_core::view::{
    Element, Handled, IntoView, Key, KeyEvent, Node, Placement, Variants, View, ViewFn, column,
    node, node_ref, overlay, show,
};
use kivact_interaction::{DialogMode, use_dialog};
use kivact_macros::component;

/// How long the sidebar takes to open or close.
const MOTION_MS: f64 = 200.0;

/// A sidebar with the page beside it, opened and closed by `open`.
///
/// `sidebar` builds a [`sidebar`](super::sidebar()), and `page` is what stands
/// beside it. `open` is the application's state, so the application can
/// persist it. The trigger, the rail, [`use_sidebar`](super::use_sidebar) and
/// Ctrl+B (Cmd+B on a Mac) write it. The shortcut works while the focus is
/// inside the provider; make the provider the root view of the App to have it
/// everywhere. The provider fills its parent, so give the parent a size.
///
/// In a window narrower than `sheet_below` px (768 by default) the sidebar is
/// a sheet over the page, closed whenever the window gets that narrow; the
/// same controls open it. That is why `sidebar` is a function: it builds the
/// panel again for its new place.
///
/// - `side`, `collapsible` and `.variant(SidebarVariant::Floating)` are where
///   the sidebar stands, what closing it does and how it is framed.
/// - `width` is the width of the open sidebar in px instead of the theme's.
///   `resize` lets the user drag it.
/// - `header` is a bar over both the sidebar and the page.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{SidebarCollapsible, sidebar, sidebar_group, sidebar_menu};
/// use kivact::ui::{sidebar_menu_button, sidebar_provider, sidebar_trigger};
///
/// fn navigation() -> impl IntoView {
///     sidebar()
///         .header(text("Acme"))
///         .content(sidebar_group("Application").content(sidebar_menu((
///             sidebar_menu_button("Home").icon(icon("check")).active(true),
///             sidebar_menu_button("Inbox").icon(icon("copy")).badge("12"),
///         ))))
///         .rail(true)
/// }
///
/// fn app() -> impl IntoView {
///     let open = signal(true);
///     sidebar_provider(open, navigation, column((sidebar_trigger(), text("Page"))))
///         .collapsible(SidebarCollapsible::Icon)
/// }
/// ```
#[component]
pub fn sidebar_provider(
    open: Signal<bool>,
    sidebar: ViewFn,
    page: View,
    header: Option<View>,
    #[prop(default = SidebarSide::Left)] side: SidebarSide,
    #[prop(default = SidebarCollapsible::Offcanvas)] collapsible: SidebarCollapsible,
    width: Option<Value<f64>>,
    resize: Option<SidebarResize>,
    #[prop(default = 768.0)] sheet_below: Value<f64>,
    #[caller] caller: Caller,
) -> impl Element {
    let fixed = collapsible == SidebarCollapsible::None;
    let is_open = memo(move || fixed || open.get());
    let openness = animated(
        move || if is_open.get() { 1.0 } else { 0.0 },
        Transition::tween(MOTION_MS, Easing::Linear),
    )
    .into_value();
    let variants = caller.variants();
    let docked = memo(move || SidebarState {
        place: if fixed {
            SidebarPlace::Fixed
        } else {
            SidebarPlace::Docked
        },
        open: is_open.get(),
        collapsible,
        side,
        variant: variants.get::<SidebarVariant>().unwrap_or_default(),
        bordered: true,
        header_divider: false,
    });
    let motion = memo(move || PanelMotion {
        openness: openness.get(),
        width: match resize {
            Some(resize) => Some(resize.width.get().clamp(resize.min, resize.max)),
            None => width.map(|width| width.get()),
        },
    });
    let narrow = memo(move || !fixed && window_size().get().width < sheet_below.get());
    let cx = SidebarCx {
        open,
        narrow,
        sheet: signal(false),
        docked,
        motion,
    };
    let body = provide(cx, move || match resize {
        Some(resize) => {
            provide(ResizeCx(resize), move || body(cx, sidebar, page, header)).into_view()
        }
        None => body(cx, sidebar, page, header),
    });
    let frame = memo(move || {
        let PanelMotion { openness, width } = motion.get();
        SidebarFrameState {
            panel: docked.get(),
            openness,
            width,
        }
    });
    themed(column(body), |r: &SidebarTheme| r.root_recipe(), frame)
        .on_key(move |event| shortcut(cx, event))
}

/// Ctrl+B, or Cmd+B on a Mac, toggles the sidebar.
fn shortcut(cx: SidebarCx, event: KeyEvent) -> Handled {
    let held = event.modifiers();
    let command = match capabilities().get_untracked().command_key {
        CommandKey::Command => held.meta && !held.ctrl,
        CommandKey::Ctrl => held.ctrl && !held.meta,
    };
    if command && !held.alt && !held.shift && event.key() == Key::Char('b') {
        cx.toggle();
        Handled::Yes
    } else {
        Handled::No
    }
}

/// The header over the row of the sidebar and the page, and the narrow window's sheet.
fn body(cx: SidebarCx, sidebar: ViewFn, page: View, header: Option<View>) -> View {
    let SidebarCx { narrow, docked, .. } = cx;
    let (place, side) = docked.with_untracked(|state| (state.place, state.side));
    let panel = {
        let sidebar = sidebar.clone();
        show(
            move || !narrow.get(),
            move || place_panel(place, sidebar.clone()),
        )
        .into_view()
    };
    // The page is a card beside an inset panel only while there is one beside it.
    let beside = memo(move || SidebarState {
        variant: if narrow.get() {
            SidebarVariant::Sidebar
        } else {
            docked.with(|state| state.variant)
        },
        ..docked.get()
    });
    let page = provide(PlaceCx::Nested, move || page);
    let page = themed(
        node().child(page),
        |r: &SidebarTheme| r.inset_recipe(),
        beside,
    )
    .into_view();
    let row = node()
        .style(
            style()
                .flex_direction(FlexDirection::Row)
                .flex_grow(1)
                .min_height(0)
                .min_width(0),
        )
        .child(match side {
            SidebarSide::Left => (panel, page),
            SidebarSide::Right => (page, panel),
        });
    (header, row, sheet(cx, side, sidebar)).into_view()
}

/// The sidebar the application builds, told that it stands at `place`.
fn place_panel(place: SidebarPlace, sidebar: ViewFn) -> impl IntoView {
    provide(PlaceCx::Provider(place), move || sidebar.call(()))
}

/// The sidebar in a modal sheet at the edge of a narrow window, with the
/// scrim and the motion of the theme's drawer.
fn sheet(cx: SidebarCx, side: SidebarSide, sidebar: ViewFn) -> impl IntoView {
    let edge = match side {
        SidebarSide::Left => Edge::Left,
        SidebarSide::Right => Edge::Right,
    };
    let SidebarCx { narrow, sheet, .. } = cx;
    let dialog = use_dialog(sheet, DialogMode::Drawer { edge, modal: true });
    let shown = move || narrow.get() && sheet.get();
    show(shown, move || {
        // A sheet that leaves because the window got wide is closed in the next narrow one.
        on_cleanup(move || {
            if !narrow.get_untracked() {
                sheet.set(false);
            }
        });
        let sidebar = sidebar.clone();
        let surface = dialog.content();
        let input = surface.state();
        let state = memo(move || DialogState {
            input: input.get().input,
            open: sheet.get(),
            kind: DialogKind::Drawer(edge),
            side: Placement::Center,
            has_media: false,
            flush: true,
            drawer: DrawerState::default(),
        });
        let panel = node().child(place_panel(SidebarPlace::Sheet, sidebar));
        let panel = drawer_part(panel, |r| r.surface_recipe(), state);
        let panel = themed(panel, |r: &SidebarTheme| r.sheet_recipe(), cx.docked);
        let scrim = drawer_part(node(), |r| r.scrim_recipe(), state);
        let layer = overlay(node_ref(), Placement::Center, panel)
            .with_node(|node| node.part(surface))
            .name(message("sidebar.sheet", "Sidebar"));
        (scrim, layer)
    })
}

/// `node` under the look of a part of the theme's drawer.
fn drawer_part(
    node: Node,
    pick: fn(&DialogTheme) -> &crate::recipe::Recipe<DialogState>,
    state: Value<DialogState>,
) -> Node {
    with_base_recipe_style(node, pick, &Variants::default(), move || state.get())
}
