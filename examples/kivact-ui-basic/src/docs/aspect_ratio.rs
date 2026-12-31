//! Catalog page of Aspect Ratio: the same picture in boxes of four ratios.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::Filter;
use kivact::view::{Asset, ImageFit, Node};

pub(crate) fn page() -> Page {
    Page::new("aspect-ratio", "Aspect Ratio", "Components", include_str!("aspect_ratio.rs"))
        .description("The aspect_ratio style keeps the width and the height of any view in a ratio, here of a picture.")
        .usage("use kivact::prelude::*;\nuse kivact::view::{Asset, ImageFit};")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "16-9",
            "16:9",
            "The ratio is the width divided by the height. ImageFit::Cover fills the box and cuts what is left over.",
            wide,
        ))
        .example(Example::new("21-9", "21:9", "The ratio of a wide film.", film))
        .example(Example::new("1-1", "1:1", "A square.", square))
        .example(Example::new(
            "9-16",
            "9:16",
            "A ratio under 1 is higher than wide.",
            tall,
        ))
}

/// The picture of this page as wide as its parent, rounded, and darker in
/// the dark theme.
fn photo(ratio: f64) -> Node {
    let photo = Asset::from(include_bytes!("../../assets/images/tone-light.png").as_slice());
    image(photo)
        .fit(ImageFit::Cover)
        .name("Photo")
        .style(move || {
            let is_dark = use_theme().get().mode() == ThemeMode::Dark;
            let brightness = if is_dark { 0.2 } else { 1.0 };
            style()
                .width(pct(100))
                .aspect_ratio(ratio)
                .border_radius(10)
                .clip(true)
                .filter(Filter::new().grayscale(1).brightness(brightness))
        })
}

// example: 16-9
fn wide() -> impl IntoView {
    photo(16.0 / 9.0)
}
// end example

// example: 21-9
fn film() -> impl IntoView {
    photo(21.0 / 9.0)
}
// end example

// example: 1-1
fn square() -> impl IntoView {
    photo(1.0)
}
// end example

// example: 9-16
fn tall() -> impl IntoView {
    photo(9.0 / 16.0)
}
// end example
