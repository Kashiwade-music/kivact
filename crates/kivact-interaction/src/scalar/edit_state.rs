//! Role: Edit session, drag and focus count shared by the thumbs of one scalar.

use super::touch::{Touch, TouchSliderGesture};
use super::track::{self, Grip, Pointer, ThumbValues};
use crate::drag::DragApi;
use crate::edit::EditSession;
use crate::options_cell::OptionsCell;
use crate::policy::scalar::ScalarStep;
use kivact_core::custom::Owner;
use kivact_core::geometry::Rect;
use kivact_core::state::{Signal, Value, Var, effect, effect_on, on_cleanup, signal, var};
use kivact_core::style::{Theme, use_theme};
use kivact_core::view::{Handled, NodeRef, node_ref};

/// The edit plumbing one [`ScalarApi`] or all thumbs of a
/// [`RangeScalarApi`](crate::RangeScalarApi) share: the session, what it restores,
/// the track's geometry and the one drag of the thumbs and the track.
#[derive(Clone, Copy)]
pub(crate) struct Shared {
    pub(crate) session: EditSession<ThumbValues>,
    pub(crate) snapshot: Value<ThumbValues>,
    pub(crate) pointer: Pointer,
    pub(crate) drag: DragApi<Grip>,
    pub(crate) settings: OptionsCell<ScalarOptions>,
    /// The theme, whose scrub policy scales relative drags and the wheel.
    pub(crate) theme: Value<Theme>,
    /// The wheel travel that has not made a whole notch yet, in logical pixels.
    pub(crate) wheel_rest: Var<f64>,
    /// Whether each thumb has the focus; a drag the focus leaves is canceled.
    thumb_focus: Signal<Vec<Value<bool>>>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct ScalarOptions {
    pub(crate) key_step: Option<(Value<ScalarStep>, Owner)>,
    pub(crate) touch: Option<Touch>,
}

impl Shared {
    /// Setup only.
    #[track_caller]
    pub(crate) fn new(
        snapshot: Value<ThumbValues>,
        restore: impl Fn(ThumbValues) + 'static,
    ) -> Self {
        let session = EditSession::new(restore);
        let pointer = Pointer::new();
        let settings = OptionsCell::new(ScalarOptions::default());
        let thumb_focus = signal(Vec::<Value<bool>>::new());
        let drag = track::drag(session, snapshot, pointer);
        Shared {
            session,
            snapshot,
            pointer,
            drag,
            settings,
            theme: use_theme(),
            wheel_rest: var(0.0),
            thumb_focus,
        }
    }

    /// Cancel the drag and finish a touch gesture with a restore once no
    /// thumb has the focus.
    fn thumb_blurred(self) {
        let any_focused = self
            .thumb_focus
            .with_untracked(|thumbs| thumbs.iter().any(|thumb| thumb.get_untracked()));
        if !any_focused {
            self.drag.cancel();
            if let Some(touch) = self.settings.get().touch {
                touch.finish(true);
            }
        }
    }

    pub(crate) fn enable_touch(self, config: TouchSliderGesture) {
        if self.settings.get().touch.is_none() {
            let touch = Touch::new(config, self.pointer, self.session, self.snapshot);
            self.settings
                .update(|settings| settings.touch = Some(touch));
        }
    }

    pub(crate) fn finish_touch(self, restore: bool) -> bool {
        self.settings
            .get()
            .touch
            .is_some_and(|touch| touch.finish(restore))
    }

    pub(crate) fn touch_source(
        self,
        part: kivact_core::view::Node,
        grip: Grip,
        disabled: Value<bool>,
    ) -> kivact_core::view::Node {
        let Some(touch) = self.settings.get().touch else {
            return part;
        };
        effect(move || {
            if disabled.get() {
                touch.finish(false);
            }
        });
        part.on_pointer(move |event| {
            if disabled.get_untracked() {
                Handled::No
            } else {
                touch.event(grip, event)
            }
        })
    }

    /// Whether the arrows of a thumb mirror: a horizontal track in a
    /// right-to-left subtree.
    pub(super) fn mirrored(self) -> bool {
        self.pointer.geometry().is_some_and(|geometry| geometry.rtl)
    }

    /// Run one whole edit around `write` (or join the active one).
    pub(crate) fn once(self, write: impl FnOnce() -> bool) -> bool {
        self.finish_touch(false);
        let mut accepted = false;
        self.session
            .once(self.snapshot.get_untracked(), || accepted = write());
        accepted
    }
}

/// The edit plumbing of one thumb.
#[derive(Clone, Copy)]
pub(crate) struct Edit {
    pub(crate) shared: Shared,
    /// Which thumb of the slider this is, from 0.
    pub(crate) index: usize,
    /// The thumb's element, which a press on the track focuses.
    pub(crate) thumb: NodeRef,
    pub(crate) thumb_rect: Value<Option<Rect>>,
    /// The published bounds of a thumb that another thumb limits.
    pub(crate) bounds: Option<(Value<f64>, Value<f64>)>,
}

impl Edit {
    /// Setup only.
    #[track_caller]
    pub(crate) fn new(
        shared: Shared,
        index: usize,
        bounds: Option<(Value<f64>, Value<f64>)>,
    ) -> Self {
        let thumb = node_ref();
        Edit {
            shared,
            index,
            thumb,
            thumb_rect: thumb.rect(),
            bounds,
        }
    }
}

/// Register whether a thumb has the focus (read reactively) with the thumbs
/// `shared` watches; the registration ends with the thumb's owner. Setup only.
#[track_caller]
pub(super) fn register_focus(shared: Shared, focused: Value<bool>) {
    shared.thumb_focus.update(|thumbs| thumbs.push(focused));
    effect_on(focused, move |focused: &bool| {
        if !*focused {
            shared.thumb_blurred();
        }
    });
    on_cleanup(move || {
        if shared.thumb_focus.try_get_untracked().is_some() {
            let was_focused = focused.get_untracked();
            shared
                .thumb_focus
                .update(|thumbs| thumbs.retain(|thumb| *thumb != focused));
            if was_focused {
                shared.thumb_blurred();
            }
        }
    });
}
