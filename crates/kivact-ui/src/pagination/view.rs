//! Role: The pagination component: its page controls, page size and summary.

use crate::pagination::cells::{PaginationWindow, is_at_end, pages, target_page};
use crate::pagination::count::{IntoPageCount, PageSizes};
use crate::pagination::look::{
    PageItem, PaginationItemState, PaginationMode, PaginationSummary, PaginationTheme,
};
use kivact_core::custom::Caller;
use kivact_core::i18n::message;
use kivact_core::state::{IntoValue, Signal, Value, binding, memo};
use kivact_core::view::{
    CurrentItem, Element, Handled, IntoView, Key, Node, NodeRef, Orientation, ReadingDirection,
    Role, Variants, View, dynamic, for_each, icon, node, node_ref, text, use_direction,
};
use kivact_interaction::ListItem;
use kivact_macros::component;
use std::rc::Rc;

/// Buttons that move `page`, a zero-based page of `count`: the number of pages,
/// or [`PagedItems`](crate::PagedItems).
///
/// `mode` is what stands between the previous and next buttons: the page
/// numbers, dots, a page field, the position as "2 / 10", or nothing.
///
/// - `arrows(false)` leaves the previous and next buttons out, and `first_last(true)` adds
///   the first and last ones. `step` is how many pages an arrow moves (default 1).
/// - `siblings` is how many pages show on either side of the current one (default 1), and
///   `window` how the numbers are chosen.
/// - `has_more(true)` is for a total that is not known yet: `count` is what is known, an
///   ellipsis follows it, and the next button goes on past it.
/// - `label_format` writes the one-based page numbers, `item` replaces what a cell shows and
///   `summary` what is said about the position.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{PagedItems, pagination};
///
/// fn pager() -> impl IntoView {
///     let page = signal(0);
///     pagination(12, page)
/// }
///
/// fn results(found: Value<u64>) -> impl IntoView {
///     let (page, page_size) = (signal(0), signal(20));
///     pagination(PagedItems::with_sizes(found, page_size, vec![20, 50, 100]), page)
/// }
/// ```
#[component]
pub fn pagination<C: IntoPageCount<Kind>, Kind>(
    count: C,
    page: Signal<usize>,
    #[prop(default = 1)] siblings: Value<usize>,
    #[prop(default = true)] arrows: Value<bool>,
    #[prop(default = false)] first_last: Value<bool>,
    #[prop(default = 1)] step: Value<usize>,
    #[prop(default = false)] has_more: Value<bool>,
    #[prop(default = PaginationMode::Pages)] mode: PaginationMode,
    #[prop(default = PaginationWindow::Adjacent)] window: PaginationWindow,
    item: Option<Rc<dyn Fn(PageItem) -> View>>,
    label_format: Option<Rc<dyn Fn(usize) -> String>>,
    summary: Option<Rc<dyn Fn(Value<PaginationSummary>) -> View>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let count = count.into_page_count();
    let (items, count) = (count.items(), count.pages());
    let current = memo(move || {
        if has_more.get() {
            page.get()
        } else {
            page.get().min(count.get().saturating_sub(1))
        }
    });
    let facts = memo(move || PaginationSummary {
        page: current.get(),
        count: count.get(),
        total_items: items.map(|items| items.total.get()),
        page_size: items.map_or(1, |items| items.page_size.get().max(1)),
        has_more: has_more.get(),
    });
    let pager = Rc::new(Pager {
        page,
        current,
        count,
        disabled: caller.disabled().unwrap_or_else(|| false.into_value()),
        step,
        has_more,
        item,
        format: label_format.unwrap_or_else(|| Rc::new(|n: usize| n.to_string())),
        mode,
        variants: variants.clone(),
    });
    let middle = match mode {
        PaginationMode::Pages => pager.cells(memo(move || {
            pages(
                current.get(),
                count.get(),
                siblings.get(),
                window,
                has_more.get(),
            )
        })),
        PaginationMode::Dots => pager.dots(),
        PaginationMode::Input => {
            let name = message("pagination.page", "Page");
            let field = crate::pagination::draft::input(page, count, name, pager.disabled);
            wrapped(field, &variants, facts, |r| r.input_recipe()).into_view()
        }
        PaginationMode::Compact | PaginationMode::Arrows => ().into_view(),
    };
    let summary = render_summary(summary, mode, facts, &variants);
    let is_summary_between = matches!(mode, PaginationMode::Compact | PaginationMode::Input);
    let (between, after) = if is_summary_between {
        (summary, None)
    } else {
        (None, summary)
    };
    let before_pages = pager.ends(first_last, arrows, [PageItem::First, PageItem::Previous]);
    let after_pages = pager.ends(arrows, first_last, [PageItem::Next, PageItem::Last]);
    let controls = wrapped(
        (before_pages, between, middle, after_pages, after),
        &variants,
        facts,
        |r| r.controls_recipe(),
    );
    let sizes = items.and_then(|items| items.sizes).map(|sizes| {
        wrapped(size_selector(sizes, page), &variants, facts, |r| {
            r.sizes_recipe()
        })
    });
    let root = node()
        .role(Role::Navigation)
        .name(message("pagination.label", "Pagination"));
    // The dots move the focus themselves, with the page.
    let root = if mode == PaginationMode::Dots {
        root
    } else {
        root.roving_focus(Orientation::Horizontal)
    };
    crate::layer::with_base_recipe_style(
        root,
        |r: &PaginationTheme| r.root_recipe(),
        &variants,
        || (),
    )
    .child((sizes, controls))
}

/// What the cells of a pagination share.
struct Pager {
    page: Signal<usize>,
    current: Value<usize>,
    count: Value<usize>,
    disabled: Value<bool>,
    step: Value<usize>,
    has_more: Value<bool>,
    item: Option<Rc<dyn Fn(PageItem) -> View>>,
    format: Rc<dyn Fn(usize) -> String>,
    mode: PaginationMode,
    variants: Variants,
}

/// One dot of a row of dots, and the row, which the arrow keys walk.
struct Dot {
    index: usize,
    row: Rc<Vec<NodeRef>>,
}

impl Pager {
    /// The cells of a changing list.
    fn cells(self: &Rc<Self>, cells: Value<Vec<PageItem>>) -> View {
        let pager = self.clone();
        // A row can have two ellipses: the second is told from the first by its place.
        let keyed = memo(move || {
            let cells = cells.get().into_iter().enumerate();
            cells
                .map(|(at, cell)| (if cell == PageItem::Ellipsis { at } else { 0 }, cell))
                .collect::<Vec<_>>()
        });
        for_each(
            keyed,
            |cell| *cell,
            move |cell| pager.cell(cell.get_untracked().1, None),
        )
        .into_view()
    }

    /// The controls at one end: each of `cells` while its flag is on.
    fn ends(
        self: &Rc<Self>,
        outer: Value<bool>,
        inner: Value<bool>,
        [first, second]: [PageItem; 2],
    ) -> View {
        self.cells(memo(move || {
            [(outer.get(), first), (inner.get(), second)]
                .into_iter()
                .filter_map(|(shown, cell)| shown.then_some(cell))
                .collect()
        }))
    }

    /// A button for each page, drawn as a dot.
    fn dots(self: &Rc<Self>) -> View {
        let pager = self.clone();
        let dots = dynamic(self.count, move |count| {
            let row = Rc::new((0..count).map(|_| node_ref()).collect::<Vec<_>>());
            (0..count)
                .map(|index| {
                    let row = row.clone();
                    pager.cell(PageItem::Page(index), Some(Dot { index, row }))
                })
                .collect::<Vec<_>>()
        });
        crate::layer::with_recipe_style(
            node()
                .role(Role::Group)
                .name(message("pagination.dots", "Page indicators"))
                .child(dots),
            |r: &PaginationTheme| r.dots_recipe(),
            &self.variants,
            || (),
        )
        .into_view()
    }

    /// The button of `cell`, or the mark of an ellipsis.
    fn cell(&self, cell: PageItem, dot: Option<Dot>) -> View {
        let (current, count) = (self.current, self.count);
        let selected = memo(move || matches!(cell, PageItem::Page(n) if n == current.get()));
        let mode = self.mode;
        let state = move || PaginationItemState {
            current: selected.get(),
            item: cell,
            mode,
        };
        let name = self.name(cell);
        let body = match &self.item {
            Some(slot) => slot(cell),
            None => self.body(cell, state),
        };
        if cell == PageItem::Ellipsis {
            return crate::layer::with_recipe_style(
                node().role(Role::Text).name(name),
                |r: &PaginationTheme| r.ellipsis_recipe(),
                &self.variants,
                || (),
            )
            .child(body)
            .into_view();
        }
        let (page, step, has_more, disabled) = (self.page, self.step, self.has_more, self.disabled);
        let row = dot.as_ref().map(|dot| dot.row.clone());
        let control = crate::button(name)
            .hide_label(true)
            .disabled(move || {
                disabled.get() || is_at_end(cell, current.get(), count.get(), has_more.get())
            })
            .on_press(move || {
                let last = count.get_untracked().saturating_sub(1);
                let step = step.get_untracked().max(1);
                let next = target_page(cell, current.get_untracked(), last, step);
                page.set(if has_more.get_untracked() {
                    next
                } else {
                    next.min(last)
                });
                if let Some(row) = &row {
                    focus_dot(row, page);
                }
            })
            .with_node(|button| {
                button
                    .selected(selected)
                    .current_item(move || selected.get().then_some(CurrentItem::Page))
            });
        let control = match dot {
            Some(dot) => dot_control(control, dot, page, selected, disabled),
            None => control,
        };
        crate::layer::with_recipe_style(
            control,
            |r: &PaginationTheme| r.item_recipe(),
            &self.variants,
            state,
        )
        .children(body)
        .into_view()
    }

    /// What assistive technology calls `cell`.
    fn name(&self, cell: PageItem) -> Value<String> {
        match cell {
            PageItem::First => message("pagination.first", "First page"),
            PageItem::Previous => message("pagination.previous", "Previous page"),
            PageItem::Next => message("pagination.next", "Next page"),
            PageItem::Last => message("pagination.last", "Last page"),
            PageItem::Page(n) => (self.format)(n + 1).into_value(),
            PageItem::Ellipsis => message("pagination.more", "More pages"),
        }
    }

    /// What `cell` shows: an arrow and its word, or the page number.
    fn body(&self, cell: PageItem, state: impl Fn() -> PaginationItemState + 'static) -> View {
        let is_rtl = use_direction() == ReadingDirection::Rtl;
        let arrow = |ltr: &'static str, rtl: &'static str| {
            crate::layer::with_recipe_style(
                icon(if is_rtl { rtl } else { ltr }),
                |r: &PaginationTheme| r.arrow_recipe(),
                &self.variants,
                state,
            )
        };
        match cell {
            PageItem::First => arrow("chevrons-left", "chevrons-right").into_view(),
            PageItem::Previous => (
                arrow("chevron-left", "chevron-right"),
                text(message("pagination.back", "Previous")),
            )
                .into_view(),
            PageItem::Next => (
                text(message("pagination.forward", "Next")),
                arrow("chevron-right", "chevron-left"),
            )
                .into_view(),
            PageItem::Last => arrow("chevrons-right", "chevrons-left").into_view(),
            PageItem::Page(_) if self.mode == PaginationMode::Dots => text("•").into_view(),
            PageItem::Page(n) => text((self.format)(n + 1)).into_view(),
            PageItem::Ellipsis => arrow("ellipsis", "ellipsis").into_view(),
        }
    }
}

/// `control` as `dot` of its row: the row is one tab stop, on the current
/// page, and the arrow keys move the page and the focus around it.
fn dot_control(
    control: crate::Button,
    dot: Dot,
    page: Signal<usize>,
    selected: Value<bool>,
    disabled: Value<bool>,
) -> crate::Button {
    let direction = use_direction();
    control
        .node_ref(dot.row[dot.index])
        .focusable(move || selected.get() && !disabled.get())
        .on_key(move |event| {
            if disabled.get_untracked() {
                return Handled::No;
            }
            let forward = match event.key() {
                Key::ArrowLeft => direction == ReadingDirection::Rtl,
                Key::ArrowRight => direction != ReadingDirection::Rtl,
                _ => return Handled::No,
            };
            let count = dot.row.len();
            page.set(if forward {
                (dot.index + 1) % count
            } else {
                dot.index.checked_sub(1).unwrap_or(count - 1)
            });
            focus_dot(&dot.row, page);
            Handled::Yes
        })
}

/// Moves the focus to the dot of the page the binding ended up on.
fn focus_dot(row: &[NodeRef], page: Signal<usize>) {
    let at = page.get_untracked().min(row.len().saturating_sub(1));
    if let Some(dot) = row.get(at) {
        dot.focus();
    }
}

fn size_selector(sizes: PageSizes, page: Signal<usize>) -> View {
    let PageSizes {
        chosen: size,
        options,
    } = sizes;
    crate::select(
        move || {
            let sizes = options.get().into_iter().filter(|size| *size > 0);
            sizes
                .map(|size| ListItem::new(size, size.to_string()))
                .collect::<Vec<_>>()
        },
        binding(
            move || Some(size.get()),
            move |next| {
                if let Some(next) = next {
                    size.set(next);
                    page.set(0);
                }
            },
        ),
    )
    .label(message("pagination.sizes", "Items per page"))
    .into_view()
}

fn render_summary(
    slot: Option<Rc<dyn Fn(Value<PaginationSummary>) -> View>>,
    mode: PaginationMode,
    facts: Value<PaginationSummary>,
    variants: &Variants,
) -> Option<View> {
    let content = match slot {
        Some(slot) => slot(facts),
        None if mode == PaginationMode::Compact => {
            text(move || facts.with(|facts| format!("{} / {}", facts.page + 1, facts.count)))
                .into_view()
        }
        None => return None,
    };
    Some(wrapped(content, variants, facts, |r| r.summary_recipe()).into_view())
}

/// `content` in a box with one of the recipes that know the position.
fn wrapped(
    content: impl IntoView,
    variants: &Variants,
    facts: Value<PaginationSummary>,
    recipe: fn(&PaginationTheme) -> &crate::recipe::Recipe<PaginationSummary>,
) -> Node {
    crate::layer::with_recipe_style(node().child(content), recipe, variants, move || facts.get())
}
