//! Role: TextEngine: font registration, and cached measuring and shaping of text.

use crate::cache::{Cache, TextKeyRef};
use crate::error::{TextError, failure};
use crate::families::{FamilyChoice, FamilyResolution};
use crate::metrics::line_height;
use crate::{build, layouts, output, transform};
use arvane_protocol::RichText;
use kivact_types::shaped::FontSource;
use kivact_types::shaped::ShapedText;
use kivact_types::{ComputedTextStyle, TextDecoration, TextWrap};
use kivact_types::{Rect, TextAlign, TextCaret, TextMetrics, TextOverflow, TextTransform};
use parley::{
    Alignment, AlignmentOptions, FontContext, GenericFamily, LayoutContext, PositionedLayoutItem,
};
use std::sync::Arc;

/// Reusable font database and shaping scratch space, used on its owner's UI thread.
///
/// Each application owns an engine; there is no mutable global font state.
pub struct TextEngine {
    pub(super) cache: Cache,
    pub(crate) fonts: FontContext,
    pub(crate) layouts: LayoutContext<u32>,
    /// Whether the system fonts are joined into `fonts` yet.
    system: SystemFonts,
}

/// Where the engine's system fonts are.
enum SystemFonts {
    /// The engine never sees system fonts (`TextEngine::isolated`).
    Isolated,
    /// The scan may still run; the fonts registered meanwhile are kept to
    /// be registered again into the scanned collection.
    Pending {
        registered: Vec<parley::fontique::Blob<u8>>,
    },
    /// `fonts.collection` holds the system fonts.
    Joined,
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Ellipses kept before they are all forgotten.
const ELLIPSES: usize = 64;

/// The generic families an isolated engine maps to its own fonts.
const ISOLATED_GENERICS: [GenericFamily; 5] = [
    GenericFamily::SystemUi,
    GenericFamily::UiSansSerif,
    GenericFamily::SansSerif,
    GenericFamily::Serif,
    GenericFamily::Monospace,
];

impl TextEngine {
    /// An engine that sees the system fonts. Their scan starts now on a
    /// thread of its own; the first call that needs fonts waits for it.
    pub fn new() -> Self {
        crate::system_fonts::start_system_font_scan();
        Self {
            cache: Cache::default(),
            fonts: FontContext {
                collection: parley::fontique::Collection::new(
                    parley::fontique::CollectionOptions {
                        shared: false,
                        system_fonts: false,
                    },
                ),
                source_cache: parley::fontique::SourceCache::default(),
            },
            layouts: LayoutContext::new(),
            system: SystemFonts::Pending {
                registered: Vec::new(),
            },
        }
    }

    /// Creates an engine that never sees system fonts: only `fonts` exist,
    /// and they become every generic family (the system UI family `shape`
    /// falls back to included), so shaping and measurement are the same on
    /// every machine. Text none of them covers draws the missing glyph of
    /// the first font. Fonts registered later join the collection as usual.
    pub fn isolated(fonts: &[Arc<[u8]>]) -> Result<Self, kivact_types::Failure> {
        use parley::fontique::{Collection, CollectionOptions, SourceCache};
        let mut engine = Self {
            cache: Cache::default(),
            fonts: FontContext {
                collection: Collection::new(CollectionOptions {
                    shared: false,
                    system_fonts: false,
                }),
                source_cache: SourceCache::default(),
            },
            layouts: LayoutContext::new(),
            system: SystemFonts::Isolated,
        };
        let mut families = Vec::new();
        for bytes in fonts {
            let faces = engine
                .fonts
                .collection
                .register_fonts(parley::fontique::Blob::new(Arc::new(bytes.clone())), None);
            if faces.is_empty() {
                return Err(failure(TextError::InvalidFont));
            }
            for (family, _) in faces {
                if !families.contains(&family) {
                    families.push(family);
                }
            }
        }
        for generic in ISOLATED_GENERICS {
            engine
                .fonts
                .collection
                .set_generic_families(generic, families.iter().copied());
        }
        Ok(engine)
    }

    /// Registers a font file, sharing its bytes, and returns the discovered family names.
    ///
    /// Registration allows applications and headless tests to choose explicit fonts.
    pub fn register_font(
        &mut self,
        font: FontSource,
    ) -> Result<Vec<String>, kivact_types::Failure> {
        let blob = parley::fontique::Blob::new(Arc::clone(font.source()));
        let faces = self.fonts.collection.register_fonts(blob.clone(), None);
        if faces.is_empty() {
            return Err(failure(TextError::InvalidFont));
        }
        if matches!(self.system, SystemFonts::Isolated) {
            // An isolated engine has no system fallback: a font registered
            // later falls back for the generic families too, like the fonts
            // the engine started with.
            let mut added = Vec::new();
            for (family, _) in &faces {
                if !added.contains(family) {
                    added.push(*family);
                }
            }
            for generic in ISOLATED_GENERICS {
                let known: Vec<_> = self.fonts.collection.generic_families(generic).collect();
                let new = added.iter().copied().filter(|f| !known.contains(f));
                self.fonts.collection.append_generic_families(generic, new);
            }
        }
        if let SystemFonts::Pending { registered } = &mut self.system {
            registered.push(blob);
        }
        // A successful registration can change every answer computed from the fonts.
        self.cache = Cache::default();
        Ok(faces
            .into_iter()
            .filter_map(|(id, _)| self.fonts.collection.family_name(id).map(str::to_owned))
            .collect())
    }

    /// Registered and system font family names, sorted and unique, preserving case.
    /// Enumerated lazily and retained across cache release until successful registration.
    pub fn family_names(&mut self) -> Vec<String> {
        self.join_system_fonts();
        if let Some(names) = &self.cache.font_names {
            return names.clone();
        }
        let mut names: Vec<_> = self
            .fonts
            .collection
            .family_names()
            .map(str::to_owned)
            .collect();
        names.sort();
        names.dedup();
        self.cache.font_names = Some(names.clone());
        names
    }

    /// Whether a registered or system font has the family `name`, ignoring
    /// case. Answers remain cached until registration or cache release.
    pub fn has_family(&mut self, name: &str) -> bool {
        self.join_system_fonts();
        let key = name.to_lowercase();
        if let Some(found) = self.cache.families.get(&key) {
            return *found;
        }
        let found = self.fonts.collection.family_id(name).is_some();
        self.cache.families.insert(key, found);
        found
    }

    /// Join the system fonts into the collection, waiting for their scan,
    /// and register again the fonts registered before. The text caches go:
    /// the answers may change with the system fonts.
    pub(crate) fn join_system_fonts(&mut self) {
        let SystemFonts::Pending { registered } = &mut self.system else {
            return;
        };
        let registered = std::mem::take(registered);
        let mut collection = crate::system_fonts::collection();
        for blob in registered {
            collection.register_fonts(blob, None);
        }
        self.fonts.collection = collection;
        self.cache = Cache::default();
        self.system = SystemFonts::Joined;
    }

    /// Resolve a CSS family name: a family list or a quoted name is kept as
    /// written (shaping reads the list); `system-ui` and an empty name are
    /// the system UI font; `sans-serif`, `serif` and `monospace` are the
    /// first family of fontique's generic family, or the system UI font; any
    /// other name is that family when installed, else the system UI font,
    /// reported missing.
    pub fn resolve_family(&mut self, name: &str) -> FamilyResolution {
        self.join_system_fonts();
        let source = name.trim();
        let found = |choice| FamilyResolution {
            choice,
            missing: false,
        };
        if source.contains(',') || source.starts_with(['\'', '"']) {
            return found(FamilyChoice::Family(source.to_owned()));
        }
        if source.is_empty() {
            return found(FamilyChoice::SystemUi);
        }
        if let Some(generic) = crate::families::generic(source) {
            if matches!(generic, GenericFamily::SystemUi) {
                return found(FamilyChoice::SystemUi);
            }
            let collection = &mut self.fonts.collection;
            let first = collection.generic_families(generic).next();
            let name = first.and_then(|id| collection.family_name(id).map(str::to_owned));
            return found(name.map_or(FamilyChoice::SystemUi, FamilyChoice::Family));
        }
        if self.has_family(source) {
            return found(FamilyChoice::Family(source.to_owned()));
        }
        FamilyResolution {
            choice: FamilyChoice::SystemUi,
            missing: true,
        }
    }

    /// Release cached layouts, ellipses, loaded system font sources and
    /// shaping scratch when memory is short.
    ///
    /// Font discovery, registered bytes and the family-name snapshot remain.
    /// Returned glyph runs share their font sources and remain valid; later
    /// calls shape again and reload system sources as needed.
    pub fn release_caches(&mut self) {
        let font_names = self.cache.font_names.take();
        self.cache = Cache {
            font_names,
            ..Cache::default()
        };
        self.fonts.source_cache.prune(0, true);
        self.layouts = LayoutContext::new();
    }

    /// Measure a paragraph, caching successes and errors by text, style and width once the
    /// paragraph's shaping is reused (it was kept, or is one of the last few paragraphs shaped
    /// for the first time): a text measured only once leaves nothing in this cache, so a caller
    /// that measures a text once keeps the answer itself. Drawing-only properties are excluded
    /// from the measurement key.
    pub fn measure<'t>(
        &mut self,
        text: impl Into<RichText<'t>>,
        style: &ComputedTextStyle,
        max_width: Option<f64>,
    ) -> Result<TextMetrics, kivact_types::Failure> {
        let text = text.into();
        self.join_system_fonts();
        let key = TextKeyRef::new(text, style, max_width, false);
        if let Some(result) = self.cache.measured.get(&key) {
            return result.map_err(failure);
        }
        let (result, found) = self.measure_uncached(text, style, max_width);
        if found == layouts::Found::Kept {
            self.cache.measured.insert(key.to_owned(), result.clone());
        }
        result.map_err(failure)
    }

    /// Measures the extent `shape` would produce without building glyph runs or carets.
    ///
    /// A paragraph is shaped once per text and style (color and alignment
    /// aside): measuring or shaping it again at another width only breaks
    /// its lines again.
    ///
    /// Also returns whether the paragraph was kept (see [`layouts::Found`]); the
    /// cheap early answers are not kept.
    fn measure_uncached(
        &mut self,
        text: RichText<'_>,
        style: &ComputedTextStyle,
        max_width: Option<f64>,
    ) -> (Result<TextMetrics, TextError>, layouts::Found) {
        let height = match line_height(style, max_width) {
            Ok(height) => height,
            Err(error) => return (Err(error), layouts::Found::Shaped),
        };
        if text.text.is_empty() {
            return (Ok(TextMetrics::default()), layouts::Found::Shaped);
        }
        if !build::valid_spans(text.text, text.spans) {
            return (Err(TextError::InvalidSpans), layouts::Found::Shaped);
        }
        let ellipsis = self.ellipsis_for(text, style, max_width, height);
        let (layout, found) = layout_at(
            &mut self.cache.paragraphs,
            &mut self.fonts,
            &mut self.layouts,
            text,
            style,
            max_width,
            height,
        );
        let shaped = layout.lines().any(|line| {
            line.items()
                .any(|item| matches!(item, PositionedLayoutItem::GlyphRun(_)))
        });
        if !shaped
            && text
                .text
                .chars()
                .any(|character| !character.is_whitespace())
        {
            return (Err(TextError::MissingFont), found);
        }
        let plan = output::plan(layout, style, max_width, ellipsis.as_ref());
        let mut metrics = TextMetrics {
            size: plan.size,
            baseline: plan.baseline,
        };
        if let Some((top, bottom)) = plan.cap_edges(layout, style) {
            metrics.size.height = bottom - top;
            metrics.baseline -= top;
        }
        (Ok(metrics), found)
    }

    /// Shapes, wraps, and aligns text in logical pixels using actual font glyphs.
    /// Successes and errors are cached; repeated calls share the same `Arc`.
    /// Cache keys include drawing properties, width and whether carets are needed.
    pub fn shape<'t>(
        &mut self,
        text: impl Into<RichText<'t>>,
        style: &ComputedTextStyle,
        max_width: Option<f64>,
    ) -> Result<kivact_types::ShapedTextSnapshot, kivact_types::Failure> {
        self.join_system_fonts();
        self.shape_cached(text.into(), style, max_width, true)
            .map_err(failure)
    }

    /// [`TextEngine::shape`] for drawing only: the same size and glyph
    /// runs, without carets (`carets` is empty).
    pub fn shape_glyphs<'t>(
        &mut self,
        text: impl Into<RichText<'t>>,
        style: &ComputedTextStyle,
        max_width: Option<f64>,
    ) -> Result<kivact_types::ShapedTextSnapshot, kivact_types::Failure> {
        self.join_system_fonts();
        self.shape_cached(text.into(), style, max_width, false)
            .map_err(failure)
    }

    pub(crate) fn shape_cached(
        &mut self,
        text: RichText<'_>,
        style: &ComputedTextStyle,
        max_width: Option<f64>,
        carets: bool,
    ) -> Result<kivact_types::ShapedTextSnapshot, TextError> {
        let key = TextKeyRef::new(text, style, max_width, true).with_carets(carets);
        if let Some(result) = self.cache.shaped.get(&key) {
            return result;
        }
        let result = self
            .shape_with(text, style, max_width, carets)
            .map(kivact_types::ShapedTextSnapshot::new);
        self.cache.shaped.insert(key.to_owned(), result.clone());
        result
    }

    /// The ellipsis a paragraph cuts its lines with, shaped once per
    /// paragraph style; `None` when no line of it is cut.
    fn ellipsis_for(
        &mut self,
        text: RichText<'_>,
        style: &ComputedTextStyle,
        max_width: Option<f64>,
        height: f64,
    ) -> Option<output::Ellipsis> {
        if !style.ellipsizes() {
            return None;
        }
        let (layout, _) = layout_at(
            &mut self.cache.paragraphs,
            &mut self.fonts,
            &mut self.layouts,
            text,
            style,
            max_width,
            height,
        );
        if !output::needs_cut(layout, style, max_width) {
            return None;
        }
        let own = ComputedTextStyle {
            wrap: TextWrap::NoWrap,
            align: TextAlign::Start,
            overflow: TextOverflow::Clip,
            max_lines: None,
            transform: TextTransform::None,
            decoration: TextDecoration::default(),
            ..style.clone()
        };
        let key = layouts::Key::new(ELLIPSIS, &[], &own, height);
        if let Some(e) = self.cache.ellipses.get(&key) {
            return Some(e.clone());
        }
        let mut layout = build::shape_layout(
            &mut self.fonts,
            &mut self.layouts,
            ELLIPSIS,
            &[],
            &own,
            height,
        );
        layout.break_all_lines(None);
        let ellipsis = output::Ellipsis::of(&layout);
        if self.cache.ellipses.len() >= ELLIPSES {
            self.cache.ellipses.clear();
        }
        self.cache.ellipses.insert(key, ellipsis.clone());
        Some(ellipsis)
    }

    fn shape_with(
        &mut self,
        text: RichText<'_>,
        style: &ComputedTextStyle,
        max_width: Option<f64>,
        with_carets: bool,
    ) -> Result<ShapedText, TextError> {
        let height = line_height(style, max_width)?;
        if text.text.is_empty() {
            return Ok(empty_text(style, max_width, height, with_carets));
        }
        if !build::valid_spans(text.text, text.spans) {
            return Err(TextError::InvalidSpans);
        }
        let ellipsis = self.ellipsis_for(text, style, max_width, height);
        let (layout, _) = layout_at(
            &mut self.cache.paragraphs,
            &mut self.fonts,
            &mut self.layouts,
            text,
            style,
            max_width,
            height,
        );
        let alignment = match style.align {
            TextAlign::Start => Alignment::Start,
            TextAlign::Center => Alignment::Center,
            TextAlign::End => Alignment::End,
            TextAlign::Justify => Alignment::Justify,
        };
        layout.align(alignment, AlignmentOptions::default());
        let plan = output::plan(layout, style, max_width, ellipsis.as_ref());
        let drawn = output::draw(layout, style, text.spans, &plan, ellipsis.as_ref());
        if drawn.runs.is_empty()
            && text
                .text
                .chars()
                .any(|character| !character.is_whitespace())
        {
            return Err(TextError::MissingFont);
        }
        // Byte offsets of the layout's text (converted) in the caller's.
        let boundaries = transform::boundaries(text.text, style.transform);
        let lines = output::lines(layout, &plan, style.align == TextAlign::Justify, |range| {
            match &boundaries {
                Some(pairs) => {
                    transform::original(pairs, range.start)..transform::original(pairs, range.end)
                }
                None => range,
            }
        });
        let cluster_boundaries = cluster_boundaries(layout, text.text, style);
        let carets = if with_carets {
            // Offsets in the converted text (its case conversion).
            let (converted, _) = transform::apply(text.text, &[], style.transform);
            carets(layout, &crlf_as_one_break(&converted))
        } else {
            Vec::new()
        };
        let mut shaped = ShapedText {
            size: plan.size,
            runs: drawn.runs,
            carets,
            cluster_boundaries,
            baseline: plan.baseline,
            decorations: drawn.decorations,
            highlights: drawn.highlights,
            lines,
        };
        if let Some((top, bottom)) = plan.cap_edges(layout, style) {
            trim_capsize(&mut shaped, top, bottom);
        }
        Ok(shaped)
    }
}

fn trim_capsize(shaped: &mut ShapedText, top: f64, bottom: f64) {
    shaped.size.height = bottom - top;
    shaped.baseline -= top;
    for run in &mut shaped.runs {
        for glyph in &mut run.make_mut().glyphs {
            glyph.y -= top;
        }
    }
    for line in &mut shaped.lines {
        line.baseline -= top;
        line.rect.y -= top;
    }
    for caret in &mut shaped.carets {
        caret.rect.y -= top;
    }
    for decoration in &mut shaped.decorations {
        decoration.rect.y -= top;
    }
    for highlight in &mut shaped.highlights {
        highlight.rect.y -= top;
    }
}

/// The text "…" (U+2026) an ellipsis draws.
const ELLIPSIS: &str = "\u{2026}";

/// Caret rectangles at every scalar boundary of `text` in `layout`.
fn carets(layout: &parley::Layout<u32>, text: &str) -> Vec<TextCaret> {
    text.char_indices()
        .map(|(byte, _)| byte)
        .chain(std::iter::once(text.len()))
        .enumerate()
        .map(|(offset, byte)| {
            let bounds =
                parley::Cursor::from_byte_index(layout, byte, parley::Affinity::Downstream)
                    .geometry(layout, 1.0);
            TextCaret {
                offset: offset as u32,
                rect: Rect {
                    x: bounds.x0,
                    y: bounds.y0,
                    width: bounds.x1 - bounds.x0,
                    height: bounds.y1 - bounds.y0,
                },
            }
        })
        .collect()
}

/// The parley layout of `text` (not empty, valid spans) in `style`, shaped
/// once per text and style (`shaped`) and broken into lines at
/// `max_width`.
///
/// A text of white space alone is broken only at its line breaks: its
/// spaces hang past any width, as preserved white space does in CSS.
/// Parley would break a line after every space wider than the width (also
/// without wrapping, for the first space of a line) and end with an empty
/// line, so a blank line measured at a narrow width would be several lines
/// high.
fn layout_at<'a>(
    shaped: &'a mut layouts::Shaped,
    fonts: &mut FontContext,
    contexts: &mut LayoutContext<u32>,
    text: RichText<'_>,
    style: &ComputedTextStyle,
    max_width: Option<f64>,
    height: f64,
) -> (&'a mut parley::Layout<u32>, layouts::Found) {
    let key = layouts::Key::new(text.text, text.spans, style, height);
    let (layout, found) = shaped.get_or_insert(key, || {
        let (converted, spans) = transform::apply(text.text, text.spans, style.transform);
        let spans = crlf_spans(&converted, spans);
        let converted = crlf_as_one_break(&converted);
        build::shape_layout(fonts, contexts, &converted, &spans, style, height)
    });
    let blank = text.text.chars().all(char::is_whitespace);
    let width = max_width.map(|value| value as f32).filter(|_| !blank);
    layout.break_all_lines(width);
    if style.wrap == TextWrap::Balance
        && let Some(width) = width
    {
        balance(layout, width);
    }
    (layout, found)
}

/// The most lines [`balance`] evens out; browsers stop there too.
const MOST_BALANCED_LINES: usize = 6;

/// Break the lines of `layout`, already broken at `width`, again at the
/// narrowest width that gives no more of them (CSS `text-wrap: balance`).
/// The lines are still aligned in the whole `width`.
fn balance(layout: &mut parley::Layout<u32>, width: f32) {
    let lines = layout.len();
    if !(2..=MOST_BALANCED_LINES).contains(&lines) {
        return;
    }
    // No narrower than the longest word.
    let mut too_narrow = layout.calculate_content_widths().min.min(width);
    let mut enough = width;
    while enough - too_narrow > 1.0 {
        let middle = f32::midpoint(too_narrow, enough);
        layout.break_all_lines(Some(middle));
        if layout.len() > lines {
            too_narrow = middle;
        } else {
            enough = middle;
        }
    }
    let mut breaker = layout.break_lines();
    breaker.state_mut().set_layout_max_advance(enough);
    breaker.state_mut().set_line_max_advance(enough);
    while breaker.break_next().is_some() {
        breaker.set_prior_line_width(width);
    }
    breaker.finish();
}

/// Parley breaks a line at both CR and LF; a CR before LF becomes an
/// invisible zero width space so CRLF breaks once while every scalar keeps
/// its offset (and caret).
pub(super) fn crlf_as_one_break(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains("\r\n") {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 2);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(if c == '\r' && chars.peek() == Some(&'\n') {
            '\u{200B}'
        } else {
            c
        });
    }
    std::borrow::Cow::Owned(out)
}

/// Span ranges follow [`crlf_as_one_break`]. A CR before an LF grows from one
/// byte to three there, so every range after it moves by two bytes. Ranges
/// are in `text`, the layout is built on the normalized text.
pub(super) fn crlf_spans<'a>(
    text: &str,
    spans: std::borrow::Cow<'a, [arvane_protocol::ResolvedSpan]>,
) -> std::borrow::Cow<'a, [arvane_protocol::ResolvedSpan]> {
    if spans.is_empty() || !text.contains("\r\n") {
        return spans;
    }
    // Where each CR that precedes an LF ends.
    let crs: Vec<usize> = text
        .match_indices("\r\n")
        .map(|(at, _)| at + '\r'.len_utf8())
        .collect();
    let grown = '\u{200B}'.len_utf8() - '\r'.len_utf8();
    let normalized = |at: usize| at + crs.partition_point(|end| *end <= at) * grown;
    std::borrow::Cow::Owned(
        spans
            .into_owned()
            .into_iter()
            .map(|mut span| {
                span.range = normalized(span.range.start)..normalized(span.range.end);
                span
            })
            .collect(),
    )
}

/// Scalar boundaries at the starts of shaped visual clusters.
fn cluster_boundaries(
    layout: &parley::Layout<u32>,
    text: &str,
    style: &ComputedTextStyle,
) -> Vec<u32> {
    let (converted, _) = transform::apply(text, &[], style.transform);
    let converted = crlf_as_one_break(&converted);
    let scalar_bytes: Vec<usize> = converted
        .char_indices()
        .map(|(byte, _)| byte)
        .chain(std::iter::once(converted.len()))
        .collect();
    let mut cluster_boundaries = vec![0, (scalar_bytes.len() - 1) as u32];
    for line in layout.lines() {
        for run in line.runs() {
            for cluster in run.visual_clusters() {
                if !cluster.is_ligature_continuation() {
                    let byte = cluster.text_range().start;
                    cluster_boundaries.push(scalar_bytes.partition_point(|&at| at < byte) as u32);
                }
            }
        }
    }
    cluster_boundaries.sort_unstable();
    cluster_boundaries.dedup();
    cluster_boundaries
}

/// Preserve an empty paragraph's alignment and optional editing caret.
fn empty_text(
    style: &ComputedTextStyle,
    max_width: Option<f64>,
    height: f64,
    with_carets: bool,
) -> ShapedText {
    let x = match style.align {
        TextAlign::Start | TextAlign::Justify => 0.0,
        TextAlign::Center => max_width.unwrap_or(0.0) / 2.0,
        TextAlign::End => max_width.unwrap_or(0.0),
    };
    let caret = TextCaret {
        offset: 0,
        rect: Rect {
            x,
            y: 0.0,
            width: 1.0,
            height,
        },
    };
    ShapedText {
        carets: if with_carets { vec![caret] } else { Vec::new() },
        cluster_boundaries: vec![0],
        ..ShapedText::default()
    }
}

#[cfg(test)]
mod tests {
    //! Role: Tests of TextEngine font registration, measuring and shaping.

    use super::*;

    #[test]
    fn generic_and_quoted_family_names_resolve_without_reporting() {
        let font: Arc<[u8]> = Arc::from(&include_bytes!("../../arvane/assets/fonts/Tuffy.ttf")[..]);
        let mut engine = TextEngine::isolated(&[font]).expect("the test font is usable");
        assert_eq!(
            engine.resolve_family("system-ui").choice,
            FamilyChoice::SystemUi
        );
        assert!(!engine.resolve_family("\"Inter\", sans-serif").missing);
        assert!(engine.resolve_family("No Such Family").missing);
        assert!(matches!(
            engine.resolve_family("serif").choice,
            FamilyChoice::Family(_)
        ));
    }

    #[test]
    fn the_line_boxes_add_up_to_the_measured_height() {
        let font: Arc<[u8]> = Arc::from(&include_bytes!("../../arvane/assets/fonts/Tuffy.ttf")[..]);
        let mut engine = TextEngine::isolated(&[font]).expect("the test font is usable");
        let text = "A paragraph of text that wraps over several lines because it is wide.";
        for line_height in [
            kivact_types::LineHeight::Normal,
            kivact_types::LineHeight::Scale(0.95),
            kivact_types::LineHeight::Px(40.0),
        ] {
            let style = ComputedTextStyle {
                font_size: 34.0,
                line_height,
                ..ComputedTextStyle::default()
            };
            let shaped = engine.shape(text, &style, Some(200.0)).expect("shapes");
            let measured = engine.measure(text, &style, Some(200.0)).expect("measures");
            assert!(shaped.lines.len() > 1, "{line_height:?}");
            let sum: f64 = shaped.lines.iter().map(|l| l.line_box.height).sum();
            assert!(
                (sum - measured.size.height).abs() < 0.01,
                "{line_height:?}: {sum} != {}",
                measured.size.height
            );
        }
    }
}
