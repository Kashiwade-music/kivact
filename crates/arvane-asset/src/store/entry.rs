//! Role: Cache entry of the asset store: its state, derived variants and stamps.
//!
//! A cache entry and what it holds: the asset's state (pending, a raster
//! source, a parsed SVG, a failure), its derived variants (SVG rasters and
//! tinted copies), the stamps that order them for eviction, and the bytes
//! they count in the budget.
//!
//! Invariants:
//! - [`Entry::bytes_held`] is exactly what the store's byte count holds for
//!   the entry: `ENTRY_BYTES`, the encoded bytes the key keeps alive, the
//!   state's bytes (source pixels or the parsed tree's estimate) and every
//!   ready variant.
//! - A raster source whose pixels were evicted keeps its natural size and
//!   its animation timing, so layout never waits for a reload; the pixels
//!   come back when drawn.
//! - An animation's frames are one source: they are evicted and loaded
//!   again together, and a frame of a variant is keyed by its index.
//! - A raster source's evicted pixels are loaded again by its next draw;
//!   that load always lands, so an entry never stays `Reloading`. A reload
//!   that fails (the file changed or went) turns the entry `Failed` and
//!   reports the failure once, like a first load.

use std::collections::HashMap;
use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::Instant;

use kivact_types::Size;

use kivact_types::Asset;

use crate::error::{AssetError, AssetErrorKind};
use crate::pixels::{AssetImage, Crop, PixelSize, Tint};
use crate::read::FileVersion;
use crate::svg::Svg;

use super::image_state::{AnimationInfo, ImageState};
use crate::limits::ENTRY_BYTES;

/// When an item was last used: the frame (`None`: before the host's first
/// `AssetStore::begin_frame`) and a tick within it. Orders the LRU; the
/// frame also protects what the current and the previous frame used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Stamp {
    pub(crate) frame: Option<NonZeroU64>,
    pub(crate) tick: u64,
}

pub(crate) struct Entry {
    pub(crate) generation: u64,
    pub(crate) state: State,
    /// Encoded bytes the key keeps alive.
    pub(crate) retained: usize,
    /// The last `image` or `pixels` call for the asset.
    pub(crate) used: Stamp,
    pub(crate) variants: HashMap<VariantKey, Variant>,
}

pub(crate) enum State {
    /// The first load is in flight.
    Pending,
    /// A raster image: its natural size, where its pixels are, and its
    /// animation timing when it is an animation.
    Raster {
        natural: Size,
        residency: Residency,
        animation: Option<AnimationInfo>,
    },
    Vector {
        svg: Arc<Svg>,
        natural: Size,
    },
    /// The load failed; `recheck` says whether and when it is tried again.
    Failed {
        error: AssetError,
        recheck: Recheck,
    },
}

/// Where a raster source's pixels are.
pub(crate) enum Residency {
    /// In the cache: its frames (one for a still image, never none), and
    /// `drawn` is their last use.
    Resident {
        frames: Vec<AssetImage>,
        drawn: Stamp,
    },
    /// Evicted; the next draw loads them again.
    Evicted,
    /// A load brings them back. It always lands: the worker answers every
    /// job it is given (`Worker::submit`).
    Reloading,
}

/// Whether a failed asset is checked for a change.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Recheck {
    /// Never: a URL, embedded or shared bytes.
    Never,
    /// Once `at` passes; `version` is the file's version when it failed.
    Due { at: Instant, version: FileVersion },
    /// A check (on the worker) is in flight; `version` as for `Due`.
    Checking { version: FileVersion },
}

impl Recheck {
    /// How a failure (`error`) of `asset`, whose file was at `version`, is
    /// checked again: a file other than a URL from `at` on, anything else
    /// never.
    pub(crate) fn after(
        asset: &Asset,
        error: &AssetError,
        version: FileVersion,
        at: Instant,
    ) -> Self {
        match asset {
            Asset::Path(_) if error.kind() != AssetErrorKind::Url => Self::Due { at, version },
            _ => Self::Never,
        }
    }
}

/// What a derived raster is made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum VariantSource {
    /// Frame `0` of a still, or frame `n` of an animation, of a raster source.
    Frame(u32),
    /// An SVG at a device size, or the part `crop` of it.
    Svg { size: PixelSize, crop: Option<Crop> },
}

/// A derived raster: an SVG at a device size (or the part `crop` of it),
/// and/or a tinted copy, of one frame of a raster source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct VariantKey {
    pub(crate) source: VariantSource,
    /// The tint of the copy (`None`: untinted).
    pub(crate) tint: Option<Tint>,
}

impl VariantKey {
    /// The part of the image this variant covers.
    pub(crate) fn region(&self) -> crate::fit::Region {
        match self.source {
            VariantSource::Svg { size, crop } => Crop::region(crop, size),
            VariantSource::Frame(_) => crate::fit::Region::WHOLE,
        }
    }

    /// Same picture apart from tint and animation frame (`trim_tints` counts these together).
    pub(crate) fn same_shape(&self, other: &Self) -> bool {
        match (self.source, other.source) {
            (VariantSource::Frame(_), VariantSource::Frame(_)) => true,
            (VariantSource::Svg { size: a, crop: c }, VariantSource::Svg { size: b, crop: d }) => {
                a == b && c == d
            }
            _ => false,
        }
    }

    /// Whether the variant covers the whole image (not only a part of an SVG).
    pub(crate) fn is_whole(&self) -> bool {
        !matches!(self.source, VariantSource::Svg { crop: Some(_), .. })
    }
}

pub(crate) enum Variant {
    /// A raster in flight; `requested` is the last call that asked for it.
    Pending {
        requested: Stamp,
    },
    Ready {
        pixels: AssetImage,
        used: Stamp,
    },
    /// Larger than the whole budget; not asked for again.
    Rejected,
}

impl State {
    /// Bytes the state holds in the budget: its resident frames and its
    /// animation timing (which stays while the frames are evicted).
    pub(crate) fn bytes(&self) -> usize {
        match self {
            State::Raster {
                residency,
                animation,
                ..
            } => {
                let frames = match residency {
                    Residency::Resident { frames, .. } => frames_bytes(frames),
                    Residency::Evicted | Residency::Reloading => 0,
                };
                let timing = animation
                    .as_ref()
                    .map_or(0, |a| a.delays_ms.len() * std::mem::size_of::<u32>());
                frames + timing
            }
            State::Vector { svg, .. } => svg.bytes(),
            State::Pending | State::Failed { .. } => 0,
        }
    }
}

/// Bytes the resident frames of a raster source take.
pub(crate) fn frames_bytes(frames: &[AssetImage]) -> usize {
    frames.iter().map(AssetImage::bytes).sum()
}

impl Entry {
    /// A pending entry (its first load in flight).
    pub(crate) fn pending(generation: u64, retained: usize, used: Stamp) -> Entry {
        Entry {
            generation,
            state: State::Pending,
            retained,
            used,
            variants: HashMap::new(),
        }
    }

    /// Whether this is a failed file due for a check for a change (never a
    /// URL, never while a check is in flight).
    pub(crate) fn check_due(&self) -> bool {
        matches!(
            &self.state,
            State::Failed { recheck: Recheck::Due { at, .. }, .. } if Instant::now() >= *at
        )
    }

    pub(crate) fn state(&self) -> ImageState {
        match &self.state {
            State::Pending => ImageState::Pending,
            State::Raster { natural, .. } | State::Vector { natural, .. } => {
                ImageState::Ready { natural: *natural }
            }
            State::Failed { error, .. } => ImageState::Failed(error.clone()),
        }
    }

    /// Whether a job for this entry is still to land: its load, its reload,
    /// its check for a change or a raster.
    pub(crate) fn in_flight(&self) -> bool {
        let state = match &self.state {
            State::Pending => true,
            State::Raster { residency, .. } => matches!(residency, Residency::Reloading),
            State::Vector { .. } => false,
            State::Failed { recheck, .. } => matches!(recheck, Recheck::Checking { .. }),
        };
        state
            || self
                .variants
                .values()
                .any(|v| matches!(v, Variant::Pending { .. }))
    }

    /// Whether the entry holds only its metadata (no pixels, no variants,
    /// nothing in flight), so removing it loses no work but the load.
    pub(crate) fn is_idle(&self) -> bool {
        let busy = match &self.state {
            State::Pending => true,
            State::Raster { residency, .. } => !matches!(residency, Residency::Evicted),
            State::Vector { .. } => false,
            State::Failed { recheck, .. } => matches!(recheck, Recheck::Checking { .. }),
        };
        !busy
            && self
                .variants
                .values()
                .all(|v| matches!(v, Variant::Rejected))
    }

    /// Bytes this entry holds in the budget (see the module invariants).
    pub(crate) fn bytes_held(&self) -> usize {
        let variants: usize = self
            .variants
            .values()
            .map(|v| match v {
                Variant::Ready { pixels, .. } => pixels.bytes(),
                Variant::Pending { .. } | Variant::Rejected => 0,
            })
            .sum();
        ENTRY_BYTES + self.retained + self.state.bytes() + variants
    }
}
