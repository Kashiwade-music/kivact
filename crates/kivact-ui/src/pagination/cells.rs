//! Role: Which cells a pagination shows, and where each control leads.

use crate::pagination::look::PageItem;

/// Which page numbers a pagination shows around the current one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaginationWindow {
    /// The first page, the last page and the neighbours of the current page.
    #[default]
    Adjacent,
    /// The same number of cells on every page: near an end the window grows
    /// on the other side.
    Buffered,
}

/// The page cells of `count` pages around `page`. With `has_more` the last
/// known page is followed by an ellipsis.
pub(super) fn pages(
    page: usize,
    count: usize,
    siblings: usize,
    window: PaginationWindow,
    has_more: bool,
) -> Vec<PageItem> {
    let mut cells = match window {
        PaginationWindow::Adjacent => adjacent_pages(page, count, siblings),
        PaginationWindow::Buffered => buffered_pages(page, count, siblings),
    };
    if has_more && count > 0 {
        cells.push(PageItem::Ellipsis);
    }
    cells
}

/// The page `cell` leads to from page `at`; `last` is the last page and
/// `delta` what the previous and next controls move by.
pub(super) fn target_page(cell: PageItem, at: usize, last: usize, delta: usize) -> usize {
    match cell {
        PageItem::First => 0,
        PageItem::Previous => at.saturating_sub(delta),
        PageItem::Next => at.saturating_add(delta),
        PageItem::Last => last,
        PageItem::Page(n) => n,
        PageItem::Ellipsis => at,
    }
}

/// Whether `cell` leads nowhere from page `current` of `count`.
pub(super) fn is_at_end(cell: PageItem, current: usize, count: usize, has_more: bool) -> bool {
    match cell {
        PageItem::First | PageItem::Previous => current == 0 || count == 0,
        PageItem::Next => !has_more && current.saturating_add(1) >= count,
        PageItem::Last => current.saturating_add(1) >= count,
        PageItem::Page(_) | PageItem::Ellipsis => false,
    }
}

fn adjacent_pages(page: usize, count: usize, siblings: usize) -> Vec<PageItem> {
    let mut out = Vec::new();
    let mut shown = vec![0, count.saturating_sub(1)];
    shown.extend(
        page.saturating_sub(siblings)..=page.saturating_add(siblings).min(count.saturating_sub(1)),
    );
    shown.retain(|n| *n < count);
    shown.sort_unstable();
    shown.dedup();
    let mut last = None;
    for n in shown {
        if last.is_some_and(|before| n > before + 1) {
            out.push(PageItem::Ellipsis);
        }
        out.push(PageItem::Page(n));
        last = Some(n);
    }
    out
}

fn buffered_pages(page: usize, count: usize, siblings: usize) -> Vec<PageItem> {
    let adjacent = siblings.saturating_mul(2);
    if count <= 5usize.saturating_add(adjacent) {
        return (0..count).map(PageItem::Page).collect();
    }
    let current = page.min(count - 1);
    let left = current.saturating_sub(siblings);
    let right = current.saturating_add(siblings).min(count - 1);
    let gap_left = left > 1;
    let gap_right = right < count - 2;
    let mut cells = Vec::new();
    if gap_left {
        cells.extend([PageItem::Page(0), PageItem::Ellipsis]);
    }
    let (start, end) = match (gap_left, gap_right) {
        (false, true) => (0, 2usize.saturating_add(adjacent)),
        (true, false) => (
            count.saturating_sub(3usize.saturating_add(adjacent)),
            count - 1,
        ),
        (true, true) => (left, right),
        (false, false) => (0, count - 1),
    };
    cells.extend((start..=end).map(PageItem::Page));
    if gap_right {
        cells.extend([PageItem::Ellipsis, PageItem::Page(count - 1)]);
    }
    cells
}
