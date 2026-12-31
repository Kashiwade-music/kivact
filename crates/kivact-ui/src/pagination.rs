//! Role: The pagination: page buttons, their window and the page field.

mod cells;
mod count;
mod draft;
pub(crate) mod look;
mod view;

pub use cells::PaginationWindow;
pub use count::{IntoPageCount, PageCount, PagedItems};
pub use look::{PageItem, PaginationMode};
pub use view::{Pagination, pagination};
