//! Role: The select drawn like a browser's native one.

use crate::variants::SelectVariant;
use kivact::component;
use kivact::interaction::{IntoSelection, ListItem};
use kivact::state::{Signal, Value};
use kivact::ui::{ControlSize, select};
use kivact::view::{Element, Placement};

/// A select drawn like the browser's native select: as wide as its widest
/// option, with the list under it.
///
/// It is [`select`] with [`SelectVariant::Native`]: the same props name it
/// (`label`, or a `field` around it), size it and group its options
/// ([`ListItem::with_group`]). `placeholder` is shown while nothing is chosen;
/// with `clearable` it is also the first option, which takes the choice back.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn fruit() -> impl IntoView {
///     let choice = signal(None::<&'static str>);
///     basic::native_select(
///         vec![ListItem::new("apple", "Apple"), ListItem::new("pear", "Pear")],
///         choice,
///     )
///     .label("Fruit")
///     .placeholder("Select fruit")
/// }
/// ```
#[component]
pub fn native_select<K: kivact::state::ItemKey, S: IntoSelection<K>>(
    items: Value<Vec<ListItem<K>>>,
    selected: S,
    label: Option<Value<String>>,
    placeholder: Option<Value<String>>,
    #[prop(default = false)] clearable: bool,
    size: Option<Value<ControlSize>>,
    #[prop(default = false)] separators: bool,
    open: Option<Signal<bool>>,
) -> impl Element {
    let mut control = select(items, selected)
        .clearable(clearable)
        .separators(separators)
        .keep_width(true)
        .placement(Placement::Below)
        .variant(SelectVariant::Native);
    if let Some(label) = label {
        control = control.label(label);
    }
    if let Some(placeholder) = placeholder {
        control = control.placeholder(placeholder);
    }
    if let Some(size) = size {
        control = control.size(size);
    }
    if let Some(open) = open {
        control = control.open(open);
    }
    control
}
