//! Role: Build the themed disclosure, a trigger over content it shows and hides.
//!
//! The trigger is the shared disclosure trigger part (a button publishing
//! `expanded` and `controls`), the content its content part. All four
//! recipes (the root, the trigger, the indicator and the content) get a
//! [`DisclosureRecipeState`](look::DisclosureRecipeState). A disclosure group
//! (an accordion) renders the same sections over one selection.
pub(crate) mod group;
pub(crate) mod look;
pub(crate) mod motion;
mod view;
pub use look::DisclosureMotion;

pub use view::{Disclosure, disclosure};
