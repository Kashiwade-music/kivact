//! Role: Runs one frame's plan on the GPU: targets, chunks, ops and exports.
//!
//! The operations of the plan are recorded in order by the process modules
//! (`draw`, `filters`, `graph`, `mask`, `shader`); this module allocates the
//! frame's textures, rasters its chunks and submits it.

use super::external::{self, ExternalPass};
use super::filters::FilterGeometry;
use super::pass::{CLEAR, Drawn, FrameTextures, view, with_pass};
use super::state::GpuContext;
use super::targets::{self, Pool};
use crate::RenderError;
use crate::cache::{CacheIndex, ChunkKey, ChunkRecord, LayerRecord};
use crate::plan::{
    self, ChunkTask, Op, Plan, PlannedExport, Redraw, TargetKind, TargetSpec, area, union_px,
};
use arvane_protocol::{Composition, FrameReport, LayerKey, PixelRect};
use arvane_render::{Canvas, GpuFrameRaster, GpuRaster};
use kivact_types::export::{ExportedFrame, FrameStats};
use kivact_types::geometry::Point;
use std::collections::HashMap;

/// What drawing a frame's operations and sending its exports produced: the exported frames, the external frames missed, and the sinks whose GPU frame waits for a slot.
type DrawOutcome = (
    Vec<ExportedFrame>,
    Vec<kivact_types::ExternalFrame>,
    Vec<kivact_types::ids::DrawableId>,
);

/// The records and output of one planned frame, before the cache keeps them.
pub(super) struct Records {
    pub(super) frame: u64,
    pub(super) chunks: Vec<(ChunkKey, ChunkRecord)>,
    pub(super) forgets: Vec<ChunkKey>,
    pub(super) layers: Vec<(LayerKey, LayerRecord)>,
}

impl GpuContext {
    /// Plan and draw one frame of `composition` at `size` px and `scale`.
    /// The output stays in the returned texture until the caller gives it back.
    pub(super) fn draw_frame(
        &mut self,
        composition: &Composition,
        size: (u32, u32),
        scale: f64,
    ) -> Result<Drawn, RenderError> {
        self.gpu.check()?;
        let cache = std::mem::take(&mut self.cache);
        match self.draw_planned(composition, size, scale, &cache) {
            Ok((drawn, records)) => {
                let mut cache = cache;
                cache.store(
                    records.frame,
                    records.chunks,
                    records.layers,
                    &records.forgets,
                );
                self.cache = cache;
                self.prune();
                Ok(drawn)
            }
            Err(error) => {
                self.release_caches();
                Err(error)
            }
        }
    }

    /// Drop the chunk and surface textures no record of the cache names.
    fn prune(&mut self) {
        let cache = &self.cache;
        self.chunks.retain(|key, _| cache.keeps_chunk(key));
        self.kept.retain(|key, _| cache.keeps_layer(key));
    }

    /// Plan one frame against `cache`, draw it, and return the output with the records to store.
    fn draw_planned(
        &mut self,
        composition: &Composition,
        size: (u32, u32),
        scale: f64,
        cache: &CacheIndex,
    ) -> Result<(Drawn, Records), RenderError> {
        let plan = plan::build(composition, size, scale, cache, true)
            .map_err(|error| RenderError::InvalidComposition(error.message))?;
        if plan.targets.len() > plan::INLINE_TARGET_LIMIT {
            return Err(RenderError::GpuLimit(format!(
                "{} targets in one frame",
                plan.targets.len()
            )));
        }
        let limit = self.gpu.device.limits().max_texture_dimension_2d;
        if plan
            .targets
            .iter()
            .any(|t| t.size.0 > limit || t.size.1 > limit)
        {
            return Err(RenderError::GpuLimit(format!(
                "a target is larger than {limit} px"
            )));
        }
        let Plan {
            targets,
            chunks,
            ops,
            exports,
            chunk_records,
            chunk_forgets,
            layer_records,
            frame,
            mut stats,
            ..
        } = plan;
        let mut textures = self.allocate(&targets)?;
        raster_chunks(
            &mut self.gpu.raster.borrow_mut(),
            &self.gpu.device,
            &self.gpu.queue,
            &mut self.chunks,
            &mut self.pool,
            &chunks,
            &mut stats,
        )?;
        self.gpu.check()?;
        let frames = external_frames(&ops);
        let mut external = std::mem::take(&mut *self.gpu.external.borrow_mut());
        let result = self.draw_ops(
            &mut external,
            &frames,
            &ops,
            &mut textures,
            &exports,
            composition,
        );
        *self.gpu.external.borrow_mut() = external;
        let (exported, missed, pending) = result?;
        let output = self.finish_targets(&targets, textures);
        let report = FrameReport {
            exports: exported,
            missed,
            shader_failures: std::mem::take(&mut self.shader_failures),
            shader_fallback: false,
            pending_exports: pending,
            stats,
        };
        let records = Records {
            frame,
            chunks: chunk_records,
            forgets: chunk_forgets,
            layers: layer_records,
        };
        Ok((Drawn { output, report }, records))
    }

    /// Acquire the external frames, draw the operations, submit, and send the exports.
    /// Returns the exported frames, the external frames that were missed and the sinks whose export waits.
    fn draw_ops(
        &mut self,
        external: &mut external::External,
        frames: &[kivact_types::ExternalFrame],
        ops: &[Op<'_>],
        textures: &mut Vec<wgpu::Texture>,
        exports: &[PlannedExport],
        composition: &Composition,
    ) -> Result<DrawOutcome, RenderError> {
        let pass = ExternalPass::begin(external, frames)?;
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Arvane compositor frame"),
            });
        let frame = FrameTextures {
            targets: std::mem::take(textures),
            external: pass.frame(),
        };
        let recorded = self.record_ops(&mut encoder, ops, &frame);
        let FrameTextures { targets, .. } = frame;
        *textures = targets;
        let submitted = pass.submit();
        self.gpu.queue.submit([encoder.finish()]);
        submitted.finish()?;
        recorded?;
        let (exported, pending) = self.send_exports(exports, composition, textures)?;
        self.gpu.check()?;
        Ok((exported, external.take_missed(), pending))
    }

    /// Record every operation of the plan, in order.
    fn record_ops(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        ops: &[Op<'_>],
        frame: &FrameTextures<'_>,
    ) -> Result<(), RenderError> {
        // The output starts transparent; the plan clears only the targets it draws into.
        with_pass(encoder, &view(frame.target(0)?), CLEAR, |_| {});
        for op in ops {
            match op {
                Op::Clear { target, rect } => self.record_clear(encoder, *target, *rect, frame)?,
                // The plan makes copies only for the CPU (`patch_output`).
                Op::Copy { .. } => {
                    return Err(RenderError::InvalidComposition(
                        "a copy op on the GPU".into(),
                    ));
                }
                Op::Draw(draw) => self.record_draw(encoder, draw, frame)?,
                Op::Filter {
                    input,
                    output,
                    filter,
                    px_per_unit,
                    origin,
                    bounds,
                } => self.record_filter(
                    encoder,
                    *input,
                    *output,
                    filter,
                    FilterGeometry {
                        px_per_unit: *px_per_unit,
                        origin: *origin,
                        bounds: *bounds,
                    },
                    frame,
                )?,
                Op::Mask { target, masks } => self.record_mask(encoder, *target, masks, frame)?,
                Op::Clip { target, coverage } => {
                    self.record_clip(encoder, *target, *coverage, frame)?
                }
                Op::Shader(shader) => self.record_shader(encoder, shader, frame)?,
            }
        }
        Ok(())
    }

    /// Clear a target, or a rectangle of it, to transparent.
    fn record_clear(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: u32,
        rect: Option<arvane_protocol::PixelRect>,
        frame: &FrameTextures<'_>,
    ) -> Result<(), RenderError> {
        let view = view(frame.target(target)?);
        match rect {
            None => with_pass(encoder, &view, CLEAR, |_| {}),
            Some(r) => with_pass(encoder, &view, wgpu::LoadOp::Load, |pass| {
                pass.set_pipeline(&self.gpu.pipelines.clear);
                pass.set_scissor_rect(r.x, r.y, r.width, r.height);
                pass.draw(0..3, 0..1);
            }),
        }
        Ok(())
    }

    /// Make the textures of the plan's targets: pooled, or kept from earlier frames.
    fn allocate(&mut self, specs: &[TargetSpec]) -> Result<Vec<wgpu::Texture>, RenderError> {
        let mut out = Vec::with_capacity(specs.len());
        for spec in specs {
            let texture = match spec.kind {
                TargetKind::Temp => self.pool.take(&self.gpu.device, spec.size),
                TargetKind::Kept { key, reuse, .. } => match self.kept.remove(&key) {
                    Some(texture) if (texture.width(), texture.height()) == spec.size => texture,
                    Some(texture) => {
                        if reuse {
                            return Err(RenderError::Backend(
                                "a reused surface changed size".into(),
                            ));
                        }
                        self.pool.give(texture);
                        targets::target(&self.gpu.device, spec.size)
                    }
                    None if reuse => {
                        return Err(RenderError::Backend("a reused surface is missing".into()));
                    }
                    None => targets::target(&self.gpu.device, spec.size),
                },
            };
            out.push(texture);
        }
        Ok(out)
    }

    /// Give the frame's textures back: kept surfaces to their layers, the rest to the pool.
    /// Returns the output texture (target 0).
    fn finish_targets(
        &mut self,
        specs: &[TargetSpec],
        textures: Vec<wgpu::Texture>,
    ) -> wgpu::Texture {
        let mut output = None;
        for (index, (spec, texture)) in specs.iter().zip(textures).enumerate() {
            match spec.kind {
                TargetKind::Kept { key, .. } => {
                    if let Some(old) = self.kept.insert(key, texture) {
                        self.pool.give(old);
                    }
                }
                TargetKind::Temp if index == 0 => output = Some(texture),
                TargetKind::Temp => self.pool.give(texture),
            }
        }
        output.unwrap_or_else(|| targets::target(&self.gpu.device, (0, 0)))
    }
}

/// The external frames the operations read, in order.
fn external_frames(ops: &[Op<'_>]) -> Vec<kivact_types::ExternalFrame> {
    ops.iter()
        .filter_map(|op| match op {
            Op::Draw(draw) => match &draw.source {
                plan::Source::External { frame, .. } => Some(*frame),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Raster every chunk task of one frame inside one GPU raster frame.
fn raster_chunks(
    raster: &mut GpuRaster,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    chunks: &mut HashMap<ChunkKey, wgpu::Texture>,
    pool: &mut Pool,
    tasks: &[ChunkTask<'_>],
    stats: &mut FrameStats,
) -> Result<(), RenderError> {
    raster.frame(device, queue, |frame| -> Result<(), RenderError> {
        for task in tasks {
            raster_chunk(frame, device, queue, chunks, pool, task, stats)?;
        }
        Ok(())
    })
}

/// Raster one chunk with one submission (vello_hybrid writes its buffers
/// through the queue for every render, so renders are not batched into one
/// encoder).
fn raster_chunk(
    frame: &mut GpuFrameRaster<'_>,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    chunks: &mut HashMap<ChunkKey, wgpu::Texture>,
    pool: &mut Pool,
    task: &ChunkTask<'_>,
    stats: &mut FrameStats,
) -> Result<(), RenderError> {
    let (w, h) = task.size;
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("Arvane chunk raster"),
    });
    let kept = chunks
        .remove(&task.key)
        .map(|texture| ((texture.width(), texture.height()), texture));
    let (texture, rects) = match (&task.redraw, kept) {
        (Redraw::Rects(rects), Some((size, texture))) if size == task.size => (texture, rects),
        (Redraw::Moved { was, by, rects }, Some((size, before))) if size == *was => {
            let texture = targets::target(device, (w, h));
            copy_moved(&mut encoder, &before, &texture, *by);
            (texture, rects)
        }
        // A fresh chunk is rastered whole: its texture is cleared whole either way.
        (_, kept) => {
            let texture = match kept {
                Some((size, texture)) if size == task.size => texture,
                _ => targets::target(device, (w, h)),
            };
            let canvas = canvas(task.origin, task.scale, (w, h))?;
            let keep = task.keep(&[task.whole()]);
            frame.raster(&mut encoder, &task.scene, canvas, &view(&texture), &keep)?;
            queue.submit([encoder.finish()]);
            stats.pixels_rastered += u64::from(w) * u64::from(h);
            stats.chunks_rastered += 1;
            chunks.insert(task.key, texture);
            return Ok(());
        }
    };
    let patch = raster_rects(frame, device, &mut encoder, pool, task, rects, &texture)?;
    queue.submit([encoder.finish()]);
    if let Some(patch) = patch {
        pool.give(patch);
    }
    stats.pixels_rastered += rects.iter().map(area).sum::<u64>();
    stats.chunks_rastered += 1;
    chunks.insert(task.key, texture);
    Ok(())
}

/// Raster the chunk px `rects` of `task` into `texture`: one render of the commands that reach
/// them, into a pooled texture of their bounding box, of which only the rects are copied. What lies
/// between distant changes is not encoded. Returns the pooled texture, in use until the submission.
fn raster_rects(
    frame: &mut GpuFrameRaster<'_>,
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    pool: &mut Pool,
    task: &ChunkTask<'_>,
    rects: &[PixelRect],
    texture: &wgpu::Texture,
) -> Result<Option<wgpu::Texture>, RenderError> {
    let Some(b) = union_px(rects) else {
        return Ok(None);
    };
    let origin = Point::new(
        task.origin.x + f64::from(b.x) / task.scale,
        task.origin.y + f64::from(b.y) / task.scale,
    );
    let patch = pool.take(device, (b.width, b.height));
    let canvas = canvas(origin, task.scale, (b.width, b.height))?;
    let keep = task.keep(rects);
    frame.raster(encoder, &task.scene, canvas, &view(&patch), &keep)?;
    for r in rects {
        copy(
            encoder,
            (&patch, (r.x - b.x, r.y - b.y)),
            (texture, (r.x, r.y)),
            (r.width, r.height),
        );
    }
    Ok(Some(patch))
}

/// Copy the pixels `before` and `now` share, where px `p` of `now` is px `p + by` of `before`.
fn copy_moved(
    encoder: &mut wgpu::CommandEncoder,
    before: &wgpu::Texture,
    now: &wgpu::Texture,
    by: (i64, i64),
) {
    // The start before and now, and the length, along one axis.
    let along = |by: i64, before: u32, now: u32| {
        let start = (-by).max(0);
        let end = i64::from(now).min(i64::from(before) - by);
        // The common pixels lie in both textures, whose px are `u32`.
        (start < end).then(|| ((start + by) as u32, start as u32, (end - start) as u32))
    };
    if let (Some((from_x, x, width)), Some((from_y, y, height))) = (
        along(by.0, before.width(), now.width()),
        along(by.1, before.height(), now.height()),
    ) {
        copy(
            encoder,
            (before, (from_x, from_y)),
            (now, (x, y)),
            (width, height),
        );
    }
}

/// Copy `size` px at a px of one texture to a px of another.
fn copy(
    encoder: &mut wgpu::CommandEncoder,
    from: (&wgpu::Texture, (u32, u32)),
    to: (&wgpu::Texture, (u32, u32)),
    size: (u32, u32),
) {
    fn at((texture, (x, y)): (&wgpu::Texture, (u32, u32))) -> wgpu::TexelCopyTextureInfo<'_> {
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d { x, y, z: 0 },
            aspect: wgpu::TextureAspect::All,
        }
    }
    encoder.copy_texture_to_texture(
        at(from),
        at(to),
        wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
    );
}

/// The raster canvas of `size` device px at `origin`.
fn canvas(origin: Point, scale: f64, size: (u32, u32)) -> Result<Canvas, RenderError> {
    let w = u16::try_from(size.0).map_err(|_| RenderError::InvalidSize)?;
    let h = u16::try_from(size.1).map_err(|_| RenderError::InvalidSize)?;
    Ok(Canvas {
        origin,
        scale,
        size: (w, h),
    })
}
