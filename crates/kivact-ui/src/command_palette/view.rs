//! Role: The command palette builder, its search field and its command rows.

use crate::command_palette::look::{CommandPaletteTheme, CommandPanelState};
use crate::control_scope::outside_groups;
use crate::layer::with_recipe_style;
use crate::row_group::row_group;
use kivact_core::custom::{Part, PartState, part};
use kivact_core::i18n::message;
use kivact_core::state::{IntoText, IntoValue, ItemKey, Signal, Value, memo};
use kivact_core::style::{Icon, style, use_theme};
use kivact_core::view::{
    Element, HandlerResult, IntoView, IntoViewFn, KeyEvent, Node, Placement, Variants, View,
    ViewFn, column, dynamic, for_each, icon, node, node_ref, overlay, row, scroll, show, text,
};
use kivact_interaction::{
    Command, CommandListApi, CommandPaletteApi, use_command_list, use_command_palette,
    use_text_edit,
};
use std::rc::Rc;

type Filter<K> = Rc<dyn Fn(&str, &Command<K>) -> bool>;

// xtask-allow(state): independent: options of a builder, each written by its own modifier before the list is mounted
/// A searchable list of commands. Built by [`command_palette`]; its modifiers
/// go to its panel.
pub struct CommandPalette<K: ItemKey> {
    commands: Value<Vec<Command<K>>>,
    open: Option<Signal<bool>>,
    run: Rc<dyn Fn(K) -> kivact_core::Result<()>>,
    filter: Option<Filter<K>>,
    close_on: Option<fn(&KeyEvent) -> bool>,
    title: Option<Value<String>>,
    closable: Value<bool>,
    placeholder: Value<String>,
    empty: Value<String>,
    footer: Option<ViewFn>,
    root: Node,
}

/// A search field over `commands`, which narrow as the user types.
///
/// It is a part of the page, or with [`open`](CommandPalette::open) a modal
/// dialog over it. The commands are grouped by their
/// [`group`](Command::with_group). The arrow keys move the active row while
/// the focus stays in the field, and Enter or a click runs it. A row shows
/// the command's [`icon`](Command::with_icon), its label, its
/// [`hint`](Command::with_hint) and a check mark while it is
/// [`checked`](Command::checked).
///
/// Running a command closes the dialog (a failing one is reported and leaves
/// it open), and so does Escape. The key that opens it (Ctrl K, say) is the
/// application's to bind; hand the same key to
/// [`close_on`](CommandPalette::close_on) so that it closes the dialog too.
///
/// The search field is named by the message `palette.search` ("Search
/// commands"), the list and the dialog by `palette.label` ("Command
/// palette").
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::interaction::Command;
/// use kivact::ui::command_palette;
///
/// fn palette(open: Signal<bool>, dark: Signal<bool>) -> impl IntoView {
///     let commands = vec![
///         Command::new("theme", "Toggle theme").with_group("Actions").with_hint("Ctrl T").with_icon("moon"),
///         Command::new("quit", "Quit"),
///     ];
///     command_palette(commands)
///         .open(open)
///         .on_activate(move |key| {
///             if key == "theme" {
///                 dark.update(|dark| *dark = !*dark);
///             }
///         })
///         .close_on(|key| key.modifiers().ctrl && key.key() == Key::Char('k'))
/// }
/// ```
#[track_caller]
pub fn command_palette<K: ItemKey>(commands: impl IntoValue<Vec<Command<K>>>) -> CommandPalette<K> {
    CommandPalette {
        commands: commands.into_value(),
        open: None,
        run: Rc::new(|_| Ok(())),
        filter: None,
        close_on: None,
        title: None,
        closable: false.into_value(),
        placeholder: message("palette.placeholder", "Type a command or search...").into_value(),
        empty: message("palette.empty", "No results found.").into_value(),
        footer: None,
        root: node(),
    }
}

impl<K: ItemKey> CommandPalette<K> {
    /// Show it in a modal dialog while this is true, instead of in the page.
    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.open = Some(open);
        self
    }

    /// Run a handler when a command is activated.
    pub fn on_activate<R: HandlerResult>(mut self, run: impl Fn(K) -> R + 'static) -> Self {
        self.run = Rc::new(move |key| run(key).into_outcome().map(|_| ()));
        self
    }

    /// Choose which commands the query shows. It receives the query as
    /// typed and a command, and reads the command's reactive texts with
    /// `get()`. The default is
    /// [`filter_commands`](kivact_interaction::filter_commands): the query is
    /// part of the label, the group, the hint or a keyword.
    pub fn filter(mut self, filter: impl Fn(&str, &Command<K>) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(filter));
        self
    }

    /// Close the dialog on a key that `matches`, the way Escape does: a
    /// modal keeps the keys to itself, so the shortcut that opens the
    /// palette is given here to toggle it. The function sees every key
    /// pressed in the field. A list in the page has no dialog to close.
    pub fn close_on(mut self, matches: fn(&KeyEvent) -> bool) -> Self {
        self.close_on = Some(matches);
        self
    }

    /// The name of the dialog for assistive technology. The default is the
    /// message `palette.label`, "Command palette". It is not drawn, and a
    /// palette in the page does not use it. `.description(..)` says what the
    /// dialog is for.
    #[track_caller]
    pub fn title(mut self, title: impl IntoText) -> Self {
        self.title = Some(title.into_text_value());
        self
    }

    /// Whether the dialog has a close button at the end of its search row
    /// (default false: Escape and a press outside close it). A palette in the
    /// page has none.
    #[track_caller]
    pub fn closable(mut self, closable: impl IntoValue<bool>) -> Self {
        self.closable = closable.into_value();
        self
    }

    /// The text shown in the empty search field. The default is the message
    /// `palette.placeholder`, "Type a command or search...".
    #[track_caller]
    pub fn placeholder(mut self, text: impl IntoText) -> Self {
        self.placeholder = text.into_text_value();
        self
    }

    /// The text shown when no command matches. The default is the message
    /// `palette.empty`, "No results found.".
    #[track_caller]
    pub fn empty_text(mut self, text: impl IntoText) -> Self {
        self.empty = text.into_text_value();
        self
    }

    /// A line under the list, such as the keys that move, run and close. A
    /// dialog builds it each time it opens.
    pub fn footer<V: IntoView>(mut self, footer: impl IntoViewFn<V>) -> Self {
        self.footer = Some(footer.into_view_fn());
        self
    }
}

impl<K: ItemKey> Element for CommandPalette<K> {
    fn node_mut(&mut self) -> &mut Node {
        &mut self.root
    }
}

impl<K: ItemKey> IntoView for CommandPalette<K> {
    fn into_view(self) -> View {
        let palette = self.open.map(|open| {
            let palette = use_command_palette(self.commands, open);
            match self.close_on {
                Some(matches) => palette.close_on(matches),
                None => palette,
            }
        });
        let list = match palette {
            Some(palette) => *palette,
            None => use_command_list(self.commands),
        };
        let run = self.run;
        let mut list = list.on_activate(move |key| run(key));
        if let Some(filter) = self.filter {
            list = list.filter(move |query, command| filter(query, command));
        }
        let panel = Panel {
            list,
            palette,
            closable: self.closable,
            placeholder: self.placeholder,
            empty: self.empty,
            footer: self.footer,
            variants: self.root.authored().variants(),
        };
        let root = self.root;
        let Some(palette) = palette else {
            return panel.view().absorb(root).into_view();
        };
        let (title, description) = (self.title, root.authored().description());
        let modifiers = root.reusable_modifiers();
        show(palette.is_open(), move || {
            let content = palette.content();
            let scrim = with_recipe_style(
                node(),
                |r: &CommandPaletteTheme| r.scrim_recipe(),
                &panel.variants,
                PartState::default,
            );
            let surface = panel.view().absorb(modifiers());
            let layer = overlay(node_ref(), Placement::Center, surface).with_node(|node| {
                let node = node.part(content);
                let node = match title {
                    Some(title) => node.name(title),
                    None => node,
                };
                match description {
                    Some(description) => node.description(description),
                    None => node,
                }
            });
            (scrim, layer)
        })
        .into_view()
    }
}

/// What builds the panel: once in the page, or on each opening of the dialog.
struct Panel<K: ItemKey> {
    list: CommandListApi<K>,
    /// The dialog around the list; `None` for a part of the page.
    palette: Option<CommandPaletteApi<K>>,
    closable: Value<bool>,
    placeholder: Value<String>,
    empty: Value<String>,
    footer: Option<ViewFn>,
    variants: Variants,
}

impl<K: ItemKey> Panel<K> {
    fn view(&self) -> Node {
        let (commands, variants) = (self.list, &self.variants);
        let plain = PartState::default;
        let list = with_recipe_style(
            scroll(column(command_groups(commands, variants)).part(commands.list())),
            |r: &CommandPaletteTheme| r.list_recipe(),
            variants,
            plain,
        );
        let empty = self.empty;
        let nothing = show(move || commands.visible().with(Vec::is_empty), {
            let variants = variants.clone();
            move || {
                with_recipe_style(
                    text(empty),
                    |r: &CommandPaletteTheme| r.empty_recipe(),
                    &variants,
                    plain,
                )
            }
        });
        let footer = self.footer.as_ref().map(|footer| {
            with_recipe_style(
                row(outside_groups(footer)),
                |r: &CommandPaletteTheme| r.footer_recipe(),
                variants,
                plain,
            )
        });
        let (input, close) = match self.palette {
            Some(palette) => (
                palette.input(),
                Some(close_button(palette, self.closable, variants)),
            ),
            None => (commands.input(), None),
        };
        let search = search_field(commands.query(), input, self.placeholder, close, variants);
        let inline = self.palette.is_none();
        let part = part(move |input| CommandPanelState { input, inline });
        let state = part.state();
        with_recipe_style(
            column((search, list, nothing, footer)).part(part),
            |r: &CommandPaletteTheme| r.panel_recipe(),
            variants,
            move || state.get(),
        )
    }
}

/// One command's row: its icon, its label, its hint and its check mark.
fn row_view<K: ItemKey>(
    list: CommandListApi<K>,
    key: K,
    command: Value<Command<K>>,
    variants: &Variants,
) -> View {
    let part = list.item(key);
    let state = part.state();
    let active = memo(move || state.get().active);
    let mark = dynamic(move || command.with(|command| command.icon().cloned()), {
        let variants = variants.clone();
        move |icon_of: Option<Icon>| {
            icon_of.map(|icon_of| {
                with_recipe_style(
                    icon(icon_of),
                    |r: &CommandPaletteTheme| r.icon_recipe(),
                    &variants,
                    move || state.get(),
                )
            })
        }
    });
    let label = text(move || command.with(|command| command.label()))
        .style(style().flex_grow(1).min_width(0));
    let hint = dynamic(move || command.with(|command| command.hint()), {
        let variants = variants.clone();
        move |hint: Option<String>| {
            hint.map(|hint| {
                with_recipe_style(
                    text(hint),
                    |r: &CommandPaletteTheme| r.hint_recipe(),
                    &variants,
                    move || state.get(),
                )
            })
        }
    });
    let checked = memo(move || command.with(Command::is_checked));
    let check = show(move || checked.get() == Some(true), {
        let variants = variants.clone();
        move || {
            with_recipe_style(
                icon("check"),
                |r: &CommandPaletteTheme| r.icon_recipe(),
                &variants,
                move || state.get(),
            )
        }
    });
    let row = node().part(part).selected(active);
    let row = match checked.get_untracked() {
        Some(_) => row.checked(move || checked.get() == Some(true)),
        None => row,
    };
    with_recipe_style(
        row,
        |r: &CommandPaletteTheme| r.row_recipe(),
        variants,
        move || state.get(),
    )
    .child((mark, label, hint, check))
    .into_view()
}

/// Render the current visible command groups using the shared list parts.
fn command_groups<K: ItemKey>(list: CommandListApi<K>, variants: &Variants) -> impl IntoView {
    let plain = PartState::default;
    for_each(
        list.visible(),
        |group| (group.index, group.heading.is_some()),
        {
            let variants = variants.clone();
            move |group| {
                let index = group.with_untracked(|group| group.index);
                let heading = group.with_untracked(|group| group.heading.clone());
                let commands = memo(move || group.with(|group| group.commands.clone()));
                let rows = for_each(commands, |command| command.key().clone(), {
                    let variants = variants.clone();
                    move |command| {
                        let key = command.with_untracked(|command| command.key().clone());
                        row_view(list, key, command, &variants)
                    }
                });
                let line = (index > 0).then(|| {
                    with_recipe_style(
                        node(),
                        |r: &CommandPaletteTheme| r.separator_recipe(),
                        &variants,
                        plain,
                    )
                });
                let heading = heading.map(|heading| {
                    let heading = with_recipe_style(
                        text(move || heading.get()),
                        |r: &CommandPaletteTheme| r.group_recipe(),
                        &variants,
                        plain,
                    );
                    (column(()).part(list.group(index)), heading)
                });
                row_group(line, heading, rows)
            }
        },
    )
}

/// The button that closes the dialog, while the caller asks for one.
fn close_button<K: ItemKey>(
    palette: CommandPaletteApi<K>,
    closable: Value<bool>,
    variants: &Variants,
) -> View {
    let variants = variants.clone();
    show(closable, move || {
        let part = palette.close_trigger();
        let state = part.state();
        with_recipe_style(
            node()
                .part(part)
                .name(message("dialog.close", "Close"))
                .child(icon("x")),
            |r: &CommandPaletteTheme| r.close_recipe(),
            &variants,
            move || state.get().input,
        )
    })
    .into_view()
}

/// Render the query editor, the optional themed search icon and the close button.
fn search_field(
    query: Signal<String>,
    input: Part<PartState>,
    placeholder: Value<String>,
    close: Option<View>,
    variants: &Variants,
) -> impl IntoView {
    let plain = PartState::default;
    let field = with_recipe_style(
        node()
            .part(use_text_edit(query).placeholder(placeholder).control())
            .part(input),
        |r: &CommandPaletteTheme| r.field_recipe(),
        variants,
        plain,
    );
    // The magnifier is drawn while the theme has an image for it.
    let mark = use_theme().get().icons().get("search").map(|_| {
        with_recipe_style(
            icon(Icon::named("search")),
            |r: &CommandPaletteTheme| r.search_icon_recipe(),
            variants,
            plain,
        )
    });
    with_recipe_style(
        row((mark, field, close)),
        |r: &CommandPaletteTheme| r.search_recipe(),
        variants,
        plain,
    )
}
