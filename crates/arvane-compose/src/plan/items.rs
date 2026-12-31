//! Role: Items of a layer drawn into a destination: rasters, externals, shaders, clips.

use std::borrow::Cow;

use arvane_protocol::{ExternalItem, LayerItem, LayerKey, PieceKey, RenderScene, ShaderItem};
use kivact_types::Composite;
use kivact_types::Matrix4;
use kivact_types::geometry::{Rect, Size};
use kivact_types::pixel::BlendMode;
use kivact_types::scene::Outline;

use super::bounds::{intersect, mapped_bounds};
use super::builder::Builder;
use super::frame::{Dest, ItemCtx, coverage_scene, pixel_clip, px_map, wrapped};
use super::ops::{Cover, DrawOp, Op, PlanError, Sampling, Scissor, ShaderOp, Source};
use crate::cache::{ChunkKey, ChunkRole};

impl<'a> Builder<'a> {
    /// Draw every item of `cx` in order.
    pub(super) fn emit_items(&mut self, cx: &ItemCtx<'a>) -> Result<(), PlanError> {
        for item in cx.items {
            match item {
                LayerItem::Raster { scene, key } => self.emit_raster(cx, scene, *key)?,
                LayerItem::External(external) => self.emit_external(cx, external)?,
                LayerItem::Shader(shader) => self.emit_shader(cx, shader)?,
                LayerItem::Layer { index, clips, key } => {
                    self.emit_child(cx, *index, clips, *key)?
                }
            }
        }
        Ok(())
    }

    /// Raster a Vello scene into its chunk and draw the chunk into the destination.
    fn emit_raster(
        &mut self,
        cx: &ItemCtx<'a>,
        scene: &'a RenderScene,
        piece: PieceKey,
    ) -> Result<(), PlanError> {
        let key = ChunkKey {
            layer: cx.layer.key,
            role: ChunkRole::Content(piece),
        };
        let Some(cell) = self.chunk(
            key,
            Cow::Borrowed(scene),
            cx.grid,
            &cx.to_win,
            cx.cache_chunks,
            Some(cx.layer.content_version),
        )?
        else {
            return Ok(());
        };
        let cell_grid = cx.grid.cell(cell);
        let (Some(polygon), Some(map)) = (
            cx.dest.to.flatten().map_rect(cell_grid.rect()),
            px_map(&cx.dest.to, &cell_grid.to_px()),
        ) else {
            return Ok(());
        };
        self.ops.push(Op::Draw(DrawOp {
            target: cx.dest.target,
            source: Source::Chunk(key),
            polygon,
            split_edges: Vec::new(),
            map,
            opacity: 1.0,
            blend: BlendMode::Normal,
            composite: Composite::SourceOver,
            sampling: Sampling::Smooth,
            cover: cx.dest.cover,
            scissor: Scissor::Off,
        }));
        Ok(())
    }

    /// Draw an external frame, clipped by its clips.
    fn emit_external(
        &mut self,
        cx: &ItemCtx<'a>,
        external: &'a ExternalItem,
    ) -> Result<(), PlanError> {
        let cover = self.cover(cx, &external.clips, external.key)?;
        let h = Matrix4::from_affine(external.transform)
            .then(cx.dest.to)
            .flatten();
        let (Some(polygon), Some(map)) = (h.map_rect(external.rect), h.invert()) else {
            return Ok(());
        };
        self.ops.push(Op::Draw(DrawOp {
            target: cx.dest.target,
            source: Source::External {
                frame: external.frame,
                cpu: external.cpu.as_ref(),
                source: external.source,
            },
            polygon,
            split_edges: Vec::new(),
            map,
            opacity: external.opacity,
            blend: BlendMode::Normal,
            composite: Composite::SourceOver,
            sampling: Sampling::nearest(external.pixelated),
            cover,
            scissor: Scissor::Off,
        }));
        Ok(())
    }

    /// Plan a shader: its coverage and fallback chunks, and the shader op.
    fn emit_shader(&mut self, cx: &ItemCtx<'a>, shader: &'a ShaderItem) -> Result<(), PlanError> {
        let coverage = ChunkKey {
            layer: cx.layer.key,
            role: ChunkRole::Coverage(shader.key),
        };
        let fallback = ChunkKey {
            layer: cx.layer.key,
            role: ChunkRole::Fallback(shader.key),
        };
        self.chunk(
            coverage,
            Cow::Owned(wrapped(&shader.coverage, shader.transform)),
            cx.grid,
            &cx.to_win,
            cx.cache_chunks,
            None,
        )?;
        self.chunk(
            fallback,
            Cow::Owned(wrapped(&shader.fallback, shader.transform)),
            cx.grid,
            &cx.to_win,
            cx.cache_chunks,
            None,
        )?;
        let h = Matrix4::from_affine(shader.transform)
            .then(cx.dest.to)
            .flatten();
        let (Some(polygon), Some(map), Some(fallback_map)) = (
            h.map_rect(shader.rect),
            h.invert(),
            px_map(&cx.dest.to, &cx.grid.to_px()),
        ) else {
            return Ok(());
        };
        self.ops.push(Op::Shader(ShaderOp {
            target: cx.dest.target,
            shader: &shader.shader,
            polygon,
            map,
            size: Size::new(shader.rect.width, shader.rect.height),
            px_per_unit: h.max_scale(shader.rect),
            coverage,
            fallback,
            fallback_map,
            opacity: shader.opacity,
            scissor: Scissor::Off,
        }));
        Ok(())
    }

    /// Plan a child layer drawn into the destination, under its clips.
    fn emit_child(
        &mut self,
        cx: &ItemCtx<'a>,
        index: u32,
        clips: &'a [Outline],
        piece: PieceKey,
    ) -> Result<(), PlanError> {
        let child = self.layer(index)?;
        let cover = self.cover(cx, clips, piece)?;
        if child.backface == kivact_types::paint::BackfaceVisibility::Hidden
            && child.transform.shows_back()
        {
            return Ok(());
        }
        let to_child = child.transform.then(cx.dest.to);
        let win_child = child.transform.then(cx.to_win);
        let dest = Dest {
            target: cx.dest.target,
            to: to_child,
            extent: cx.dest.extent.clipped(clips, &cx.dest.to),
            cover,
        };
        let mark = self.damage.len();
        self.emit_layer(index, dest, win_child, clips)?;
        self.clip_damage(mark, child.key, clips, &cx.to_win);
        Ok(())
    }

    /// Cut the damage since `mark`, which the child layer `key` and its descendants caused, to the
    /// window px its `clips` (in the space `to_win` maps) leave now or left in the last frame.
    fn clip_damage(&mut self, mark: usize, key: LayerKey, clips: &[Outline], to_win: &Matrix4) {
        if !self.cacheable() {
            return;
        }
        let shown = clips
            .iter()
            .filter_map(|clip| mapped_bounds(to_win, clip.bounds()))
            .reduce(|a, b| intersect(a, b).unwrap_or_default());
        let Some(record) = self.layer_records.iter_mut().rev().find(|(k, _)| *k == key) else {
            return;
        };
        record.1.shown = shown;
        let before = self.cache.layer(&key).map(|record| record.shown);
        let reach = match (shown, before) {
            (Some(now), Some(Some(before))) => now.union(before),
            (Some(now), None) => now,
            // It is not clipped, or was not in the last frame.
            (None, _) | (_, Some(None)) => return,
        };
        let cut: Vec<Rect> = self
            .damage
            .drain(mark..)
            .filter_map(|rect| intersect(rect, reach))
            .collect();
        self.damage.extend(cut);
    }

    /// What `clips`, the clips of the item `piece` of the layer, leave of the item: pixels of the
    /// layer's grid, or a coverage chunk on it. Without clips, what the layer's own clips leave.
    fn cover(
        &mut self,
        cx: &ItemCtx<'a>,
        clips: &[Outline],
        piece: PieceKey,
    ) -> Result<Cover, PlanError> {
        if clips.is_empty() {
            return Ok(cx.dest.cover);
        }
        if let Some(pixels) = pixel_clip(clips, &cx.grid) {
            return Ok(Cover::Pixels(pixels));
        }
        let key = ChunkKey {
            layer: cx.layer.key,
            role: ChunkRole::Clip(piece),
        };
        let scene = coverage_scene(clips, cx.grid.rect());
        self.chunk(
            key,
            Cow::Owned(scene),
            cx.grid,
            &cx.to_win,
            cx.cache_chunks,
            None,
        )?;
        Ok(Cover::Chunk(key))
    }
}
