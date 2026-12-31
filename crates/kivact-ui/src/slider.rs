//! Role: Render themed sliders over the shared scalar track and thumb parts.
pub(crate) mod look;
mod values;
mod view;

pub use values::SliderValues;
pub use view::{Slider, slider};
