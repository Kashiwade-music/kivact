//! Role: The progress component: a determinate or indeterminate bar.

use super::look::ProgressMotion;
use super::look::ProgressVariant;
use super::look::{ProgressState, ProgressTheme};
use crate::control_size::ControlSize;
use crate::layer::{with_base_recipe_style, with_recipe_style};
use kivact_core::custom::Caller;
use kivact_core::motion::{Animated, FrameRate, Transition, animated, frame_loop};
use kivact_core::platform::{is_motion_reduced, is_surface_active};
use kivact_core::state::{IntoValue, Machine, Step, Value, machine, memo, signal};
use kivact_core::style::{Align, style, use_theme};
use kivact_core::view::{Node, Role, node, row, text};
use kivact_macros::component;

#[derive(Clone, Copy, PartialEq)]
enum ProgressMotionPhase {
    Stopped,
    Running,
}
struct ProgressMotionInput;
impl Machine for ProgressMotionInput {
    type State = ProgressMotionPhase;
    type Event = bool;
    type Effect = ProgressMotionPhase;
    fn transition(
        &self,
        state: &Self::State,
        running: bool,
    ) -> Step<Self::State, bool, Self::Effect> {
        let next = if running {
            ProgressMotionPhase::Running
        } else {
            ProgressMotionPhase::Stopped
        };
        if *state == next {
            Step::stay()
        } else {
            Step::to(next).with(next)
        }
    }
}

/// A bar of the share done: `value` is a fraction from 0 to 1 (a number
/// outside it is clamped); `None` is an indeterminate bar, which reports no
/// value to assistive technology and shows motion. The value may be reactive,
/// so a bar becomes indeterminate while its value is `None`.
///
/// `label` names the bar and is drawn over it; `show_value(true)` draws the
/// share done ("56%") at the other end of that row. A bar without a `label`
/// draws none: name it with `.name(..)`, because only the caller knows what
/// it measures. A [`ProgressVariant::Ring`] always shows the value, in its
/// centre.
///
/// `size` (by default the size of the group around it) is given to the recipes in their
/// state; the recipes size the bar by it. `moving` runs the clock the recipes
/// read as [`ProgressState::phase`] also while the bar is determinate, for a
/// look whose fill moves, such as stripes. The look is the theme's
/// [`ProgressTheme`](crate::theme::ProgressTheme).
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::progress;
///
/// fn upload() -> impl IntoView {
///     let done = signal(0.66);
///     column((
///         progress(move || Some(done.get())).label("Upload").show_value(true),
///         progress(None::<f64>).name("Preparing"),
///     ))
///     .style(style().gap(8).width(240))
/// }
/// ```
#[component]
pub fn progress(
    value: Value<Option<f64>>,
    label: Option<Value<String>>,
    #[prop(default = false)] show_value: bool,
    #[prop(default = crate::control_size::default_control_size())] size: Value<ControlSize>,
    #[prop(default = false)] moving: Value<bool>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let target = memo(move || fraction(value.get()));
    let motion = crate::recipe::Look::of((), variants.clone()).variant::<ProgressMotion>();
    let shown = shown_value(target, motion.clone());
    let phase = motion_clock(target.into_value(), moving, motion);
    let state = memo(move || ProgressState {
        value: target.get(),
        size: size.get(),
        shown,
        phase,
    });
    let root = bar_semantics(node(), target);
    let root = match label {
        Some(label) => root.name(label),
        None => root,
    };
    let fill = with_recipe_style(
        node(),
        |r: &ProgressTheme| r.fill_recipe(),
        &variants,
        move || state.get(),
    );
    let percent = {
        let variants = variants.clone();
        move || {
            with_recipe_style(
                text(move || percent_text(target.get())),
                |r: &ProgressTheme| r.value_recipe(),
                &variants,
                move || state.get(),
            )
        }
    };
    let ring = crate::recipe::Look::of((), variants.clone()).variant::<ProgressVariant>()
        == Some(ProgressVariant::Ring);
    if ring || (label.is_none() && !show_value) {
        return with_base_recipe_style(
            root,
            |r: &ProgressTheme| r.track_recipe(),
            &variants,
            move || state.get(),
        )
        .child((fill, ring.then(percent)));
    }
    let label = label.map(|label| {
        with_recipe_style(
            text(label),
            |r: &ProgressTheme| r.label_recipe(),
            &variants,
            move || state.get(),
        )
    });
    let track = with_recipe_style(
        node(),
        |r: &ProgressTheme| r.track_recipe(),
        &variants,
        move || state.get(),
    )
    .child(fill);
    with_base_recipe_style(
        root,
        |r: &ProgressTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .child((
        // The box before the value takes the free space, so the value stands
        // at the end also without a label.
        row((
            node().style(style().flex_grow(1).min_width(0)).child(label),
            show_value.then(percent),
        ))
        .style(style().align_items(Align::Center)),
        track,
    ))
}

/// The percentage of a determinate bar, "56%"; empty while indeterminate.
fn percent_text(value: Option<f64>) -> String {
    value.map_or_else(String::new, |value| format!("{:.0}%", value * 100.0))
}

/// The fraction the bar is drawn at: it moves to the value with the theme's motion.
fn shown_value(target: Value<Option<f64>>, motion: Option<ProgressMotion>) -> Value<f64> {
    let motion = motion.unwrap_or_else(|| {
        use_theme()
            .get()
            .ext::<ProgressTheme>()
            .motion_value()
            .clone()
    });
    let transition = Transition::tween(motion.determinate_ms as f64, motion.determinate_easing);
    let fill = move || target.get().unwrap_or(0.0);
    if motion.animate_initial {
        Animated::from(0.0, fill, transition).into_value()
    } else {
        animated(fill, transition).into_value()
    }
}

/// The role, range and value of the bar. A `None` value reports no range and
/// no value: NaN is not a finite semantic value, so the node states none.
fn bar_semantics(root: Node, target: Value<Option<f64>>) -> Node {
    let known = move |value: f64| {
        if target.get().is_some() {
            value
        } else {
            f64::NAN
        }
    };
    root.role(Role::ProgressBar)
        .value_min(move || known(0.0))
        .value_max(move || known(1.0))
        .value_now(move || target.get().unwrap_or(f64::NAN))
        .value_text(move || percent_text(target.get()))
}

/// `value` as a fraction from 0 to 1.
fn fraction(value: Option<f64>) -> Option<f64> {
    value.map(|v| {
        if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        }
    })
}

/// Drive indeterminate motion only while a visible surface needs it.
fn motion_clock(
    target: Value<Option<f64>>,
    moving: Value<bool>,
    motion_override: Option<ProgressMotion>,
) -> Value<f64> {
    let phase = signal(0.0f64);
    let period = memo(move || {
        let motion = motion_override.clone().unwrap_or_else(|| {
            use_theme()
                .get()
                .ext::<ProgressTheme>()
                .motion_value()
                .clone()
        });
        if is_motion_reduced().get() {
            motion.reduced_period_ms
        } else {
            Some(motion.period_ms)
        }
    });
    // Essential: under reduced motion the clock runs only with a reduced
    // period (`reduced_period_ms`); without one `period` is None and it stops.
    let clock = frame_loop(move |frame| {
        if let Some(period) = period.get() {
            let period = period.max(1) as f64;
            let elapsed = frame.now.as_secs_f64() * 1000.0;
            phase.set(elapsed.rem_euclid(period) / period);
        }
    })
    .essential();
    let motion_machine = machine(
        ProgressMotionPhase::Stopped,
        || ProgressMotionInput,
        move |_, phase_state| match phase_state {
            ProgressMotionPhase::Running => clock.start(FrameRate::Hz(30.0)),
            ProgressMotionPhase::Stopped => {
                clock.stop();
                phase.set(0.0);
            }
        },
    );
    let running = memo(move || {
        (target.get().is_none() || moving.get())
            && period.get().is_some()
            && is_surface_active().get()
    });
    motion_machine.send(running.get_untracked());
    motion_machine.feed(running, |running| running);
    phase.into_value()
}
