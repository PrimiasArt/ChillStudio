// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 PrimiasArt and ChillStudio contributors

//! Custom image stickers: AI background removal, auto-cropped safety margin
//! for die-cut borders, and persistent user sticker library storage.
//!
//! Stickers imported through [`create_custom_sticker`] live in
//! `<AppDirs.data>/stickers/` as lossless RGBA8 PNGs so they appear on the
//! Stickers page across every project on the machine.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chillstudio_core::frame::{BYTES_PER_PIXEL, Frame};
use chillstudio_media::{DecodeOptions, Decoder, FrameSource};
use chillstudio_vision::{Mapping, Mask, ModelId, Segmenter, models as vision_models};
use serde::{Deserialize, Serialize};

use crate::dirs::AppDirs;
use crate::projects;

const STICKERS_DIR: &str = "stickers";
/// Transparent margin fraction added around each side of a cut-out sticker so
/// thick die-cut outlines (`chillstudio.sticker-outline` up to 50 px) and drop
/// shadows never clip against the image bounds.
const MARGIN_FRACTION: f32 = 0.14;
/// Maximum edge in pixels for stored sticker PNGs — plenty for crisp 4K
/// overlays while keeping timeline compositing instantaneous.
const MAX_STICKER_EDGE: u32 = 1024;

/// Metadata for one saved custom image sticker in the user's library.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomStickerInfo {
    /// Stable file stem identifier.
    pub id: String,
    /// Display name derived from the original image filename.
    pub name: String,
    /// Absolute path to the transparent RGBA PNG on disk.
    pub path: String,
    /// Pixel width of the stored PNG.
    pub width: u32,
    /// Pixel height of the stored PNG.
    pub height: u32,
}

/// Directory under `dirs.data` holding persistent custom image stickers.
pub fn stickers_dir(dirs: &AppDirs) -> PathBuf {
    dirs.data.join(STICKERS_DIR)
}

/// Lists all saved custom image stickers in `dirs`, newest first.
pub fn list_custom_stickers(dirs: &AppDirs) -> Vec<CustomStickerInfo> {
    let folder = stickers_dir(dirs);
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return Vec::new();
    };
    let mut items: Vec<(SystemTime, CustomStickerInfo)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("png") {
                return None;
            }
            let stem = path.file_stem()?.to_string_lossy().into_owned();
            if stem.ends_with(".part") {
                return None;
            }
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            let (width, height) = read_png_dimensions(&path).unwrap_or((512, 512));
            let display_name = stem
                .rsplit_once('-')
                .map(|(prefix, _)| prefix.replace('_', " "))
                .unwrap_or_else(|| stem.clone());
            Some((
                modified,
                CustomStickerInfo {
                    id: stem,
                    name: display_name,
                    path: path.to_string_lossy().into_owned(),
                    width,
                    height,
                },
            ))
        })
        .collect();
    items.sort_by(|a, b| b.0.cmp(&a.0));
    items.into_iter().map(|(_, info)| info).collect()
}

/// Deletes a saved custom sticker from `dirs` by its `id`.
pub fn delete_custom_sticker(dirs: &AppDirs, id: &str) -> Result<(), String> {
    if id.is_empty() || id.contains(['/', '\\', '.']) {
        return Err("invalid sticker id".to_owned());
    }
    let target = stickers_dir(dirs).join(format!("{id}.png"));
    if target.is_file() {
        std::fs::remove_file(&target)
            .map_err(|e| format!("could not delete {}: {e}", target.display()))?;
    }
    Ok(())
}

/// Imports an image file from `source_path`, optionally strips its background
/// using AI segmentation (`IS-Net` / `Person` / compiled-in `Selfie`) plus
/// border-connected flood-fill matting for non-human objects, pads a 14%
/// transparent margin for die-cut outlines, and saves the RGBA8 PNG into the
/// persistent custom stickers library.
pub fn create_custom_sticker(
    dirs: &AppDirs,
    source_path: &Path,
    remove_bg: bool,
) -> Result<CustomStickerInfo, String> {
    let mut opts = DecodeOptions::default().limited_to(1);
    if let Ok(info) = chillstudio_media::probe(source_path)
        && let Some(v) = info.video
        && (v.width > MAX_STICKER_EDGE || v.height > MAX_STICKER_EDGE)
    {
        let scale = f64::from(MAX_STICKER_EDGE) / f64::from(v.width.max(v.height));
        let sw = ((f64::from(v.width) * scale).round() as u32).max(16);
        let sh = ((f64::from(v.height) * scale).round() as u32).max(16);
        opts = opts.scaled_to(sw, sh);
    }

    let mut decoder = Decoder::open(source_path, &opts)
        .map_err(|e| format!("could not decode {}: {e}", source_path.display()))?;
    let Some(mut frame) = decoder.next_frame().map_err(|e| e.to_string())? else {
        return Err(format!("{} contains no image frame", source_path.display()));
    };

    if remove_bg && !already_has_transparency(&frame) {
        remove_background(dirs, &mut frame);
    }

    let padded = crop_and_pad_transparent(&frame, MARGIN_FRACTION);

    let folder = stickers_dir(dirs);
    std::fs::create_dir_all(&folder)
        .map_err(|e| format!("could not create {}: {e}", folder.display()))?;

    let raw_stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("sticker");
    let clean_stem = projects::folder_name(raw_stem).replace(' ', "_");
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() % 1_000_000)
        .unwrap_or(0);
    let id = format!("{clean_stem}-{stamp:06}");
    let out_path = folder.join(format!("{id}.png"));
    write_rgba_png(&out_path, &padded)?;

    Ok(CustomStickerInfo {
        id,
        name: raw_stem.to_owned(),
        path: out_path.to_string_lossy().into_owned(),
        width: padded.width(),
        height: padded.height(),
    })
}

fn read_png_dimensions(path: &Path) -> Option<(u32, u32)> {
    let file = std::fs::File::open(path).ok()?;
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let reader = decoder.read_info().ok()?;
    let info = reader.info();
    Some((info.width.max(1), info.height.max(1)))
}

fn write_rgba_png(target: &Path, frame: &Frame) -> Result<(), String> {
    let partial = target.with_extension("part.png");
    let written = (|| {
        let file = std::fs::File::create(&partial).map_err(|e| e.to_string())?;
        let mut encoder = png::Encoder::new(
            std::io::BufWriter::new(file),
            frame.width(),
            frame.height(),
        );
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer
            .write_image_data(frame.pixels())
            .map_err(|e| e.to_string())
    })();
    match written {
        Ok(()) => std::fs::rename(&partial, target)
            .map_err(|e| format!("could not write {}: {e}", target.display())),
        Err(err) => {
            let _ = std::fs::remove_file(&partial);
            Err(err)
        }
    }
}

/// Returns `true` if `frame` already has meaningful alpha transparency around
/// its perimeter (e.g. a pre-cut PNG or WebP sticker).
fn already_has_transparency(frame: &Frame) -> bool {
    let w = frame.width() as usize;
    let h = frame.height() as usize;
    let px = frame.pixels();
    if w < 2 || h < 2 {
        return false;
    }
    let mut transparent = 0usize;
    let mut checked = 0usize;
    for x in 0..w {
        for y in [0, h - 1] {
            checked += 1;
            if px[(y * w + x) * BYTES_PER_PIXEL + 3] < 200 {
                transparent += 1;
            }
        }
    }
    transparent * 5 >= checked // >= 20% of top/bottom border pixels transparent
}

/// Applies 3-tier offline background removal:
/// 1. Installed `IS-Net` (`ModelId::Object`) 1024×1024 general object segmenter,
/// 2. Installed `RVM` (`ModelId::Person`) or compiled-in `Segmenter::selfie()`
///    256×256 person segmenter when a person is detected,
/// 3. Smart border-connected flood-fill colour matting when the photo shows a
///    product, pet, icon, or illustration with no person.
fn remove_background(dirs: &AppDirs, frame: &mut Frame) {
    // Tier 1: High-res IS-Net Object model if already downloaded.
    let obj_path = vision_models::model_file(&dirs.data, ModelId::Object);
    if obj_path.is_file()
        && let Ok(seg) = Segmenter::object(&obj_path)
        && let Ok(mask) = seg.mask(frame)
        && !mask.is_blank()
    {
        let soft = mask.blurred(1.0);
        chillstudio_vision::cut(frame, &soft, &Mapping::IDENTITY);
        return;
    }

    // Tier 2: Downloaded Person model or zero-download compiled-in Selfie model.
    let person_path = vision_models::model_file(&dirs.data, ModelId::Person);
    let person_seg = if person_path.is_file() {
        Segmenter::person(&person_path).or_else(|_| Segmenter::selfie())
    } else {
        Segmenter::selfie()
    };
    if let Ok(seg) = person_seg {
        seg.begin();
        if let Ok(mask) = seg.mask(frame)
            && mask_coverage(&mask) >= 0.03
        {
            let soft = mask.blurred(1.0);
            chillstudio_vision::cut(frame, &soft, &Mapping::IDENTITY);
            return;
        }
    }

    // Tier 3: Border-connected flood-fill background matting for logos, pets,
    // products, and anime/cartoon stickers with no human silhouette.
    flood_fill_border_matte(frame);
}

fn mask_coverage(mask: &Mask) -> f32 {
    let bytes = mask.bytes();
    if bytes.is_empty() {
        return 0.0;
    }
    let fg = bytes.iter().filter(|&&b| b >= 96).count();
    fg as f32 / bytes.len() as f32
}

fn flood_fill_border_matte(frame: &mut Frame) {
    let w = frame.width() as usize;
    let h = frame.height() as usize;
    if w < 4 || h < 4 {
        return;
    }
    let px = frame.pixels();

    // Estimate border background palette from corners & perimeter midpoints.
    let seeds = [
        (0, 0),
        (w - 1, 0),
        (0, h - 1),
        (w - 1, h - 1),
        (w / 2, 0),
        (w / 2, h - 1),
        (0, h / 2),
        (w - 1, h / 2),
    ];
    let palette: Vec<[f32; 3]> = seeds
        .iter()
        .map(|&(x, y)| {
            let i = (y * w + x) * BYTES_PER_PIXEL;
            [f32::from(px[i]), f32::from(px[i + 1]), f32::from(px[i + 2])]
        })
        .collect();

    let min_palette_dist = |r: f32, g: f32, b: f32| -> f32 {
        palette
            .iter()
            .map(|p| {
                let dr = r - p[0];
                let dg = g - p[1];
                let db = b - p[2];
                (0.30 * dr * dr + 0.59 * dg * dg + 0.11 * db * db).sqrt()
            })
            .fold(f32::MAX, f32::min)
    };

    let total = w * h;
    let mut bg = vec![false; total];
    let mut queue = VecDeque::new();

    for x in 0..w {
        for y in [0, h - 1] {
            let idx = y * w + x;
            let p = idx * BYTES_PER_PIXEL;
            if min_palette_dist(f32::from(px[p]), f32::from(px[p + 1]), f32::from(px[p + 2])) < 44.0
            {
                bg[idx] = true;
                queue.push_back((x, y));
            }
        }
    }
    for y in 1..h - 1 {
        for x in [0, w - 1] {
            let idx = y * w + x;
            let p = idx * BYTES_PER_PIXEL;
            if !bg[idx]
                && min_palette_dist(f32::from(px[p]), f32::from(px[p + 1]), f32::from(px[p + 2]))
                    < 44.0
            {
                bg[idx] = true;
                queue.push_back((x, y));
            }
        }
    }

    while let Some((x, y)) = queue.pop_front() {
        let cur_p = (y * w + x) * BYTES_PER_PIXEL;
        let (cr, cg, cb) = (
            f32::from(px[cur_p]),
            f32::from(px[cur_p + 1]),
            f32::from(px[cur_p + 2]),
        );
        for (nx, ny) in [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ] {
            if nx >= w || ny >= h {
                continue;
            }
            let nidx = ny * w + nx;
            if bg[nidx] {
                continue;
            }
            let np = nidx * BYTES_PER_PIXEL;
            let (nr, ng, nb) = (
                f32::from(px[np]),
                f32::from(px[np + 1]),
                f32::from(px[np + 2]),
            );
            let step_dist = ((nr - cr).powi(2) + (ng - cg).powi(2) + (nb - cb).powi(2)).sqrt();
            if step_dist < 22.0 && min_palette_dist(nr, ng, nb) < 52.0 {
                bg[nidx] = true;
                queue.push_back((nx, ny));
            }
        }
    }

    // Protect against wiping the whole image if background == foreground colour.
    let bg_count = bg.iter().filter(|&&b| b).count();
    if bg_count == 0 || bg_count * 100 >= total * 96 {
        return;
    }

    let mut mask_bytes: Vec<u8> = bg.iter().map(|&is_bg| if is_bg { 0 } else { 255 }).collect();
    // 3x3 box feather pass for smooth anti-aliased edges.
    let copy = mask_bytes.clone();
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let mut sum = 0u32;
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    sum += u32::from(copy[(y as i32 + dy) as usize * w + (x as i32 + dx) as usize]);
                }
            }
            mask_bytes[y * w + x] = (sum / 9) as u8;
        }
    }
    if let Some(mask) = Mask::from_bytes(w as u32, h as u32, mask_bytes) {
        chillstudio_vision::cut(frame, &mask, &Mapping::IDENTITY);
    }
}

/// Crops tightly around non-transparent pixels in `frame` and adds `margin`
/// fraction of transparent padding on all four sides so die-cut outlines and
/// shadows have room to breathe.
pub fn crop_and_pad_transparent(frame: &Frame, margin: f32) -> Frame {
    let w = frame.width() as usize;
    let h = frame.height() as usize;
    let px = frame.pixels();

    let mut min_x = w;
    let mut min_y = h;
    let mut max_x = 0usize;
    let mut max_y = 0usize;

    for y in 0..h {
        for x in 0..w {
            if px[(y * w + x) * BYTES_PER_PIXEL + 3] > 8 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }

    if min_x > max_x || min_y > max_y {
        return frame.clone();
    }

    let crop_w = max_x - min_x + 1;
    let crop_h = max_y - min_y + 1;
    let pad = ((crop_w.max(crop_h) as f32 * margin.clamp(0.02, 0.35)).ceil() as usize).max(16);

    let out_w = crop_w + 2 * pad;
    let out_h = crop_h + 2 * pad;
    let mut out = Frame::transparent(out_w as u32, out_h as u32);
    let out_px = out.pixels_mut();

    for y in 0..crop_h {
        let src_off = ((min_y + y) * w + min_x) * BYTES_PER_PIXEL;
        let dst_off = ((pad + y) * out_w + pad) * BYTES_PER_PIXEL;
        let row_len = crop_w * BYTES_PER_PIXEL;
        out_px[dst_off..dst_off + row_len].copy_from_slice(&px[src_off..src_off + row_len]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flood_fill_matte_cuts_border_and_pads_margin() {
        // 40x40 white background with a vibrant red 16x16 square in the centre.
        let mut frame = Frame::transparent(40, 40);
        for y in 0..40usize {
            for x in 0..40usize {
                let i = (y * 40 + x) * 4;
                let inside = (12..28).contains(&x) && (12..28).contains(&y);
                let px = frame.pixels_mut();
                if inside {
                    px[i..i + 4].copy_from_slice(&[230, 30, 40, 255]);
                } else {
                    px[i..i + 4].copy_from_slice(&[250, 250, 250, 255]);
                }
            }
        }
        flood_fill_border_matte(&mut frame);
        // Corner is now transparent, centre stays opaque!
        assert_eq!(frame.pixels()[3], 0);
        assert_eq!(frame.pixels()[(20 * 40 + 20) * 4 + 3], 255);

        let padded = crop_and_pad_transparent(&frame, 0.15);
        assert!(padded.width() >= 48 && padded.height() >= 48);
        assert_eq!(padded.pixels()[3], 0);
    }
}
