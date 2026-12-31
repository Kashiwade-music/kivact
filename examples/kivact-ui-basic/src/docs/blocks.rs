//! Catalog pages of the official blocks: whole pages built from the kit's public components.
//!
//! One page per family and one file per block. The views several blocks share
//! are in the `*parts` files; the code under an example is the block's own file.

mod account_parts;
mod calendar_parts;
mod dashboard;
mod dashboard_data;
mod dashboard_sidebar;
mod dashboard_table;
mod login;
mod pages;
pub(crate) mod parts;
mod service_marks;
pub(crate) mod sidebar_parts;
mod signup;
mod workspace_parts;

mod sidebar_01;
mod sidebar_02;
mod sidebar_03;
mod sidebar_04;
mod sidebar_05;
mod sidebar_06;
mod sidebar_07;
mod sidebar_08;
mod sidebar_09;
mod sidebar_10;
mod sidebar_11;
mod sidebar_12;
mod sidebar_13;
mod sidebar_14;
mod sidebar_15;
mod sidebar_16;

pub(crate) use pages::{dashboards, logins, sidebars, signups};
