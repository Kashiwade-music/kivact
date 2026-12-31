//! Role: What a pagination counts: its pages, or items and how many a page has.

use kivact_core::state::{IntoValue, Signal, Value, memo};

/// Items shown a page at a time: `pagination(PagedItems::new(95, 20), page)`.
#[derive(Clone, Copy)]
pub struct PagedItems {
    pub(super) total: Value<u64>,
    pub(super) page_size: Value<u32>,
    pub(super) sizes: Option<PageSizes>,
}

/// The page sizes a reader chooses from.
#[derive(Clone, Copy)]
pub(super) struct PageSizes {
    pub(super) chosen: Signal<u32>,
    pub(super) options: Value<Vec<u32>>,
}

impl PagedItems {
    /// `total` items, `page_size` of them on a page.
    pub fn new(total: impl IntoValue<u64>, page_size: impl IntoValue<u32>) -> Self {
        Self {
            total: total.into_value(),
            page_size: page_size.into_value(),
            sizes: None,
        }
    }

    /// `total` items, and a select that sets `page_size` to one of `options`
    /// and goes back to the first page.
    pub fn with_sizes(
        total: impl IntoValue<u64>,
        page_size: Signal<u32>,
        options: impl IntoValue<Vec<u32>>,
    ) -> Self {
        Self {
            total: total.into_value(),
            page_size: page_size.into_value(),
            sizes: Some(PageSizes {
                chosen: page_size,
                options: options.into_value(),
            }),
        }
    }
}

/// What a pagination counts.
#[derive(Clone, Copy)]
pub enum PageCount {
    /// The pages.
    Pages(Value<usize>),
    /// The items, from which the number of pages follows.
    Items(PagedItems),
}

impl PageCount {
    /// The number of pages.
    pub(super) fn pages(self) -> Value<usize> {
        match self {
            Self::Pages(pages) => pages,
            Self::Items(items) => memo(move || {
                let size = u64::from(items.page_size.get().max(1));
                usize::try_from(items.total.get().div_ceil(size)).unwrap_or(usize::MAX)
            }),
        }
    }

    /// The items, when they are what is counted.
    pub(super) fn items(self) -> Option<PagedItems> {
        match self {
            Self::Pages(_) => None,
            Self::Items(items) => Some(items),
        }
    }
}

/// Pass the number of pages (`12`, a signal or a closure) or [`PagedItems`].
///
/// `Kind` tells the two apart for the compiler; it is always inferred.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not what a pagination counts",
    note = "pass the number of pages, as a `usize`, a signal or a closure, or `PagedItems`"
)]
pub trait IntoPageCount<Kind> {
    /// The count.
    fn into_page_count(self) -> PageCount;
}

impl<T: IntoValue<usize>> IntoPageCount<Value<usize>> for T {
    fn into_page_count(self) -> PageCount {
        PageCount::Pages(self.into_value())
    }
}

impl IntoPageCount<PagedItems> for PagedItems {
    fn into_page_count(self) -> PageCount {
        PageCount::Items(self)
    }
}
