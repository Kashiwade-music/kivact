//! Catalog page of Accordion: titled sections that open and close.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{DisclosureItem, card, disclosure_group, link_span, link_text};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("accordion", "Accordion", "Components", include_str!("accordion.rs"))
        .description("Titled sections that open and close. disclosure_group takes the sections and a signal of the open keys.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{DisclosureItem, disclosure_group};")
        .align(PreviewAlign::Fill)
        .example(Example::new("basic", "Basic", "A signal of an Option holds the open key: opening a section closes the open one.", basic_accordion).centered().wide())
        .example(Example::new("multiple", "Multiple", "A signal of a Vec holds many open keys, so sections open and close on their own.", multiple).centered().wide())
        .example(Example::new("borders", "With Borders", "A section's content is any view; several views stand 16 px apart.", borders).centered().wide())
        .example(Example::new("card", "In Card", "A group in a card, with one section open from the start.", in_card).centered().wide())
        .example(Example::new("disabled", "With Disabled", "disabled keeps a section as it is, and style is the look of one section.", with_disabled).centered().wide())
        .example(Example::new("controlled", "Controlled", "The open keys are your signal: buttons can open every section or close them all.", controlled).centered().wide())
}

// example: basic
fn basic_accordion() -> impl IntoView {
    let open = signal(None);
    disclosure_group(
        [
            DisclosureItem::new("item-1", "Is it accessible?", || {
                text("Yes. It adheres to the WAI-ARIA design pattern.")
            }),
            DisclosureItem::new("item-2", "Is it styled?", || {
                text(
                    "Yes. It comes with default styles that matches the other components' aesthetic.",
                )
            }),
            DisclosureItem::new("item-3", "Is it animated?", || {
                text("Yes. It's animated by default, but you can disable it if you prefer.")
            }),
        ],
        open,
    )
    .style(column_width())
}

/// `max-w-lg`: a column at most 512 px wide.
fn column_width() -> Style {
    style().max_width(512).width(pct(100))
}
// end example

// example: multiple
fn multiple() -> impl IntoView {
    let open = signal(Vec::new());
    disclosure_group(
        [
            DisclosureItem::new(
                "item-1",
                "What are the key considerations when implementing a comprehensive enterprise-level authentication system?",
                || text("Implementing a robust enterprise authentication system requires careful consideration of multiple factors. This includes secure password hashing and storage, multi-factor authentication (MFA) implementation, session management, OAuth2 and SSO integration, regular security audits, rate limiting to prevent brute force attacks, and maintaining detailed audit logs. Additionally, you'll need to consider scalability, performance impact, and compliance with relevant data protection regulations such as GDPR or HIPAA."),
            ),
            DisclosureItem::new(
                "item-2",
                "How does modern distributed system architecture handle eventual consistency and data synchronization across multiple regions?",
                || text("Modern distributed systems employ various strategies to maintain data consistency across regions. This often involves using techniques like CRDT (Conflict-Free Replicated Data Types), vector clocks, and gossip protocols. Systems might implement event sourcing patterns, utilize message queues for asynchronous updates, and employ sophisticated conflict resolution strategies. Popular solutions like Amazon's DynamoDB and Google's Spanner demonstrate different approaches to solving these challenges, balancing between consistency, availability, and partition tolerance as described in the CAP theorem."),
            ),
        ],
        open,
    )
    .style(column_width())
}
// end example

// example: borders
fn borders() -> impl IntoView {
    let open = signal(None);
    disclosure_group(
        [
            DisclosureItem::new("billing", "How does billing work?", || {
                basic::muted("We offer monthly and annual subscription plans. Billing is charged at the beginning of each cycle, and you can cancel anytime. All plans include automatic backups, 24/7 support, and unlimited team members. There are no hidden fees or setup costs.").style(style().font_size(12))
            }),
            DisclosureItem::new("security", "Is my data secure?", || {
                basic::muted("Yes. We use end-to-end encryption, SOC 2 Type II compliance, and regular third-party security audits. All data is encrypted at rest and in transit using industry-standard protocols. We also offer optional two-factor authentication and single sign-on for enterprise customers.").style(style().font_size(12))
            }),
            DisclosureItem::new("integration", "What integrations do you support?", || {
                (
                    text("We integrate with 500+ popular tools including Slack, Zapier, Salesforce, HubSpot, and more. You can also build custom integrations using our REST API and webhooks."),
                    text("Our API documentation includes code examples in 10+ programming languages."),
                )
            }),
        ],
        open,
    )
    .style(column_width())
}
// end example

// example: card
fn in_card() -> impl IntoView {
    let open = signal(vec!["plans"]);
    card(disclosure_group(
        [
            DisclosureItem::new("plans", "What subscription plans do you offer?", || {
                (
                    text("We offer three subscription tiers: Starter ($9/month), Professional ($29/month), and Enterprise ($99/month). Each plan includes increasing storage limits, API access, priority support, and team collaboration features."),
                    link_text((
                        link_span("Annual billing is available", || {}),
                        " with a 20% discount. All plans include a 14-day free trial with no credit card required.",
                    )),
                    button("View plans")
                        .size(ControlSize::Small)
                        .end(icon("arrow-up-right"))
                        .style(style().align_self(Align::Start)),
                )
            }),
            DisclosureItem::new("billing", "How does billing work?", || {
                (
                    text("Billing occurs automatically at the start of each billing cycle. We accept all major credit cards, PayPal, and ACH transfers for enterprise customers."),
                    text("You'll receive an invoice via email after each payment. You can update your payment method or billing information anytime in your account settings. Failed payments will trigger automated retry attempts and email notifications."),
                )
            }),
            DisclosureItem::new("upgrade", "Can I upgrade or downgrade my plan?", || {
                (
                    text("Yes, you can change your plan at any time. When upgrading, you'll be charged a prorated amount for the remainder of your billing cycle and immediately gain access to new features."),
                    text("When downgrading, the change takes effect at the end of your current billing period, and you'll retain access to premium features until then. No refunds are provided for downgrades."),
                )
            }),
            DisclosureItem::new("cancel", "How do I cancel my subscription?", || {
                (
                    text("You can cancel your subscription anytime from your account settings. There are no cancellation fees or penalties. Your access will continue until the end of your current billing period."),
                    text("After cancellation, your data is retained for 30 days in case you want to reactivate. You can export all your data before or after canceling. We'd love to hear your feedback about why you're leaving."),
                )
            }),
            DisclosureItem::new("refund", "What is your refund policy?", || {
                (
                    text("We offer a 30-day money-back guarantee for new subscriptions. If you're not satisfied within the first 30 days, contact our support team for a full refund."),
                    text("After 30 days, we don't provide refunds for partial billing periods, but you can cancel anytime to avoid future charges. Enterprise customers have custom refund terms outlined in their contracts."),
                )
            }),
        ],
        open,
    ))
    .header(
        basic::card_header("Subscription & Billing")
            .description("Common questions about your account, plans, and payments"),
    )
    .style(column_width())
}
// end example

// example: disabled
fn with_disabled() -> impl IntoView {
    let open = signal(None);
    let look = move |key: &'static str| {
        move || {
            let look = style().padding(4);
            if open.get() == Some(key) {
                look.background(basic::MUTED.with_alpha(0.5))
            } else {
                look
            }
        }
    };
    disclosure_group(
        [
            DisclosureItem::new("item-1", "Can I access my account history?", || {
                text("Yes, you can view your complete account history including all transactions, plan changes, and support tickets in the Account History section of your dashboard.")
            })
            .style(look("item-1")),
            DisclosureItem::new("item-2", "Premium feature information", || {
                text("This section contains information about premium features. Upgrade your plan to access this content.")
            })
            .disabled(true)
            .style(look("item-2")),
            DisclosureItem::new("item-3", "How do I update my email address?", || {
                text("You can update your email address in your account settings. You'll receive a verification email at your new address to confirm the change.")
            })
            .style(look("item-3")),
        ],
        open,
    )
    .style(column_width().border(1, basic::BORDER))
}
// end example

// example: controlled
fn controlled() -> impl IntoView {
    let open = signal(vec!["shipping"]);
    column((
        row((
            button("Open all")
                .variant(ButtonVariant::Outline)
                .on_press(move || open.set(vec!["shipping", "returns"])),
            button("Close all")
                .variant(ButtonVariant::Outline)
                .on_press(move || open.set(Vec::new())),
        ))
        .style(style().gap(8)),
        disclosure_group(
            [
                DisclosureItem::new("shipping", "Shipping", || text("Ships in 2 days.")),
                DisclosureItem::new("returns", "Returns", || text("30 day returns.")),
            ],
            open,
        ),
    ))
    .style(column_width().gap(16))
}
// end example
