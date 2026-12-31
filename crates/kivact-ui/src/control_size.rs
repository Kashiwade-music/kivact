//! Role: The standard controls size and its inherited default.

use kivact_core::state::{IntoValue, Value, provide, try_use_context};
use kivact_core::view::{IntoView, View};
use kivact_macros::Prop;

/// The metrics a control is drawn at; the recipe decides what each size
/// means.
///
/// Every control takes one with `.size(..)` and passes it to its recipes in
/// their state; without it a control has the size of the group around it, or
/// what [`provide_control_size`] gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ControlSize {
    /// The most compact size, for dense toolbars and inline actions.
    ExtraSmall,
    /// A compact size.
    Small,
    /// The ordinary size.
    #[default]
    Medium,
    /// A roomy size.
    Large,
}

/// The size controls take without a `.size(..)`, and the one in effect outside
/// the groups around them.
#[derive(Clone, Copy)]
struct InheritedControlSize {
    size: Value<ControlSize>,
    outer: Value<ControlSize>,
}

/// Set the default size of standard controls created in `content`; they
/// follow it when it changes.
/// A control's explicit `.size(..)` wins, including `ControlSize::Medium`.
/// Nested providers use the nearest default.
pub fn provide_control_size<V: IntoView>(
    size: impl IntoValue<ControlSize>,
    content: impl FnOnce() -> V + 'static,
) -> View {
    let size = size.into_value();
    provide(InheritedControlSize { size, outer: size }, content)
}

/// [`provide_control_size`] for the controls of a group, which a popup opened
/// from inside the group does not take over.
pub(crate) fn provide_group_control_size<V: IntoView>(
    size: Value<ControlSize>,
    content: impl FnOnce() -> V + 'static,
) -> View {
    let outer = outer_control_size();
    provide(InheritedControlSize { size, outer }, content)
}

pub(crate) fn default_control_size() -> Value<ControlSize> {
    try_use_context::<InheritedControlSize>()
        .map_or_else(|| ControlSize::default().into_value(), |own| own.size)
}

/// The default size outside the groups around the place that asks.
pub(crate) fn outer_control_size() -> Value<ControlSize> {
    try_use_context::<InheritedControlSize>()
        .map_or_else(|| ControlSize::default().into_value(), |own| own.outer)
}
