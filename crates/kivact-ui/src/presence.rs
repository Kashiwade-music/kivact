//! Role: Count the members of one kind that are mounted inside a container.

use kivact_core::state::{Signal, on_cleanup, signal};

/// Whether any member of one kind is mounted inside a container: the members
/// register themselves, so a member shown later counts from then on.
#[derive(Clone, Copy)]
pub(crate) struct Presence(Signal<usize>);

impl Presence {
    /// Setup only.
    #[track_caller]
    pub(crate) fn new() -> Self {
        Self(signal(0))
    }

    /// Count the component being set up until it is removed. Setup only.
    pub(crate) fn join(self) {
        self.0.update(|count| *count += 1);
        on_cleanup(move || {
            if self.0.try_get_untracked().is_some() {
                self.0.update(|count| *count -= 1);
            }
        });
    }

    /// Read reactively.
    pub(crate) fn any(self) -> bool {
        self.0.get() > 0
    }
}
