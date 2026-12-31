//! Role: Expose viewport following commands backed by an owner-scoped machine.
mod api;
mod machine;
pub use api::{FollowEndApi, use_follow_end};
pub(crate) use api::{FollowOptions, follow};
pub(crate) use machine::Motion;
