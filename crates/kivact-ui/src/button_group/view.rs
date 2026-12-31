//! Role: The button group component: buttons joined as one control.

use crate::button_group::look::ButtonGroupMemberKind;
use crate::button_group::look::{ButtonGroupMemberState, ButtonGroupState, ButtonGroupTheme};
use crate::control_scope::{ControlScope, control_scope, provide_control_scope};
use crate::control_size::{ControlSize, default_control_size, provide_group_control_size};
use crate::layer::with_base_recipe_style;
use crate::presence::Presence;
use crate::recipe::Look;
use kivact_core::custom::{Caller, scope};
use kivact_core::state::{IntoValue, Value, memo};
use kivact_core::style::{style, use_theme};
use kivact_core::view::{
    Children, Element, Node, Orientation, ReadingDirection, Role, Variants, View, node, row, text,
    use_direction,
};
use kivact_macros::component;
use std::rc::Rc;

/// Join controls under an accessible name. Arrows along the axis move focus;
/// Home and End reach the first and last eligible controls. Non-control text
/// and separators do not participate in the keyboard sequence.
///
/// The controls touch and share their edges. Groups inside a group are spaced
/// instead: `button_group("Tools", (button_group(..), button_group(..)))`.
#[component]
pub fn button_group(
    label: Value<String>,
    children: Children,
    orientation: Option<Value<Orientation>>,
    size: Option<Value<ControlSize>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let orientation = orientation.unwrap_or_else(|| Orientation::Horizontal.into_value());
    let size = size.unwrap_or_else(default_control_size);
    let direction = use_direction();
    // A group inside a group makes the outer one space its children.
    if let ControlScope::ButtonGroup { groups, .. } = control_scope() {
        groups.join();
    }
    let groups = Presence::new();
    let layout = memo(move || ButtonGroupState {
        orientation: orientation.get(),
        size: size.get(),
        rtl: direction == ReadingDirection::Rtl,
        nested: groups.any(),
    });
    let children = provide_group_control_size(size, move || {
        let children = children.into_views();
        let count = children.len();
        let place = move |(index, child)| {
            let member = memo(move || ButtonGroupMemberState {
                layout: layout.get(),
                first: index == 0,
                last: index + 1 == count,
                kind: ButtonGroupMemberKind::Plain,
            });
            provide_control_scope(ControlScope::ButtonGroup { member, groups }, move || child)
        };
        children
            .into_iter()
            .enumerate()
            .map(place)
            .collect::<Vec<_>>()
    });
    with_base_recipe_style(
        node()
            .role(Role::Group)
            .name(label)
            .orientation(orientation)
            .roving_focus(orientation),
        |r: &ButtonGroupTheme| r.root_recipe(),
        &variants,
        move || layout.get(),
    )
    .child(children)
}

/// `control` with the corners and the shared edge its button group gives it,
/// over its own recipe; unchanged outside a button group.
pub(crate) fn joined<N: Element>(
    control: N,
    variants: &Variants,
    kind: ButtonGroupMemberKind,
) -> N {
    let variants = variants.clone();
    let name = ButtonGroupTheme::default().control_recipe().name();
    control.recipe_style(Rc::new(move || name), move || {
        // Read here: a control may be built before the group places it.
        let ControlScope::ButtonGroup { member, .. } = control_scope() else {
            return style();
        };
        let state = ButtonGroupMemberState {
            kind,
            ..member.get()
        };
        let theme = use_theme().get();
        theme
            .ext::<ButtonGroupTheme>()
            .control_recipe()
            .style(&theme, &Look::of(state, variants.clone()))
    })
}

/// The parts of a control that has several frames in a row. Together they take
/// the place of the control in the button group around it: only the outer
/// parts are at its ends, and nothing parts them.
pub(crate) fn joined_row(parts: Vec<View>) -> Node {
    let count = parts.len();
    let place = move |(index, part): (usize, View)| {
        // Asked at mount: a control may be built before the group places it.
        scope(move || {
            let shared = match control_scope() {
                ControlScope::ButtonGroup { member, groups } => ControlScope::ButtonGroup {
                    member: memo(move || {
                        let own = member.get();
                        let stacked = own.layout.orientation == Orientation::Vertical;
                        ButtonGroupMemberState {
                            first: own.first && (stacked || index == 0),
                            last: own.last && (stacked || index + 1 == count),
                            ..own
                        }
                    }),
                    groups,
                },
                other => other,
            };
            provide_control_scope(shared, move || part)
        })
    };
    let parts: Vec<View> = parts.into_iter().enumerate().map(place).collect();
    fills_group(row(parts)).style(|| match control_scope() {
        ControlScope::ButtonGroup { .. } => style().gap(0),
        _ => style(),
    })
}

/// `root` with the width the other controls of a button group in a row leave;
/// unchanged elsewhere.
pub(crate) fn fills_group(root: Node) -> Node {
    root.base_style(|| match control_scope() {
        ControlScope::ButtonGroup { member, .. }
            if member.get().layout.orientation == Orientation::Horizontal =>
        {
            style().flex_grow(1).min_width(0)
        }
        _ => style(),
    })
}

/// A non-focusable line perpendicular to the group's axis.
#[component]
pub fn button_group_separator() -> impl Element {
    cell(node().role(Role::Separator), true)
}

/// A non-focusable prefix or suffix cell in a button group.
#[component]
pub fn button_group_text(label: Value<String>) -> impl Element {
    joined(
        cell(row(text(label)), false),
        &Variants::default(),
        ButtonGroupMemberKind::Plain,
    )
}

/// The look of a non-focusable cell (a separator or a text) on the axis of
/// the group around it.
fn cell(root: Node, separator: bool) -> Node {
    let size = default_control_size();
    let rtl = use_direction() == ReadingDirection::Rtl;
    let scope = control_scope();
    let state = memo(move || match scope {
        ControlScope::ButtonGroup { member, .. } => member.get().layout,
        _ => ButtonGroupState {
            orientation: Orientation::Horizontal,
            size: size.get(),
            rtl,
            nested: false,
        },
    });
    let root = if separator {
        root.orientation(move || {
            if state.get().orientation == Orientation::Vertical {
                Orientation::Horizontal
            } else {
                Orientation::Vertical
            }
        })
    } else {
        root
    };
    with_base_recipe_style(
        root,
        if separator {
            |r: &ButtonGroupTheme| r.separator_recipe()
        } else {
            |r: &ButtonGroupTheme| r.text_recipe()
        },
        &Variants::default(),
        move || state.get(),
    )
}
