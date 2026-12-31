//! Role: The code block component: its header, viewport, collapse and footer.

use crate::code_block::highlighter::Highlighter;
use crate::code_block::lines::{LineParts, Marks, line_parts};
use crate::code_block::look::{CodeBlockState, CodeBlockTheme, CodeCollapse, CodeViewportState};
use crate::disclosure::motion::content_motion;
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::{ButtonVariant, ControlSize, provide_control_size};
use kivact_core::custom::{Caller, EditLineLayout, Part, TextEditing, part};
use kivact_core::geometry::{Edges, Size};
use kivact_core::i18n::message;
use kivact_core::motion::{Easing, Transition};
use kivact_core::state::{Callback, IntoValue, Signal, Value, binding, memo, signal};
use kivact_core::style::{Length, TransitionProp, style};
use kivact_core::view::{
    Children, Element, IntoView, Node, NodeRef, Role, ScrollAxes, Variants, View, icon, node,
    node_ref, scroll, scroll_overflow, show, text, use_direction,
};
use kivact_interaction::{DisclosureApi, use_disclosure};
use kivact_macros::component;

/// Display `code` in a native text box the reader can select and copy from.
///
/// The header shows `title` (which also names the block) with its `icon`, a
/// `language` label and the `actions`: extra small ghost buttons by default,
/// followed by a [`copy_button`](crate::copy_button()) for the whole code while
/// `copy_button` is true. Without a title, an icon or a language there is no
/// header, and the actions appear over the code while the pointer or the focus
/// is inside the block. `on_copy` observes that button. `footer` goes below the
/// code.
///
/// `highlight` colors the code, with `syntax_highlighter(rust_tokens)` or a
/// [`highlighter`](crate::highlighter()) of your own.
/// `line_numbers` numbers the lines from `start_line`. `highlight_lines`,
/// `added_lines` and `removed_lines` mark lines, always counted from one;
/// [`diff_lines`](crate::diff_lines) reads them from a diff.
///
/// `wrap` wraps long lines, and `max_height` scrolls the code beyond a height.
/// `collapsible` lets the reader collapse code of `collapsible_threshold` lines
/// or more: to the header, or with `collapsed_height` to that many px with a
/// "Show more" button below. `open` is the state, true by default.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::code_block;
///
/// fn install() -> impl IntoView {
///     code_block("cargo add kivact").title("Terminal").icon(icon("terminal"))
/// }
/// ```
#[component]
pub fn code_block(
    code: Value<String>,
    title: Option<Value<String>>,
    icon: Option<View>,
    language: Option<Value<String>>,
    actions: Option<Children>,
    #[prop(default = true)] copy_button: bool,
    on_copy: Option<Callback<()>>,
    footer: Option<View>,
    highlight: Option<Highlighter>,
    #[prop(default = false)] line_numbers: Value<bool>,
    #[prop(default = 1u32)] start_line: Value<u32>,
    #[prop(default = Vec::<u32>::new())] highlight_lines: Value<Vec<u32>>,
    #[prop(default = Vec::<u32>::new())] added_lines: Value<Vec<u32>>,
    #[prop(default = Vec::<u32>::new())] removed_lines: Value<Vec<u32>>,
    #[prop(default = false)] wrap: Value<bool>,
    max_height: Option<Value<Length>>,
    #[prop(default = false)] collapsible: bool,
    #[prop(default = 10usize)] collapsible_threshold: Value<usize>,
    collapsed_height: Option<f64>,
    open: Option<Signal<bool>>,
    #[caller] caller: Caller,
) -> impl Element {
    let (root, editor, viewport, lines) = (node_ref(), node_ref(), node_ref(), node_ref());
    let collapse = Collapse::new(
        collapsible,
        collapsed_height,
        code,
        collapsible_threshold,
        open,
    );
    let has_header =
        title.is_some() || icon.is_some() || language.is_some() || collapse.is_in_header();
    let has_actions = copy_button || actions.is_some();
    let has_footer = footer.is_some();
    let (hovered, focused) = (root.hovered(), root.focus_within());
    let focus_visible = editor.focus_visible();
    let (scrolled, rect, content) = (scroll_overflow(viewport), viewport.rect(), editor.rect());
    let hidden = memo(move || {
        let mut hidden = scrolled.get();
        // Code cut at the collapsed height does not scroll down, so the scroller
        // does not report it.
        if let (CodeCollapse::Collapsed, Some(view), Some(code)) =
            (collapse.state(), rect.get(), content.get())
        {
            hidden.bottom = (code.bottom() - view.bottom()).max(0.0);
        }
        hidden
    });
    let direction = use_direction();
    let state = memo(move || CodeBlockState {
        direction,
        numbered: line_numbers.get(),
        wrapped: wrap.get(),
        collapse: collapse.state(),
        has_header,
        has_footer: has_footer || collapse.is_in_footer(),
        floating_actions: has_actions && !has_header,
        engaged: hovered.get() || focused.get(),
        focus_visible: focus_visible.get(),
    });
    let overflow = memo(move || Overflow {
        hidden: hidden.get(),
        size: rect.get().map_or(Size::default(), |rect| Size {
            width: rect.width,
            height: rect.height,
        }),
    });
    let frame = Frame {
        name: title.unwrap_or_else(|| message("code_block.label", "Code")),
        state,
        variants: caller.variants(),
        collapse,
        disclosure: use_disclosure(collapse.open),
    };
    let actions = has_actions.then(|| {
        let copy = copy_button.then(|| {
            let copy = crate::copy_button(code);
            match on_copy {
                Some(on_copy) => copy.on_copy(on_copy),
                None => copy,
            }
        });
        frame.actions(actions, copy.into_view())
    });
    let (header, floating) = if has_header {
        (Some(frame.header(icon, language, actions)), None)
    } else {
        (None, actions)
    };
    let source = Source {
        code,
        highlight,
        start_line,
        marks: Marks {
            highlighted: highlight_lines,
            added: added_lines,
            removed: removed_lines,
        },
        max_height,
        editor,
        lines,
        viewport,
        overflow,
    };
    let footer = (has_footer || collapse.is_toggle_below()).then(|| frame.footer(footer, viewport));
    with_base_recipe_style(
        node().node_ref(root),
        |r: &CodeBlockTheme| r.root_recipe(),
        &frame.variants,
        move || state.get(),
    )
    .child((header, frame.body(source), footer, floating))
}

/// How a block collapses: whether it can, to what, and whether it is.
#[derive(Clone, Copy)]
struct Collapse {
    /// The caller made the block collapsible.
    enabled: bool,
    /// The height a collapsed block keeps, or none to keep only the header.
    height: Option<f64>,
    /// The code is long enough to collapse.
    can: Value<bool>,
    /// Whether all the code shows: always while the block cannot collapse.
    open: Signal<bool>,
}

impl Collapse {
    #[track_caller]
    fn new(
        enabled: bool,
        height: Option<f64>,
        code: Value<String>,
        threshold: Value<usize>,
        open: Option<Signal<bool>>,
    ) -> Self {
        let opened = open.unwrap_or_else(|| signal(true));
        let can =
            memo(move || enabled && code.with(|code| code.split('\n').count()) >= threshold.get());
        let open = binding(
            move || !can.get() || opened.get(),
            move |open| opened.set(open),
        );
        Self {
            enabled,
            height,
            can,
            open,
        }
    }

    fn state(self) -> CodeCollapse {
        match (self.can.get(), self.open.get()) {
            (false, _) => CodeCollapse::Fixed,
            (true, true) => CodeCollapse::Expanded,
            (true, false) => CodeCollapse::Collapsed,
        }
    }

    /// The title is the toggle.
    fn is_in_header(self) -> bool {
        self.enabled && self.height.is_none()
    }

    /// A "Show more" button below the code is the toggle.
    fn is_toggle_below(self) -> bool {
        self.enabled && self.height.is_some()
    }

    /// That button shows.
    fn is_in_footer(self) -> bool {
        self.is_toggle_below() && self.can.get()
    }
}

/// What every part of the block needs: its name, facts and variants.
struct Frame {
    name: Value<String>,
    state: Value<CodeBlockState>,
    variants: Variants,
    collapse: Collapse,
    /// The behavior of a title that collapses the block.
    disclosure: DisclosureApi,
}

impl Frame {
    fn header(
        &self,
        icon: Option<View>,
        language: Option<Value<String>>,
        actions: Option<View>,
    ) -> View {
        let (name, state, collapse) = (self.name, self.state, self.collapse);
        let label = text(name).style(style().single_line().min_width(0));
        let icon = icon.map(|icon| {
            with_recipe_style(
                node().child(icon),
                |r: &CodeBlockTheme| r.icon_recipe(),
                &self.variants,
                move || state.get(),
            )
        });
        let title = node().child((icon, label));
        let title = if collapse.is_in_header() {
            title
                .part(self.disclosure.trigger())
                .name(name)
                .disabled(move || !collapse.can.get())
        } else {
            title
        };
        let title = with_recipe_style(
            title,
            |r: &CodeBlockTheme| r.title_recipe(),
            &self.variants,
            move || state.get(),
        );
        let language = language.map(|language| {
            with_recipe_style(
                text(language),
                |r: &CodeBlockTheme| r.language_recipe(),
                &self.variants,
                move || state.get(),
            )
        });
        with_recipe_style(
            node().child((title, language, actions)),
            |r: &CodeBlockTheme| r.header_recipe(),
            &self.variants,
            move || state.get(),
        )
        .into_view()
    }

    fn actions(&self, actions: Option<Children>, copy: View) -> View {
        let state = self.state;
        let views = provide_control_size(ControlSize::ExtraSmall, move || {
            let mut views = actions.map(Children::into_views).unwrap_or_default();
            views.push(copy);
            views
        });
        with_recipe_style(
            node().child(views),
            |r: &CodeBlockTheme| r.actions_recipe(),
            &self.variants,
            move || state.get(),
        )
        .into_view()
    }

    /// The caller's footer and the "Show more" button, which controls `viewport`.
    fn footer(&self, footer: Option<View>, viewport: NodeRef) -> Node {
        let (state, collapse) = (self.state, self.collapse);
        let toggle = collapse.is_toggle_below().then(|| {
            let open = collapse.open;
            let more = message("code_block.show_more", "Show more");
            let less = message("code_block.show_less", "Show less");
            let label = move || if open.get() { less.get() } else { more.get() };
            let chevron = icon("chevron-down").style(move || {
                let turned = if open.get() { 180.0 } else { 0.0 };
                style().rotate(turned).transition(
                    TransitionProp::Transform,
                    Transition::tween(150.0, Easing::EaseInOut),
                )
            });
            crate::button(label)
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::ExtraSmall)
                .icon(chevron)
                .hidden(move || !collapse.can.get())
                .on_press(move || open.update(|open| *open = !*open))
                .with_node(move |node| node.expanded(open).controls(viewport))
        });
        with_recipe_style(
            node()
                .child((footer, toggle))
                .hidden(move || !state.get().has_footer),
            |r: &CodeBlockTheme| r.footer_recipe(),
            &self.variants,
            move || state.get(),
        )
    }

    /// The code: always mounted, or, when it collapses to the header, only
    /// while open.
    fn body(&self, source: Source) -> View {
        let (name, state, collapse) = (self.name, self.state, self.collapse);
        let variants = self.variants.clone();
        if !collapse.is_in_header() {
            let keep = collapse.height;
            return source.viewport(name, state, &variants, move || {
                keep.filter(|_| state.get().collapse == CodeCollapse::Collapsed)
            });
        }
        // Folding code always moves, also where the theme's sections do not.
        let motion = content_motion(Some(true.into_value()));
        let disclosure = self.disclosure;
        show(disclosure.is_open(), move || {
            node()
                .part(disclosure.content())
                .role(Role::Group)
                .name(name)
                .child(source.viewport(name, state, &variants, || None))
                .style(motion.clone())
        })
        .into_view()
    }
}

/// The code and what is drawn with it.
struct Source {
    code: Value<String>,
    highlight: Option<Highlighter>,
    start_line: Value<u32>,
    marks: Marks,
    max_height: Option<Value<Length>>,
    editor: NodeRef,
    /// The box around the numbers and the editor.
    lines: NodeRef,
    viewport: NodeRef,
    overflow: Value<Overflow>,
}

/// What a scroll step changes; only the viewport follows it.
#[derive(Clone, Copy, PartialEq)]
struct Overflow {
    /// The code hidden past each edge of the viewport.
    hidden: Edges<f64>,
    size: Size,
}

impl Source {
    /// The scroller around the code. While `collapsed` gives a height, the code
    /// is cut there instead of scrolling down.
    fn viewport(
        &self,
        name: Value<String>,
        state: Value<CodeBlockState>,
        variants: &Variants,
        collapsed: impl Fn() -> Option<f64> + Copy + 'static,
    ) -> View {
        let LineParts { bands, gutter } = line_parts(
            self.editor,
            self.lines,
            self.code,
            self.start_line,
            self.marks,
            variants,
            state,
        );
        let lines = with_recipe_style(
            node()
                .node_ref(self.lines)
                .child((bands, gutter, self.editor(name, state, variants))),
            |r: &CodeBlockTheme| r.lines_recipe(),
            variants,
            move || state.get(),
        );
        let (max_height, overflow) = (self.max_height, self.overflow);
        with_recipe_style(
            scroll(lines).node_ref(self.viewport).axes(move || {
                if collapsed().is_some() {
                    ScrollAxes::Horizontal
                } else {
                    ScrollAxes::Both
                }
            }),
            |r: &CodeBlockTheme| r.viewport_recipe(),
            variants,
            move || {
                let Overflow { hidden, size } = overflow.get();
                CodeViewportState {
                    block: state.get(),
                    hidden,
                    size,
                }
            },
        )
        .style(move || match (collapsed(), max_height) {
            (Some(height), _) => style().max_height(height),
            (None, Some(height)) => style().max_height(height.get()),
            (None, None) => style(),
        })
        .into_view()
    }

    fn editor(
        &self,
        name: Value<String>,
        state: Value<CodeBlockState>,
        variants: &Variants,
    ) -> Node {
        let editing = TextEditing::new(self.code)
            .multiline()
            .read_only(true)
            .behavior(crate::code_block::editing::code_keys);
        let editing = match &self.highlight {
            Some(highlight) => highlight.apply(editing, self.code),
            None => editing,
        };
        let editing = editing.line_layout(move || EditLineLayout {
            wrap: state.get().wrapped,
            rows: Some((1, usize::MAX)),
        });
        let editor = Part::new(part(|input| input).state(), move |node| {
            node.role(Role::TextBox)
                .focusable(true)
                .name(name)
                .text_editing(editing)
        });
        with_recipe_style(
            node().part(editor).node_ref(self.editor),
            |r: &CodeBlockTheme| r.code_recipe(),
            variants,
            move || state.get(),
        )
    }
}
