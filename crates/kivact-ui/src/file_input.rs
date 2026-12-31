//! Role: A one-line control that picks a file, like an input of type file.
pub(crate) mod look;
mod view;

pub use view::{FileFilters, FileInput, file_input};
