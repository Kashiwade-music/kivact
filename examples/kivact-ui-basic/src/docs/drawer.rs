//! Catalog page of Drawer: header and footer, the handle, edges, sizes, scrolling, snap points and stacks.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::geometry::Edge;
use kivact::interaction::DismissOn;
use kivact::platform::window_size;
use kivact::prelude::*;
use kivact::style::Length;
use kivact::ui::{Dialog, DialogKind, dialog_close};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("drawer", "Drawer", "Components", include_str!("drawer.rs"))
        .description("A panel that slides in from an edge and is swiped back over it.")
        .usage("use kivact::geometry::Edge;\nuse kivact::prelude::*;\nuse kivact::ui::DialogKind;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "demo",
            "Demo",
            "A dialog of DialogKind::Drawer with its edge. A title that is not shown still names the drawer; flush leaves the space around the content out.",
            demo,
        ))
        .example(Example::new(
            "handle",
            "Swipe Handle",
            "drag_handle shows a handle, which a mouse drags; a finger swipes the drawer anywhere.",
            swipe_handle,
        ))
        .example(Example::new(
            "position",
            "Position",
            "The edge the drawer comes from is also the way it is swiped out.",
            position,
        ))
        .example(Example::new(
            "size",
            "Custom Width and Height",
            "style sets the size of the drawer.",
            custom_size,
        ))
        .example(Example::new(
            "scrollable",
            "Scrollable Content",
            "Long content scrolls between the header and the footer.",
            scrollable,
        ))
        .example(Example::new(
            "snap-points",
            "Snap Points",
            "snap_points are the sizes the drawer rests at: a length, or a share of its full size.",
            snap_points,
        ))
        .example(Example::new(
            "nested",
            "Nested",
            "A drawer opened from a drawer of the same edge pushes it back.",
            nested,
        ))
        .example(Example::new(
            "non-modal",
            "Non Modal",
            "modal(false) leaves the page in use, and dismiss chooses what closes the drawer.",
            non_modal,
        ))
}

/// The drawer named `title` at `edge`.
fn drawer(title: impl kivact::state::IntoText, open: Signal<bool>, edge: Edge) -> Dialog {
    dialog(title, open).kind(DialogKind::Drawer(edge))
}

/// A muted box in the place of the content: 320 px high in a drawer at the
/// top or the bottom, as high as the drawer in one at a side.
fn placeholder(edge: Edge) -> impl IntoView {
    node().style(move || {
        let area = style().background(basic::MUTED);
        match edge {
            Edge::Top | Edge::Bottom => area.height(320),
            Edge::Left | Edge::Right => area.flex_grow(1.0),
        }
    })
}

/// `view` for each of the four edges, in a line.
fn for_each_edge<V: IntoView>(view: fn(&'static str, Edge) -> V) -> impl IntoView {
    row((
        view("Up", Edge::Top),
        view("Right", Edge::Right),
        view("Down", Edge::Bottom),
        view("Left", Edge::Left),
    ))
    .style(style().flex_wrap(true).gap(8))
}

// example: demo
fn demo() -> impl IntoView {
    let profile = || {
        drawer("Edit profile", signal(false), Edge::Bottom)
            .description("Make changes to your profile here. Click save when you're done.")
            .content(|| placeholder(Edge::Bottom))
    };
    let submit = || {
        (
            dialog_close("Submit").variant(ButtonVariant::Primary),
            dialog_close("Cancel"),
        )
    };
    let plain = || {
        drawer("Drawer", signal(false), Edge::Bottom)
            .hide_title(true)
            .content(|| placeholder(Edge::Bottom))
    };
    let trigger = |label: &'static str| button(label).variant(ButtonVariant::Outline);
    row((
        plain().attach(trigger("Open Drawer")),
        profile().attach(trigger("Header")),
        plain().footer(submit).attach(trigger("Footer")),
        profile()
            .footer(submit)
            .attach(trigger("Header and Footer")),
        drawer("Drawer", signal(false), Edge::Bottom)
            .hide_title(true)
            .flush(true)
            .content(|| node().style(style().height(320).background(rgb(0xbedbff))))
            .attach(trigger("Edge to Edge")),
    ))
    .style(style().flex_wrap(true).gap(8))
}
// end example

// example: handle
fn swipe_handle() -> impl IntoView {
    for_each_edge(|label, edge| {
        drawer("Drawer", signal(false), edge)
            .drag_handle(true)
            .description("Drawer with a swipe handle.")
            .content(move || placeholder(edge))
            .attach(button(label).variant(ButtonVariant::Outline))
    })
}
// end example

// example: position
fn position() -> impl IntoView {
    for_each_edge(|label, edge| {
        drawer("Move Goal", signal(false), edge)
            .description("Set your daily activity goal.")
            .content(move || placeholder(edge))
            .footer(|| {
                (
                    dialog_close("Submit").variant(ButtonVariant::Primary),
                    dialog_close("Cancel"),
                )
            })
            .attach(button(label).variant(ButtonVariant::Outline))
    })
}
// end example

// example: size
fn custom_size() -> impl IntoView {
    let long = |title: &'static str, description: &'static str, edge: Edge| {
        drawer(title, signal(false), edge)
            .description(description)
            .content(|| paragraphs(10))
            .footer(|| dialog_close("Close"))
    };
    let trigger = |label: &'static str| button(label).variant(ButtonVariant::Outline);
    let window = window_size();
    row((
        long("Down drawer", "Drawer with a custom height.", Edge::Bottom)
            .style(style().height(256))
            .attach(trigger("Down")),
        long("Up drawer", "Drawer with a custom height.", Edge::Top)
            .style(move || style().height(window.get().height / 2.0))
            .attach(trigger("Up")),
        long("Left drawer", "Drawer with a custom width.", Edge::Left)
            .style(style().width(576).max_width(pct(100)))
            .attach(trigger("Left")),
        long("Right drawer", "Drawer with a custom width.", Edge::Right)
            .style(style().width(320))
            .attach(trigger("Right")),
    ))
    .style(style().flex_wrap(true).gap(8))
}

/// `count` paragraphs of a long text.
fn paragraphs(count: usize) -> impl IntoView {
    PARAGRAPHS
        .iter()
        .cycle()
        .take(count)
        .map(|&line| text(line).style(style().line_height(1.625).margin_bottom(8)))
        .collect::<Vec<_>>()
}

const PARAGRAPHS: [&str; 12] = [
    "Your changes are saved automatically as you type.",
    "Delivery usually takes three to five business days, depending on your location and the shipping method you selected at checkout.",
    "We use your email address for account notifications and order updates. You can change this anytime from your profile settings.",
    "Two-factor authentication adds an extra layer of security to your account. When enabled, you'll need to enter a code from your authenticator app in addition to your password. We recommend enabling it if you store payment methods or sensitive information.",
    "By continuing, you agree to our Terms of Service and Privacy Policy. We collect usage data to improve the product, personalize your experience, and troubleshoot issues. You can export or delete your data at any time from the account settings page. Third-party integrations may have their own policies, and you should review them before connecting external services.",
    "Refunds are processed within five to ten business days after we receive your return. Items must be unused and in their original packaging to qualify. Shipping costs are non-refundable unless the return is due to our error or a defective product. Once approved, the refund is issued to your original payment method; credit card refunds may take an additional billing cycle to appear on your statement. If you paid with store credit, the balance is restored to your account immediately. Contact support if you haven't received your refund after two weeks.",
    "Last updated March 12, 2026.",
    "Upgrade to Pro for unlimited projects, priority support, and advanced analytics. Cancel anytime from billing settings.",
    "You haven't verified your email yet. Check your inbox for a confirmation link—we sent it when you signed up. The link expires after 24 hours, but you can request a new one below.",
    "API requests are rate-limited to 1,000 calls per hour on the free plan. Exceeding the limit returns a 429 response with a Retry-After header. Upgrade to a paid plan for higher limits and dedicated support. Webhook deliveries are retried up to three times with exponential backoff if your endpoint returns a non-2xx status.",
    "No payment method on file.",
    "Our design team rebuilt the checkout flow last quarter after interviews with forty-two customers. The biggest friction point was surprise fees at the final step, so we moved shipping and tax estimates earlier in the process. Early tests show a twelve percent drop in cart abandonment. We're still rolling out the update region by region, and you may see the old flow until your account is migrated.",
];
// end example

// example: scrollable
fn scrollable() -> impl IntoView {
    for_each_edge(|label, edge| {
        drawer("Move Goal", signal(false), edge)
            .description("Set your daily activity goal.")
            .content(|| paragraphs(20))
            .footer(|| {
                (
                    dialog_close("Submit").variant(ButtonVariant::Primary),
                    dialog_close("Cancel"),
                )
            })
            .attach(button(label).variant(ButtonVariant::Outline))
    })
}
// end example

// example: snap-points
fn snap_points() -> impl IntoView {
    let window = window_size();
    row(drawer("Snap points", signal(false), Edge::Bottom)
        .drag_handle(true)
        .snap_points([Length::Px(496.0), pct(100)])
        .description("Drag the drawer to snap between a compact peek and a near full-height view.")
        .style(move || style().max_height(window.get().height - 16.0))
        .content(|| {
            let bar = || node().style(style().height(48).background(basic::MUTED));
            column((0..16).map(|_| bar()).collect::<Vec<_>>()).style(style().gap(12))
        })
        .attach(button("Open Snap Drawer").variant(ButtonVariant::Outline)))
}
// end example

// example: nested
fn nested() -> impl IntoView {
    for_each_edge(|label, edge| {
        drawer(format!("{label} drawer"), signal(false), edge)
            .drag_handle(true)
            .description("Open another drawer from the same direction.")
            .content(move || placeholder(edge))
            .footer(move || {
                let trigger = button("Open nested drawer");
                (second_drawer(edge).attach(trigger), dialog_close("Close"))
            })
            .attach(button(label).variant(ButtonVariant::Outline))
    })
}

fn second_drawer(edge: Edge) -> Dialog {
    drawer("Nested drawer", signal(false), edge)
        .description("The parent drawer stays mounted behind this one.")
        .content(move || placeholder(edge))
        .footer(move || {
            let trigger = button("Open third drawer");
            (third_drawer(edge).attach(trigger), dialog_close("Close"))
        })
}

fn third_drawer(edge: Edge) -> Dialog {
    drawer("Third drawer", signal(false), edge)
        .description("This is the frontmost drawer in the stack.")
        .content(move || placeholder(edge))
        .footer(|| dialog_close("Close"))
}
// end example

// example: non-modal
fn non_modal() -> impl IntoView {
    row(drawer("Non Modal Drawer", signal(false), Edge::Right)
        .modal(false)
        .dismiss(DismissOn {
            outside: false,
            ..DismissOn::default()
        })
        .content(|| placeholder(Edge::Right))
        .footer(|| dialog_close("Close"))
        .attach(button("Non Modal").variant(ButtonVariant::Outline)))
}
// end example
