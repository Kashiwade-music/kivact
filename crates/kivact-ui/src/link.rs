//! Role: Links: one on its own, and links inside a paragraph.
//!
//! [`link`] is a pressable line of text with `Role::Link`; [`link_text`] is a
//! paragraph in which some pieces are such links. Both take their look from
//! one recipe, [`LinkTheme::root`](look::LinkTheme::root). A link does not
//! navigate by itself: its press handler does.
pub(crate) mod look;
mod parts;
mod text;
mod view;

pub use look::LinkUnderline;
pub use parts::{LinkSpan, LinkTextPart, LinkTextParts, link_span};
pub use text::{LinkText, link_text};
pub use view::{Link, link};
