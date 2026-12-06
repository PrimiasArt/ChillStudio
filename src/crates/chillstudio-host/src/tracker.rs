// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 PrimiasArt and ChillStudio contributors

//! Hybrid AI + Coarse-to-Fine Patch Motion Tracker (`Motion Track`).
//!
//! Pins Stickers (`Shape` / custom cutout images), Titles (`Text`), or PiP
//! overlays to moving faces, hands, vehicles, or objects in an underlying video
//! clip. Seeds a reference template patch at the current playhead frame so the
//! overlay stays pixel-exact where the editor placed it, tracks both forward
//! and backward with sub-pixel parabolic refinement + compiled-in person-mask
//! scale estimation, smooths jitter via zero-phase binomial filtering, and
//! emits [`Command`] keyframes for [`KeyProperty::OffsetX`],
//! [`KeyProperty::OffsetY`], and [`KeyProperty::Scale`].

use chillstudio_core::frame::{BYTES_PER_PIXEL, Frame};
use chillstudio_core::time::{FrameRate, Rational};
use chillstudio_media::{DecodeOptions, Decoder, FrameSource};
use chillstudio_project::Command;
use chillstudio_project::model::{KeyEase, KeyProperty};
use chillstudio_vision::{MODEL_SIZE, Segmenter};

/// One tracked trajectory sample normalized to `[0.0, 1.0]` of the tracked span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackSample {
    /// Normalized position (`0.0..=1.0`) within the tracked overlap span.
    pub at: f64,
    /// Horizontal center offset (`-0.5..=0.5`) matching [`chillstudio_project::model::Clip::offset_x`].
    pub offset_x: f64,
    /// Vertical center offset (`-0.5..=0.5`) matching [`chillstudio_project::model::Clip::offset_y`].
    pub offset_y: f64,
    /// Relative scale multiplier (`1.0` at the reference frame).
    pub scale_ratio: f64,
}

#[derive(Clone)]
struct PlanarFrame {
    w: usize,
    h: usize,
    /// Packed `[R, G, B, Luma]` per pixel in `0.0..=1.0`.
    ch: Vec<[f32; 4]>,
}

impl PlanarFrame {
    fn from_frame(frame: &Frame) -> Option<Self> {
        let w = frame.width() as usize;
        let h = frame.height() as usize;
        let px = frame.pixels();
        if w < 24 || h < 24 || px.len() < w * h * BYTES_PER_PIXEL {
            return None;
        }
        let mut ch = Vec::with_capacity(w * h);
        for i in 0..(w * h) {
            let base = i * BYTES_PER_PIXEL;
            let r = f32::from(px[base]) * (1.0 / 255.0);
            let g = f32::from(px[base + 1]) * (1.0 / 255.0);
            let b = f32::from(px[base + 2]) * (1.0 / 255.0);
            let lum = 0.299 * r + 0.587 * g + 0.114 * b;
            ch.push([r, g, b, lum]);
        }
        Some(Self { w, h, ch })
    }

    #[inline]
    fn get_clamped(&self, x: isize, y: isize) -> [f32; 4] {
        let cx = x.clamp(0, (self.w - 1) as isize) as usize;
        let cy = y.clamp(0, (self.h - 1) as isize) as usize;
        self.ch[cy * self.w + cx]
    }
}

const PATCH_R: isize = 8;
const PATCH_SIDE: usize = (2 * PATCH_R + 1) as usize;
const PATCH_LEN: usize = PATCH_SIDE * PATCH_SIDE;

fn extract_patch(plane: &PlanarFrame, cx: f64, cy: f64) -> [[f32; 4]; PATCH_LEN] {
    let ix = cx.round() as isize;
    let iy = cy.round() as isize;
    let mut out = [[0.0f32; 4]; PATCH_LEN];
    let mut mean_lum = 0.0f32;
    let mut k = 0;
    for dy in -PATCH_R..=PATCH_R {
        for dx in -PATCH_R..=PATCH_R {
            let p = plane.get_clamped(ix + dx, iy + dy);
            out[k] = p;
            mean_lum += p[3];
            k += 1;
        }
    }
    mean_lum /= PATCH_LEN as f32;
    for item in &mut out {
        item[3] -= mean_lum;
    }
    out
}

fn patch_cost(plane: &PlanarFrame, tpl: &[[f32; 4]; PATCH_LEN], ix: isize, iy: isize) -> f32 {
    let mut cand_mean = 0.0f32;
    let mut cand = [[0.0f32; 4]; PATCH_LEN];
    let mut k = 0;
    for dy in -PATCH_R..=PATCH_R {
        for dx in -PATCH_R..=PATCH_R {
            let p = plane.get_clamped(ix + dx, iy + dy);
            cand[k] = p;
            cand_mean += p[3];
            k += 1;
        }
    }
    cand_mean /= PATCH_LEN as f32;
    let mut err = 0.0f32;
    for (c_px, t_px) in cand.iter().zip(tpl.iter()) {
        let dl = (c_px[3] - cand_mean) - t_px[3];
        let dr = c_px[0] - t_px[0];
        let dg = c_px[1] - t_px[1];
        let db = c_px[2] - t_px[2];
        err += dl * dl * 2.2 + (dr * dr + dg * dg + db * db) * 0.45;
    }
    err / (PATCH_LEN as f32)
}

fn match_step(
    plane: &PlanarFrame,
    tpl: &[[f32; 4]; PATCH_LEN],
    pred_x: f64,
    pred_y: f64,
) -> (f64, f64, f32) {
    let margin = PATCH_R + 2;
    let min_x = margin;
    let max_x = (plane.w as isize - 1 - margin).max(min_x);
    let min_y = margin;
    let max_y = (plane.h as isize - 1 - margin).max(min_y);

    let px = (pred_x.round() as isize).clamp(min_x, max_x);
    let py = (pred_y.round() as isize).clamp(min_y, max_y);

    // Stage 1: Coarse 3-pixel grid search over +-36 pixels (~+-14% of frame per step).
    let search_r: isize = 36;
    let mut best_x = px;
    let mut best_y = py;
    let mut best_cost = patch_cost(plane, tpl, px, py);

    let mut dy = -search_r;
    while dy <= search_r {
        let cy = (py + dy).clamp(min_y, max_y);
        let mut dx = -search_r;
        while dx <= search_r {
            let cx = (px + dx).clamp(min_x, max_x);
            // Tiny motion-continuity prior breaks ties on flat backgrounds.
            let dist_pen = ((dx * dx + dy * dy) as f32) * 1e-6;
            let c = patch_cost(plane, tpl, cx, cy) + dist_pen;
            if c < best_cost {
                best_cost = c;
                best_x = cx;
                best_y = cy;
            }
            dx += 3;
        }
        dy += 3;
    }

    // Stage 2: Fine 1-pixel search around the coarse winner.
    let coarse_x = best_x;
    let coarse_y = best_y;
    for fy in (coarse_y - 3).max(min_y)..=(coarse_y + 3).min(max_y) {
        for fx in (coarse_x - 3).max(min_x)..=(coarse_x + 3).min(max_x) {
            let c = patch_cost(plane, tpl, fx, fy);
            if c < best_cost {
                best_cost = c;
                best_x = fx;
                best_y = fy;
            }
        }
    }

    // Stage 3: Parabolic sub-pixel refinement along X and Y.
    let sub_x = if best_x > min_x && best_x < max_x {
        let c_l = patch_cost(plane, tpl, best_x - 1, best_y);
        let c_r = patch_cost(plane, tpl, best_x + 1, best_y);
        let denom = 2.0 * (c_l - 2.0 * best_cost + c_r);
        if denom.abs() > 1e-6 {
            ((c_l - c_r) / denom).clamp(-0.5, 0.5)
        } else {
            0.0
        }
    } else {
        0.0
    };
    let sub_y = if best_y > min_y && best_y < max_y {
        let c_u = patch_cost(plane, tpl, best_x, best_y - 1);
        let c_d = patch_cost(plane, tpl, best_x, best_y + 1);
        let denom = 2.0 * (c_u - 2.0 * best_cost + c_d);
        if denom.abs() > 1e-6 {
            ((c_u - c_d) / denom).clamp(-0.5, 0.5)
        } else {
            0.0
        }
    } else {
        0.0
    };

    (best_x as f64 + f64::from(sub_x), best_y as f64 + f64::from(sub_y), best_cost)
}

fn person_bbox_diag(segmenter: &Segmenter, frame: &Frame, u: f64, v: f64) -> Option<f64> {
    let mask = segmenter.mask(frame).ok()?;
    let w = mask.width() as usize;
    let h = mask.height() as usize;
    let bytes = mask.bytes();
    if w < 8 || h < 8 || bytes.len() < w * h {
        return None;
    }
    let sx = ((u * w as f64).round() as usize).min(w - 1);
    let sy = ((v * h as f64).round() as usize).min(h - 1);
    if bytes[sy * w + sx] < 110 {
        return None;
    }
    let (mut min_x, mut max_x, mut min_y, mut max_y, mut area) = (w, 0usize, h, 0usize, 0usize);
    for y in 0..h {
        for x in 0..w {
            if bytes[y * w + x] >= 110 {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                area += 1;
            }
        }
    }
    if area < 32 || max_x <= min_x || max_y <= min_y {
        return None;
    }
    let bw = (max_x - min_x) as f64 / w as f64;
    let bh = (max_y - min_y) as f64 / h as f64;
    Some((bw * bw + bh * bh).sqrt().max(0.05))
}

/// Tracks a normalized target anchor `(anchor_u, anchor_v)` (`0.0..=1.0`) across
/// an already-decoded slice of [`Frame`]s, anchored at `ref_frac` (`0.0..=1.0`),
/// and returns smoothed [`TrackSample`]s covering `0.0..=1.0`.
pub fn track_frames(
    frames: &[Frame],
    ref_frac: f64,
    anchor_u: f64,
    anchor_v: f64,
) -> Vec<TrackSample> {
    let planes: Vec<PlanarFrame> = frames.iter().filter_map(PlanarFrame::from_frame).collect();
    if planes.is_empty() {
        return Vec::new();
    }
    let u0 = anchor_u.clamp(0.05, 0.95);
    let v0 = anchor_v.clamp(0.05, 0.95);
    if planes.len() == 1 {
        return vec![
            TrackSample {
                at: 0.0,
                offset_x: u0 - 0.5,
                offset_y: v0 - 0.5,
                scale_ratio: 1.0,
            },
            TrackSample {
                at: 1.0,
                offset_x: u0 - 0.5,
                offset_y: v0 - 0.5,
                scale_ratio: 1.0,
            },
        ];
    }

    let n = planes.len();
    let ref_idx = ((ref_frac.clamp(0.0, 1.0) * (n - 1) as f64).round() as usize).min(n - 1);
    let w = planes[ref_idx].w as f64;
    let h = planes[ref_idx].h as f64;
    let ref_x = u0 * (w - 1.0);
    let ref_y = v0 * (h - 1.0);

    let orig_tpl = extract_patch(&planes[ref_idx], ref_x, ref_y);
    let mut coords = vec![(ref_x, ref_y); n];

    // Forward pass: ref_idx + 1 .. n
    let mut work_tpl = orig_tpl;
    let mut vx = 0.0;
    let mut vy = 0.0;
    for i in (ref_idx + 1)..n {
        let (prev_x, prev_y) = coords[i - 1];
        let (mx, my, cost) = match_step(&planes[i], &work_tpl, prev_x + vx * 0.45, prev_y + vy * 0.45);
        vx = mx - prev_x;
        vy = my - prev_y;
        coords[i] = (mx, my);
        if cost < 0.045 {
            let fresh = extract_patch(&planes[i], mx, my);
            for ((w_px, o_px), f_px) in work_tpl.iter_mut().zip(orig_tpl.iter()).zip(fresh.iter()) {
                for ((w_c, o_c), f_c) in w_px.iter_mut().zip(o_px.iter()).zip(f_px.iter()) {
                    *w_c = *o_c * 0.86 + *f_c * 0.14;
                }
            }
        }
    }

    // Backward pass: (0 .. ref_idx).rev()
    work_tpl = orig_tpl;
    vx = 0.0;
    vy = 0.0;
    for i in (0..ref_idx).rev() {
        let (next_x, next_y) = coords[i + 1];
        let (mx, my, cost) = match_step(&planes[i], &work_tpl, next_x + vx * 0.45, next_y + vy * 0.45);
        vx = mx - next_x;
        vy = my - next_y;
        coords[i] = (mx, my);
        if cost < 0.045 {
            let fresh = extract_patch(&planes[i], mx, my);
            for ((w_px, o_px), f_px) in work_tpl.iter_mut().zip(orig_tpl.iter()).zip(fresh.iter()) {
                for ((w_c, o_c), f_c) in w_px.iter_mut().zip(o_px.iter()).zip(f_px.iter()) {
                    *w_c = *o_c * 0.86 + *f_c * 0.14;
                }
            }
        }
    }

    // Optional person-mask scale tracking when the anchor sits on a person.
    let mut scales = vec![1.0_f64; n];
    if frames.len() == n
        && let Ok(seg) = Segmenter::selfie()
    {
        seg.begin();
        if let Some(ref_diag) = person_bbox_diag(&seg, &frames[ref_idx], u0, v0) {
            seg.begin();
            for i in 0..n {
                let cu = (coords[i].0 / (w - 1.0)).clamp(0.0, 1.0);
                let cv = (coords[i].1 / (h - 1.0)).clamp(0.0, 1.0);
                if let Some(d) = person_bbox_diag(&seg, &frames[i], cu, cv) {
                    scales[i] = (d / ref_diag).clamp(0.75, 1.45);
                } else if i > 0 {
                    scales[i] = scales[i - 1];
                }
            }
            scales[ref_idx] = 1.0;
        }
    }

    // Zero-phase [0.25, 0.5, 0.25] smoothing while keeping ref_idx pinned exact.
    let mut smooth_xy = coords.clone();
    let mut smooth_sc = scales.clone();
    for _ in 0..2 {
        let prev_xy = smooth_xy.clone();
        let prev_sc = smooth_sc.clone();
        for i in 1..(n - 1) {
            if i == ref_idx {
                continue;
            }
            smooth_xy[i].0 = 0.25 * prev_xy[i - 1].0 + 0.5 * prev_xy[i].0 + 0.25 * prev_xy[i + 1].0;
            smooth_xy[i].1 = 0.25 * prev_xy[i - 1].1 + 0.5 * prev_xy[i].1 + 0.25 * prev_xy[i + 1].1;
            smooth_sc[i] = 0.25 * prev_sc[i - 1] + 0.5 * prev_sc[i] + 0.25 * prev_sc[i + 1];
        }
    }
    smooth_xy[ref_idx] = (ref_x, ref_y);
    smooth_sc[ref_idx] = 1.0;

    let denom = (n - 1) as f64;
    smooth_xy
        .into_iter()
        .zip(smooth_sc)
        .enumerate()
        .map(|(i, ((x, y), sc))| TrackSample {
            at: i as f64 / denom,
            offset_x: (x / (w - 1.0) - 0.5).clamp(-0.95, 0.95),
            offset_y: (y / (h - 1.0) - 0.5).clamp(-0.95, 0.95),
            scale_ratio: sc,
        })
        .collect()
}

/// Decodes `path` across `[source_start, source_start + source_span]` at up to
/// 8 Hz (`256 × 256`) and tracks `(anchor_u, anchor_v)` forward and backward
/// from `ref_frac`.
pub fn track_region_in_video(
    path: &str,
    source_start: f64,
    source_span: f64,
    ref_frac: f64,
    anchor_u: f64,
    anchor_v: f64,
) -> Result<Vec<TrackSample>, String> {
    let span = source_span.max(0.05);
    let rate_hz: i64 = if span > 45.0 { 4 } else { 8 };
    let expected = ((span * rate_hz as f64).ceil() as u64).clamp(2, 240);
    let start_ms = (source_start.max(0.0) * 1000.0).round() as i64;

    let options = DecodeOptions::default()
        .starting_at(Rational::new(start_ms, 1000))
        .scaled_to(MODEL_SIZE, MODEL_SIZE)
        .at_rate(FrameRate::new(Rational::new(rate_hz, 1)))
        .limited_to(expected);

    let mut decoder = Decoder::open(path, &options).map_err(|e| e.to_string())?;
    let mut frames = Vec::with_capacity(expected as usize);
    while let Some(frame) = decoder.next_frame().map_err(|e| e.to_string())? {
        frames.push(frame);
    }
    if frames.is_empty() {
        return Err("Could not decode frames from the underlying video clip.".to_owned());
    }
    Ok(track_frames(&frames, ref_frac, anchor_u, anchor_v))
}

/// Converts [`TrackSample`]s covering `[ov_frac_start, ov_frac_end]` of an
/// overlay clip into atomic [`Command`]s writing [`KeyProperty::OffsetX`],
/// [`KeyProperty::OffsetY`], and (when scale changes significantly)
/// [`KeyProperty::Scale`].
pub fn motion_track_commands(
    clip_id: &str,
    base_scale: f64,
    ov_frac_start: f64,
    ov_frac_end: f64,
    samples: &[TrackSample],
) -> Vec<Command> {
    if samples.is_empty() || ov_frac_end <= ov_frac_start {
        return Vec::new();
    }
    let span = ov_frac_end - ov_frac_start;
    let has_scale = samples
        .iter()
        .any(|s| (s.scale_ratio - 1.0).abs() > 0.015);

    let mut cmds = vec![
        Command::ClearClipKeys {
            clip_id: clip_id.to_owned(),
            property: KeyProperty::OffsetX,
        },
        Command::ClearClipKeys {
            clip_id: clip_id.to_owned(),
            property: KeyProperty::OffsetY,
        },
    ];
    if has_scale {
        cmds.push(Command::ClearClipKeys {
            clip_id: clip_id.to_owned(),
            property: KeyProperty::Scale,
        });
    }

    for sample in samples {
        let at = (ov_frac_start + sample.at * span).clamp(0.0, 1.0);
        cmds.push(Command::SetClipKey {
            clip_id: clip_id.to_owned(),
            property: KeyProperty::OffsetX,
            at,
            value: sample.offset_x,
            ease: KeyEase::default(),
        });
        cmds.push(Command::SetClipKey {
            clip_id: clip_id.to_owned(),
            property: KeyProperty::OffsetY,
            at,
            value: sample.offset_y,
            ease: KeyEase::default(),
        });
        if has_scale {
            cmds.push(Command::SetClipKey {
                clip_id: clip_id.to_owned(),
                property: KeyProperty::Scale,
                at,
                value: (base_scale * sample.scale_ratio).clamp(0.05, 8.0),
                ease: KeyEase::default(),
            });
        }
    }
    cmds
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_moving_target_frame(w: u32, h: u32, cx: f64, cy: f64) -> Frame {
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                let r2 = dx * dx + dy * dy;
                let idx = ((y * w + x) * 4) as usize;
                if r2 <= 81.0 {
                    // Textured bright badge target with asymmetric internal pattern
                    let checker = (((x / 3) + (y / 3)) % 2) as u8 * 45;
                    rgba[idx] = 235u8.saturating_sub(checker);
                    rgba[idx + 1] = 180u8.saturating_sub(checker / 2);
                    rgba[idx + 2] = 60 + checker;
                    rgba[idx + 3] = 255;
                } else {
                    // Subtle background gradient
                    rgba[idx] = (20 + (x * 30 / w)) as u8;
                    rgba[idx + 1] = (24 + (y * 30 / h)) as u8;
                    rgba[idx + 2] = 36;
                    rgba[idx + 3] = 255;
                }
            }
        }
        Frame::from_rgba(w, h, rgba).expect("valid rgba frame")
    }

    #[test]
    fn tracker_follows_moving_badge_forward_and_backward_from_mid_playhead() {
        let w = 128u32;
        let h = 128u32;
        let mut frames = Vec::new();
        // Target moves smoothly from (32, 40) at frame 0 to (92, 76) at frame 10.
        for i in 0..=10 {
            let t = i as f64 / 10.0;
            let cx = 32.0 + t * 60.0;
            let cy = 40.0 + t * 36.0;
            frames.push(synthetic_moving_target_frame(w, h, cx, cy));
        }
        // Seed at mid-clip (ref_frac = 0.5 -> frame 5, where target is at (62, 58)).
        let u_mid = 62.0 / 127.0;
        let v_mid = 58.0 / 127.0;
        let samples = track_frames(&frames, 0.5, u_mid, v_mid);
        assert_eq!(samples.len(), 11);

        // Exact zero-jump pin at reference frame 5!
        assert!((samples[5].offset_x - (u_mid - 0.5)).abs() < 1e-4);
        assert!((samples[5].offset_y - (v_mid - 0.5)).abs() < 1e-4);

        // Backward frame 0 should land near (32/127 - 0.5, 40/127 - 0.5)
        let exp_x0 = 32.0 / 127.0 - 0.5;
        let exp_y0 = 40.0 / 127.0 - 0.5;
        assert!((samples[0].offset_x - exp_x0).abs() < 0.04);
        assert!((samples[0].offset_y - exp_y0).abs() < 0.04);

        // Forward frame 10 should land near (92/127 - 0.5, 76/127 - 0.5)
        let exp_x10 = 92.0 / 127.0 - 0.5;
        let exp_y10 = 76.0 / 127.0 - 0.5;
        assert!((samples[10].offset_x - exp_x10).abs() < 0.04);
        assert!((samples[10].offset_y - exp_y10).abs() < 0.04);

        let cmds = motion_track_commands("c_sticker", 0.35, 0.0, 1.0, &samples);
        assert!(cmds.len() >= 24);
    }
}
