//! Block sidebar-04: a floating sidebar whose lists have no rule beside them.

use super::parts::data_fetching_plain;
use super::sidebar_parts::{docs_brand, docs_tree};
use kivact::prelude::*;
use kivact::ui::theme::SidebarTheme;
use kivact::ui::{SidebarVariant, sidebar, sidebar_group, sidebar_menu, sidebar_provider};

// example: sidebar-04
pub(super) fn block() -> impl IntoView {
    sidebar_provider(signal(true), navigation, data_fetching_plain())
        .variant(SidebarVariant::Floating)
        .width(304.0)
}

fn navigation() -> impl IntoView {
    // The lists under the rows stand further left here, without their rule.
    let outer = use_theme();
    let theme = memo(move || {
        let theme = outer.get();
        let sidebar = (*theme.ext::<SidebarTheme>()).clone();
        theme.with(sidebar.menu_sub(|_, _, base| {
            base.margin_left(0)
                .border_left(0, Color::TRANSPARENT)
                .padding_x(6)
        }))
    });
    sidebar()
        .header(sidebar_menu(docs_brand("v1.0.0")))
        .content(provide_theme(theme, || {
            sidebar_group("Documentation")
                .hide_label(true)
                .content(docs_tree().style(style().gap(8)))
        }))
}
// end example
