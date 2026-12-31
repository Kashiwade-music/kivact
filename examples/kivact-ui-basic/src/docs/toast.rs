//! Catalog page of Toast: a notice with an action, one that follows a task, tones and durations.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::{Tone, use_toaster};
use kivact::prelude::*;
use std::time::Duration;

pub(crate) fn page() -> Page {
    Page::new("toast", "Toast", "Components", include_str!("toast.rs"))
        .description("A notice that briefly reports the result of an action. Put toast_region(use_toaster()) once at the root of the app, and push from any handler with use_toaster().push(Toast::new(title)). Several stack behind the newest one; the pointer or the focus opens the stack into a list and stops the time of all of them. Escape or a swipe to the right dismisses a toast.")
        .usage("use kivact::prelude::*;\nuse kivact::interaction::{Tone, use_toaster};\nuse kivact::ui::toast_region;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "A title and a description. The toast leaves after 5 seconds.",
            basic_toast,
        ).centered())
        .example(Example::new(
            "action",
            "With Action",
            "action adds a button, which dismisses the toast and runs the function.",
            with_action,
        ).centered())
        .example(Example::new(
            "promise",
            "Promise",
            "Toast::loading stays with a spinner; update gives it the result when the task is done.",
            follow_a_task,
        ).centered())
        .example(Example::new(
            "tones",
            "Tones",
            "tone chooses the icon. Warning and Danger are read out at once by assistive technology.",
            tones,
        ))
        .example(Example::new(
            "duration",
            "Duration",
            "duration changes how long the toast stays. With None it stays until it is closed.",
            duration,
        ))
}

// example: basic
fn basic_toast() -> impl IntoView {
    button("Show Toast")
        .variant(ButtonVariant::Outline)
        .on_press(|| {
            use_toaster()
                .push(Toast::new("Event created").description("Sunday, December 3 at 9:00 AM"));
        })
}
// end example

// example: action
fn with_action() -> impl IntoView {
    button("Show Toast")
        .variant(ButtonVariant::Outline)
        .on_press(|| {
            use_toaster().push(
                Toast::new("Event created")
                    .description("You can undo this action.")
                    .action("Undo", || {
                        use_toaster().push(Toast::new("").description("Event creation undone."));
                    }),
            );
        })
}
// end example

// example: promise
fn follow_a_task() -> impl IntoView {
    button("Create Event")
        .variant(ButtonVariant::Outline)
        .on_press(|| {
            let toaster = use_toaster();
            let id = toaster.push(Toast::loading("Creating event…"));
            spawn(async move {
                sleep(Duration::from_secs(2)).await;
                toaster.update(id, Toast::new("Event created.").tone(Tone::Success));
            });
        })
}
// end example

// example: tones
fn tones() -> impl IntoView {
    let show = |label: &'static str, tone: Tone| {
        button(label)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Small)
            .on_press(move || {
                use_toaster().push(Toast::new(format!("{label} toast")).tone(tone));
            })
    };
    row((
        show("Neutral", Tone::Neutral),
        show("Success", Tone::Success),
        show("Info", Tone::Info),
        show("Warning", Tone::Warning),
        show("Error", Tone::Danger),
    ))
    .style(
        style()
            .gap(8)
            .flex_wrap(true)
            .justify_content(Justify::Center),
    )
}
// end example

// example: duration
fn duration() -> impl IntoView {
    let show = |label: &'static str, duration: Option<Duration>| {
        button(label)
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                use_toaster().push(Toast::new(label).duration(duration));
            })
    };
    row((
        show("For 2 seconds", Some(Duration::from_secs(2))),
        show("Until closed", None),
    ))
    .style(style().gap(8).justify_content(Justify::Center))
}
// end example
