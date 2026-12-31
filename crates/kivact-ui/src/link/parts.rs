//! Role: The pieces of a paragraph with links in it.

use kivact_core::state::{Callback, IntoHandler};
use kivact_core::view::Span;

/// A link inside a paragraph, built by [`link_span`].
pub struct LinkSpan {
    pub(super) label: String,
    pub(super) press: Callback<()>,
}

/// A link inside a [`link_text`](crate::link_text): `label` is its text and
/// its name, and `on_press` what it does.
#[track_caller]
pub fn link_span<M>(label: impl Into<String>, on_press: impl IntoHandler<(), M>) -> LinkSpan {
    LinkSpan {
        label: label.into(),
        press: Callback::from_handler(on_press.into_handler()),
    }
}

/// One piece of a paragraph: a string, a [`Span`] with a look of its own, or
/// a [`LinkSpan`].
pub struct LinkTextPart(pub(super) Piece);

pub(super) enum Piece {
    Plain(Span),
    Link(LinkSpan),
}

impl From<&str> for LinkTextPart {
    fn from(text: &str) -> Self {
        Self(Piece::Plain(text.into()))
    }
}

impl From<String> for LinkTextPart {
    fn from(text: String) -> Self {
        Self(Piece::Plain(text.into()))
    }
}

impl From<Span> for LinkTextPart {
    fn from(span: Span) -> Self {
        Self(Piece::Plain(span))
    }
}

impl From<LinkSpan> for LinkTextPart {
    fn from(link: LinkSpan) -> Self {
        Self(Piece::Link(link))
    }
}

/// The pieces of a [`link_text`](crate::link_text) in reading order: a tuple
/// or a `Vec` of strings, [`Span`]s and [`LinkSpan`]s.
pub struct LinkTextParts(pub(super) Vec<LinkTextPart>);

impl<T: Into<LinkTextPart>> From<Vec<T>> for LinkTextParts {
    fn from(parts: Vec<T>) -> Self {
        Self(parts.into_iter().map(Into::into).collect())
    }
}

macro_rules! parts_from_tuple {
    ($($name:ident),+) => {
        impl<$($name: Into<LinkTextPart>),+> From<($($name,)+)> for LinkTextParts {
            #[allow(non_snake_case, reason = "tuple element bindings reuse the type parameter names")]
            fn from(($($name,)+): ($($name,)+)) -> Self {
                Self(vec![$($name.into()),+])
            }
        }
    };
}

parts_from_tuple!(A);
parts_from_tuple!(A, B);
parts_from_tuple!(A, B, C);
parts_from_tuple!(A, B, C, D);
parts_from_tuple!(A, B, C, D, E);
parts_from_tuple!(A, B, C, D, E, F);
parts_from_tuple!(A, B, C, D, E, F, G);
parts_from_tuple!(A, B, C, D, E, F, G, H);
parts_from_tuple!(A, B, C, D, E, F, G, H, I);
