//! Role: Views describe elements, control flow, input and semantics.

// Also the rest of the view machinery: the owner boundaries that wrap a
// child (`provide`, `provide_theme`), the App's root (root owner,
// environment, focus source, theme and root node), the retained tree,
// overlays and modals (the builder, the overlay index and the input policy
// the client applies while they are open), keyboard focus, the pointer's
// hover and the requests to the host (focus and platform effects).

#![allow(
    clippy::type_complexity,
    reason = "handler and effect closures are stored as boxed trait objects throughout"
)]

mod authored;
pub(crate) mod boundary;
pub(crate) mod descriptor;
pub(crate) mod devtools_hook_traits;
pub(crate) mod devtools_hooks;
pub(crate) mod drawable;
mod drawable_share;
pub(crate) mod element_data;
mod exit_layout;
pub(crate) mod flow;
pub(crate) mod focus;
mod focus_commit;
pub(crate) mod foreign;
pub(crate) mod foreign_window;
pub(crate) mod handler_layers;
pub(crate) mod hover;
pub(crate) mod input;
pub(crate) mod measured_leaf;
pub(crate) mod measurement;
pub(crate) mod modifier_keys;
pub(crate) mod modifiers;
pub(crate) mod mount;
mod mounted;
mod node_draw;
mod node_modifiers;
pub(crate) mod node_ref;
mod node_ref_visibility;
pub(crate) mod node_states;
mod node_status;
pub(crate) mod node_status_data;
pub(crate) mod overlays;
pub(crate) mod owner;
pub(crate) mod part;
pub(crate) mod part_data;
pub(crate) mod ref_data;
pub(crate) mod requests;
pub(crate) mod root;
pub(crate) mod scroll_timeline;
pub(crate) mod semantics_data;
mod share_error;
pub(crate) mod snapshots;
pub(crate) mod span;
pub(crate) mod state;
mod style_layer;
pub(crate) mod sync_hook;
pub(crate) mod tree;
mod variant;
pub(crate) mod window_view;
mod with_popup;

#[doc(inline)]
pub use crate::view::flow::{
    Dynamic, ErrorBoundary, ListSource, PresenceMode, RowHeight, Show, ShowSome, VirtualList,
    dynamic, error_boundary, for_each, for_index, show, show_some, virtual_list,
};
#[doc(inline)]
pub use boundary::{ReadingDirection, provide_direction, use_direction};
#[doc(inline)]
pub use descriptor::{IntoView, IntoViewFn, View, ViewFn};
#[doc(inline)]
pub use drawable::{Drawable, drawable};
#[cfg(feature = "gpu-interop")]
#[doc(inline)]
pub use drawable_share::DrawableTextures;
#[doc(inline)]
pub use drawable_share::{DrawableFrame, DrawableShare, ShareUpdate};
pub use element_data::Element;
#[doc(inline)]
pub use focus_commit::commit_focused_edit;
pub use hover::pointer_position;
#[doc(inline)]
pub use input::{
    A11yEvent, ButtonPress, Composition, DismissReason, FileEvent, FilePhase, Handled,
    InputPurpose, Key, KeyCode, KeyEvent, Modifiers, MouseButton, PointerButtons, PointerEvent,
    PointerId, PointerKind, PointerPhase, WheelEvent,
};
#[doc(inline)]
pub use kivact_runtime::HandlerResult;
pub use kivact_types::Presence;
#[doc(inline)]
pub use modifier_keys::modifiers;
#[doc(inline)]
pub use mounted::is_mounted;
#[doc(inline)]
pub use part_data::{Availability, Focus};
#[doc(inline)]
pub use scroll_timeline::{ViewRange, scroll_overflow, scroll_progress, view_progress};
#[doc(inline)]
pub use share_error::ShareError;

#[doc(inline)]
pub use exit_layout::ExitLayout;
pub use kivact_types::ImageStatus;
pub use kivact_types::IntrinsicSize;
#[doc(inline)]
pub use kivact_types::{
    A11yAction, A11yRequest, CheckedState, CurrentItem, LiveRegion, Orientation, PopupKind, Role,
    SortDirection, WindowMode, WindowPlacement,
};
#[doc(inline)]
pub use node_ref::{NodeRef, ScrollBehavior, node_ref};
pub use node_status_data::ScrollState;
#[doc(inline)]
pub use overlays::{Overlay, OverlayAlign, Placement, SurfacePlacement, overlay, overlay_at};

#[doc(inline)]
pub use foreign::ForeignChild;
#[doc(inline)]
pub use foreign_window::{ForeignWindow, foreign_window};
pub(crate) use part::Part;
#[doc(inline)]
pub use window_view::{Window, window};
#[doc(inline)]
pub use with_popup::{WithPopup, with_popup};

pub(crate) mod editing_data;
pub(crate) mod ime_session;

mod children;
mod edit_phase;
pub(crate) mod elements;

pub use children::Children;
pub use edit_phase::EditPhase;
pub use elements::{
    ImageFit, Node, Scroll, ScrollAxes, Span, SurfaceSize, Viewport, canvas, column, grid, icon,
    image, node, rich_text, row, scroll, spacer, span, stack, text, viewport,
};
pub use kivact_style::asset::{Asset, AssetBytes};

#[doc(hidden)]
pub use flow::ListInput;
#[doc(hidden)]
pub use style_layer::RecipeName;

#[doc(hidden)]
pub use elements::ViewportTransform;

// xtask-allow(internal-contract): the public path of Variant and Variants is kivact::ui::theme (annex U re-exports them)
pub use authored::Authored;
#[doc(hidden)]
pub use variant::{Variant, Variants};
