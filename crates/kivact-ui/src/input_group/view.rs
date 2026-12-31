//! Role: The input group component, its member rendering and the addon helper.

use crate::ControlSize;
use crate::button_group::joined;
use crate::button_group::look::ButtonGroupMemberKind;
use crate::control_scope::{ControlScope, provide_control_scope, provide_group_disabled};
use crate::control_semantics::ControlSemantics;
use crate::control_size::{default_control_size, provide_group_control_size};
use crate::input_group::context::{Adornment, InputGroupContext};
use crate::input_group::look::{
    InputGroupMemberKind, InputGroupMemberState, InputGroupPolicy, InputGroupState, InputGroupTheme,
};
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::presence::Presence;
use kivact_core::custom::Caller;
use kivact_core::state::{IntoText, IntoValue, Value};
use kivact_core::style::use_theme;
use kivact_core::view::Variants;
use kivact_core::view::{
    Children, IntoView, Node, Role, View, node, node_ref, row, text, use_direction,
};
use kivact_macros::component;
use std::rc::Rc;

/// Controls and their adornments in one frame.
///
/// `children` are the controls (one, or a tuple of them), which take the
/// group's size as the inherited control size. Pressing the group anywhere
/// outside a control focuses the first one.
///
/// `.label(..)` names the group and is shown above it. A [`field`](crate::field)
/// around the group names it as well, with the field's own label. The group
/// passes its name on to a control without one, and its hint, its error and its
/// `.invalid(..)` to the controls between the adornments. `.disabled(..)`
/// disables every control in the group.
///
/// Setters: `label`; `size` is the size of the group's controls (by default that
/// of the group around it);
/// `start` and `end` are the leading and trailing adornments (`icon("search")`)
/// and `block_start` and `block_end` those above and below the controls, which
/// `dividers` parts from the controls with a line (default false). A
/// theme may give the controls in the adornments a size of their own
/// ([`InputGroupPolicy`](crate::theme::InputGroupPolicy)).
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{input_addon, input_group};
///
/// fn search() -> impl IntoView {
///     let query = signal(String::new());
///     input_group(text_input(query).placeholder("Search..."))
///         .label("Search")
///         .start(icon("search"))
///         .end(input_addon("12 results"))
/// }
/// ```
#[component]
pub fn input_group(
    children: Children,
    label: Option<Value<String>>,
    size: Option<Value<ControlSize>>,
    start: Option<Children>,
    end: Option<Children>,
    block_start: Option<Children>,
    block_end: Option<Children>,
    dividers: Option<Value<bool>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let size = size.unwrap_or_else(default_control_size);
    let direction = use_direction();
    let reference = node_ref();
    let focused = reference.focus_within();
    let semantics = ControlSemantics::of(&caller, label).with_groups("input_group", &caller);
    let (name, invalid, disabled) = (semantics.name, semantics.invalid, semantics.disabled);
    let part = kivact_core::custom::part(|input| input);
    let input = part.state();
    let (has_start, has_end) = (start.is_some(), end.is_some());
    let (has_block_start, has_block_end) = (block_start.is_some(), block_end.is_some());
    let state = kivact_core::state::memo(move || InputGroupState {
        size: size.get(),
        direction,
        input: input.get(),
        focused: focused.get(),
        invalid: invalid.is_some_and(|invalid| invalid.get()),
        has_start,
        has_end,
        has_block_start,
        has_block_end,
        dividers: dividers.is_some_and(|dividers| dividers.get()),
    });
    let primary = node_ref();
    let render = GroupRender {
        state,
        semantics: Rc::new(semantics),
        variants: variants.clone(),
        primary,
    };
    let scope = render.scope(None);
    let content = provide_control_scope(scope, move || {
        let members = move || {
            let top = block_start.map(|children| {
                render.adornment(children, |render, views, _| render.block(views, true))
            });
            let bottom = block_end.map(|children| {
                render.adornment(children, |render, views, _| render.block(views, false))
            });
            (top, render.members(start, children, end), bottom)
        };
        provide_group_disabled(disabled, move || provide_group_control_size(size, members))
    });
    let label_ref = node_ref();
    let label_view = label.map(|label| {
        with_recipe_style(
            text(label).node_ref(label_ref),
            |r: &InputGroupTheme| r.label_recipe(),
            &variants,
            move || state.get(),
        )
    });
    let root = with_base_recipe_style(
        node().node_ref(reference).part(part),
        |r: &InputGroupTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    );
    let root = joined(root, &variants, ButtonGroupMemberKind::Field).role(Role::Group);
    let root = match name {
        Some(name) => root.name(name),
        None => root,
    };
    let root = match label {
        Some(_) => root.labelled_by(label_ref),
        None => root,
    };
    root.on_press(move || {
        if !focused.get_untracked() {
            primary.activate();
        }
    })
    .child((label_view, content))
}

#[derive(Clone)]
struct GroupRender {
    state: Value<InputGroupState>,
    semantics: Rc<ControlSemantics>,
    variants: Variants,
    primary: kivact_core::view::NodeRef,
}

impl GroupRender {
    /// What the group tells the controls in `adornment`, or those it frames.
    fn scope(&self, adornment: Option<Adornment>) -> ControlScope {
        ControlScope::InputGroup(InputGroupContext {
            state: self.state,
            semantics: self.semantics.clone(),
            adornment,
        })
    }

    fn members(&self, start: Option<Children>, controls: Children, end: Option<Children>) -> View {
        let controls = controls.into_views();
        let offset = usize::from(start.is_some());
        let count = offset + controls.len() + usize::from(end.is_some());
        let start = start.map(|children| {
            self.adornment(children, move |render, views, holds| {
                render.member(views, InputGroupMemberKind::Start, (0, count), Some(holds))
            })
        });
        let controls = controls
            .into_iter()
            .enumerate()
            .map(|(index, view)| {
                self.member(
                    vec![view],
                    InputGroupMemberKind::Control,
                    (index + offset, count),
                    None,
                )
            })
            .collect::<Vec<_>>();
        let controls = node()
            .node_ref(self.primary)
            .style(kivact_core::style::style().display(kivact_core::style::Display::Contents))
            .child(controls);
        let end = end.map(|children| {
            self.adornment(children, move |render, views, holds| {
                let place = (count - 1, count);
                render.member(views, InputGroupMemberKind::End, place, Some(holds))
            })
        });
        let state = self.state;
        with_recipe_style(
            row((start, controls, end)),
            |r: &InputGroupTheme| r.members_recipe(),
            &self.variants,
            move || state.get(),
        )
        .into_view()
    }

    /// An adornment built around its children, which take the size the theme
    /// gives to adornments.
    fn adornment(
        &self,
        children: Children,
        build: impl FnOnce(&Self, Vec<View>, Adornment) -> Node + 'static,
    ) -> View {
        let own =
            use_theme().with_untracked(|theme| theme.ext::<InputGroupPolicy>().adornment_size);
        let state = self.state;
        let size = (move || own.unwrap_or_else(|| state.get().size)).into_value();
        let render = self.clone();
        let holds = Adornment {
            buttons: Presence::new(),
            kbds: Presence::new(),
        };
        provide_control_scope(self.scope(Some(holds)), move || {
            provide_group_control_size(size, move || build(&render, children.into_views(), holds))
        })
    }

    /// The member at `place` (its index and the number of members); `holds` is
    /// what an adornment holds.
    fn member(
        &self,
        views: Vec<View>,
        kind: InputGroupMemberKind,
        (index, count): (usize, usize),
        holds: Option<Adornment>,
    ) -> Node {
        let variants = self.variants.clone();
        let reference = node_ref();
        let focused = reference.focus_within();
        let state = self.state;
        let root = node().child(views);
        with_recipe_style(
            root.node_ref(reference),
            |r: &InputGroupTheme| r.member_recipe(),
            &variants,
            move || InputGroupMemberState {
                group: state.get(),
                kind,
                first: index == 0,
                last: index + 1 == count,
                focused: focused.get(),
                has_button: holds.is_some_and(|holds| holds.buttons.any()),
                has_kbd: holds.is_some_and(|holds| holds.kbds.any()),
            },
        )
    }

    fn block(&self, views: Vec<View>, top: bool) -> Node {
        let variants = self.variants.clone();
        let state = self.state;
        with_recipe_style(
            node().child(views),
            if top {
                |r: &InputGroupTheme| r.block_start_recipe()
            } else {
                |r: &InputGroupTheme| r.block_end_recipe()
            },
            &variants,
            move || state.get(),
        )
    }
}

/// Add noninteractive text adjacent to a grouped input.
pub fn input_addon(label: impl IntoText) -> impl kivact_core::view::Element {
    let size = crate::control_size::default_control_size();
    let direction = use_direction();
    with_recipe_style(
        node().child(text(label)),
        |r: &InputGroupTheme| r.addon_recipe(),
        &Variants::default(),
        move || InputGroupState {
            size: size.get(),
            direction,
            ..InputGroupState::default()
        },
    )
}
