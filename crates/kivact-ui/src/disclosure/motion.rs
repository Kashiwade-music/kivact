//! Role: The motion of content that a disclosure or a code block shows and hides.

use crate::disclosure::look::DisclosureTheme;
use kivact_core::motion::{Easing, Transition};
use kivact_core::state::{Value, on_mount, signal};
use kivact_core::style::{Style, TransitionProp, style, use_theme};
use kivact_core::view::Orientation;

/// The style that opens and closes a box of content as the theme's
/// disclosures do; `animated`, or else the theme, says whether it moves.
/// Content that is open from the start stands there at once.
/// Setup only.
pub(crate) fn content_motion(
    animated: Option<Value<bool>>,
) -> impl Fn() -> Style + Clone + 'static {
    let motion = use_theme()
        .get()
        .ext::<DisclosureTheme>()
        .motion_value()
        .clone();
    let transition = motion.transition.unwrap_or_else(|| {
        Transition::tween(motion.duration.as_secs_f64() * 1000.0, Easing::EaseOut)
    });
    let mounted = signal(false);
    on_mount(move || mounted.set(true));
    move || {
        if !animated.map_or(motion.animate, |animated| animated.get()) {
            return style();
        }
        let moving = style()
            .exit_size(Orientation::Vertical)
            .transition(TransitionProp::Size, transition.clone());
        if mounted.get_untracked() {
            moving.enter_size(Orientation::Vertical)
        } else {
            moving
        }
    }
}
