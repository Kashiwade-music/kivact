//! Render every example of the catalog alone, for the comparison with pictures
//! of the official shadcn/ui examples.
//!
//! `parity <widths file> <output directory> [page slugs, comma separated]`. A line of the
//! widths file is `<page> <index> <width> [top]`: the width the official
//! example has and, from -0.5 to 0.5, where its top stood between the pixels of
//! the browser window, which decides how its half pixels were rounded.
//! Every example is written as `<page>/<mode>-<index>.png` and `.txt` (its
//! accessibility tree with the bounds of every text).

use kivact::prelude::*;
use kivact::test::{RenderOptions, render_with};
use kivact_ui_basic_catalog::{THEME, pages};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// The width of an example the official pages do not have.
const WIDTH: f64 = 448.0;

/// Longer than the entrance of every example, so none is caught halfway.
const ENTRANCE: Duration = Duration::from_millis(2500);

/// The examples whose picture shows a surface open: page, index and trigger.
const OPENED: [(&str, usize, &str); 2] = [
    ("sidebar-blocks", 9, "Page actions"),
    ("sidebar-blocks", 12, "Open Dialog"),
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, widths, out, rest @ ..] = args.as_slice() else {
        panic!("usage: parity <widths file> <output directory> [slugs]");
    };
    let only: Option<Vec<&str>> = rest.first().map(|slugs| slugs.split(',').collect());
    let places: HashMap<(String, usize), (f64, f64)> = std::fs::read_to_string(widths)
        .expect("the widths file is readable")
        .lines()
        .filter_map(|line| {
            let mut parts = line.split(' ');
            let key = (parts.next()?.to_owned(), parts.next()?.parse().ok()?);
            let width = parts.next()?.parse().ok()?;
            let top = parts.next().and_then(|top| top.parse().ok());
            Some((key, (width, top.unwrap_or(0.0))))
        })
        .collect();
    let jobs: Vec<(usize, usize, ThemeMode)> = pages()
        .iter()
        .enumerate()
        .filter(|(_, page)| only.as_ref().is_none_or(|only| only.contains(&page.slug())))
        .flat_map(|(at, page)| {
            (0..page.examples().len())
                .flat_map(move |index| [ThemeMode::Light, ThemeMode::Dark].map(|m| (at, index, m)))
        })
        .collect();
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).max(1));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(&job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    render(job, &places, Path::new(out));
                }
            });
        }
    });
}

fn render(
    (at, index, mode): (usize, usize, ThemeMode),
    places: &HashMap<(String, usize), (f64, f64)>,
    out: &Path,
) {
    let slug = pages()[at].slug();
    let (width, top) = places
        .get(&(slug.to_owned(), index))
        .copied()
        .unwrap_or((WIDTH, 0.0));
    // A whole page is as high as the window it was captured in.
    let height = if pages()[at].examples()[index].is_bleed() {
        catalog_shell::BLEED_HEIGHT
    } else {
        2400.0
    };
    let screen = render_with(
        RenderOptions::with_theme(THEME.get(mode))
            .window_size(width, height)
            .scale(1.),
        move || {
            catalog_shell::demo(&pages()[at].examples()[index]).style(
                style()
                    .margin_top(top)
                    .background(kivact_ui_basic::CARD)
                    .color(kivact_ui_basic::FOREGROUND),
            )
        },
    );
    screen.advance(ENTRANCE);
    // The official page opens these by itself; here a press on the trigger does.
    if let Some(&(_, _, trigger)) = OPENED
        .iter()
        .find(|&&(page, at, _)| page == slug && at == index)
    {
        screen.get_by_role(Role::Button, trigger).click();
        screen.advance(ENTRANCE);
    }
    let dir = out.join(slug);
    std::fs::create_dir_all(&dir).expect("the output directory is writable");
    let name = if mode == ThemeMode::Dark {
        "dark"
    } else {
        "light"
    };
    let file = |ext: &str| dir.join(format!("{name}-{index}.{ext}"));
    screen
        .screenshot()
        .save_png(file("png"))
        .expect("the picture is writable");
    std::fs::write(file("txt"), screen.accessibility_tree()).expect("the tree is writable");
}
