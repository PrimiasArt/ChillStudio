// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 PrimiasArt and ChillStudio contributors

//! Speaker-tracking analysis for smart vertical/square reframing.
//!
//! Samples visual clips along their source window at 2 frames per second using
//! the compiled-in MediaPipe person segmentation model ([`Segmenter::selfie`])
//! — requiring zero external downloads — and falls back to visual saliency
//! center-of-mass when no person is in frame. The resulting `(at_fraction, u)`
//! trajectories feed [`chillstudio_project::smart::tracked_reframe_commands`].

use std::collections::BTreeMap;

use chillstudio_core::frame::{BYTES_PER_PIXEL, Frame};
use chillstudio_core::time::{FrameRate, Rational};
use chillstudio_media::{AudioDecoder, AudioOptions, DecodeOptions, Decoder, FrameSource, SampleFormat};
use chillstudio_project::model::{ClipKind, MediaKind, Project};
use chillstudio_project::smart::{
    TranscriptWord, execute_auto_shorts, find_viral_highlights, mask_horizontal_center,
};
use chillstudio_vision::{MODEL_SIZE, Segmenter};

use crate::Session;

/// Samples horizontal speaker positions `(at_fraction, u_center)` across every
/// video/image clip on the active timeline of `project`.
pub fn track_project_speakers(project: &Project) -> BTreeMap<String, Vec<(f64, f64)>> {
    let Ok(segmenter) = Segmenter::selfie() else {
        return BTreeMap::new();
    };
    let mut out = BTreeMap::new();
    let timeline = project.active();

    for clip in &timeline.clips {
        if !clip.kind.is_visual() {
            continue;
        }
        let Some(media) = project.media_by_id(&clip.media_id) else {
            continue;
        };
        let still = clip.kind == ClipKind::Image;
        let source_span = (clip.duration * clip.speed).max(0.05);
        if let Ok(points) =
            track_clip_speaker(&segmenter, &media.path, clip.source_start, source_span, still)
            && !points.is_empty()
        {
            out.insert(clip.id.clone(), points);
        }
    }
    out
}

/// Analyses a single media window `[source_start, source_start + source_span]`
/// at 2 Hz (`256 × 256`) and returns `(at_fraction, u_center)` observations.
pub fn track_clip_speaker(
    segmenter: &Segmenter,
    path: &str,
    source_start: f64,
    source_span: f64,
    still: bool,
) -> Result<Vec<(f64, f64)>, String> {
    if still {
        let options = DecodeOptions::default()
            .scaled_to(MODEL_SIZE, MODEL_SIZE)
            .limited_to(1);
        let mut decoder = Decoder::open(path, &options).map_err(|e| e.to_string())?;
        let Some(frame) = decoder.next_frame().map_err(|e| e.to_string())? else {
            return Ok(Vec::new());
        };
        segmenter.begin();
        let u = detect_frame_subject_x(segmenter, &frame);
        return Ok(vec![(0.0, u), (1.0, u)]);
    }

    // 2 samples per second, capped at 240 samples (~2 minutes at 2Hz; longer
    // clips step proportionally) so reframe stays sub-second.
    let rate_hz = if source_span > 120.0 { 1 } else { 2 };
    let expected = ((source_span * f64::from(rate_hz)).ceil() as u64).clamp(2, 240);
    let start_ms = (source_start.max(0.0) * 1000.0).round() as i64;
    let options = DecodeOptions::default()
        .starting_at(Rational::new(start_ms, 1000))
        .scaled_to(MODEL_SIZE, MODEL_SIZE)
        .at_rate(FrameRate::new(Rational::new(i64::from(rate_hz), 1)))
        .limited_to(expected);

    let mut decoder = Decoder::open(path, &options).map_err(|e| e.to_string())?;
    segmenter.begin();

    let mut raw_u = Vec::with_capacity(expected as usize);
    while let Some(frame) = decoder.next_frame().map_err(|e| e.to_string())? {
        raw_u.push(detect_frame_subject_x(segmenter, &frame));
    }

    if raw_u.is_empty() {
        return Ok(Vec::new());
    }
    if raw_u.len() == 1 {
        return Ok(vec![(0.0, raw_u[0]), (1.0, raw_u[0])]);
    }
    let denom = (raw_u.len() - 1) as f64;
    Ok(raw_u
        .into_iter()
        .enumerate()
        .map(|(i, u)| (i as f64 / denom, u))
        .collect())
}

/// Runs the person segmenter on `frame`, falling back to horizontal visual
/// contrast saliency when no person is present.
fn detect_frame_subject_x(segmenter: &Segmenter, frame: &Frame) -> f64 {
    if let Ok(mask) = segmenter.mask(frame)
        && let Some(u) = mask_horizontal_center(mask.bytes(), mask.width(), mask.height())
    {
        return u;
    }
    saliency_horizontal_center(frame).unwrap_or(0.5)
}

/// Lightweight fallback horizontal saliency estimator based on local luma
/// contrast near the center-upper region of `frame`.
fn saliency_horizontal_center(frame: &Frame) -> Option<f64> {
    let w = frame.width() as usize;
    let h = frame.height() as usize;
    let pixels = frame.pixels();
    if w < 4 || h < 4 || pixels.len() < w * h * BYTES_PER_PIXEL {
        return None;
    }
    let mut wx = 0.0_f64;
    let mut wt_sum = 0.0_f64;
    for y in 1..h - 1 {
        let row_factor = if y < (h * 2) / 3 { 1.5 } else { 0.8 };
        for x in 1..w - 1 {
            let idx = (y * w + x) * BYTES_PER_PIXEL;
            let prev = (y * w + (x - 1)) * BYTES_PER_PIXEL;
            let luma = 0.299 * f64::from(pixels[idx])
                + 0.587 * f64::from(pixels[idx + 1])
                + 0.114 * f64::from(pixels[idx + 2]);
            let prev_luma = 0.299 * f64::from(pixels[prev])
                + 0.587 * f64::from(pixels[prev + 1])
                + 0.114 * f64::from(pixels[prev + 2]);
            let edge = (luma - prev_luma).abs();
            if edge > 18.0 {
                let u = (x as f64 + 0.5) / w as f64;
                let wt = edge * row_factor;
                wx += u * wt;
                wt_sum += wt;
            }
        }
    }
    (wt_sum > 100.0).then(|| (wx / wt_sum).clamp(0.15, 0.85))
}

/// Automatically discovers up to `count` high-engagement highlight segments from
/// `media_id` (or the longest video in the project bin), tracks the speaker in
/// each segment with the compiled-in person model, and builds `count` vertical
/// `1080 × 1920` Shorts timelines with TikTok captions as a single undo step.
pub fn generate_shorts(
    session: &mut Session,
    media_id: Option<&str>,
    count: usize,
    max_duration: f64,
    words: &[TranscriptWord],
) -> Result<Vec<String>, String> {
    let media = {
        let project = session.project();
        match media_id {
            Some(id) => project
                .media_by_id(id)
                .cloned()
                .ok_or_else(|| format!("unknown media id: {id}"))?,
            None => project
                .media
                .iter()
                .filter(|m| m.kind == MediaKind::Video)
                .max_by(|a, b| a.duration.unwrap_or(0.0).total_cmp(&b.duration.unwrap_or(0.0)))
                .cloned()
                .ok_or_else(|| "no video media in the project bin".to_owned())?,
        }
    };

    let total_duration = media.duration.unwrap_or(0.0);
    if total_duration < 3.0 {
        return Err("video is too short to extract Shorts highlights".to_owned());
    }

    let samples = if media.has_audio {
        let opts = AudioOptions {
            start: Some(0.0),
            duration: Some(total_duration),
            filters: Vec::new(),
            rate: 8_000,
            channels: 1,
            format: SampleFormat::F32,
            stream: None,
        };
        AudioDecoder::open(&media.path, &opts)
            .and_then(|mut dec| dec.collect_f32())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let min_dur = 15.0_f64.min(max_duration * 0.5).max(5.0);
    let highlights = find_viral_highlights(
        &samples,
        8_000,
        1,
        words,
        total_duration,
        count,
        min_dur,
        max_duration,
    );
    if highlights.is_empty() {
        return Err("no highlights found in the source video".to_owned());
    }

    let segmenter = Segmenter::selfie().ok();
    let mut speaker_tracks = Vec::with_capacity(highlights.len());
    for h in &highlights {
        let pts = if let Some(seg) = &segmenter {
            track_clip_speaker(seg, &media.path, h.start, (h.end - h.start).max(0.5), false)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        speaker_tracks.push(pts);
    }

    let source_aspect = media
        .width
        .zip(media.height)
        .map(|(w, h)| w as f64 / h.max(1) as f64)
        .unwrap_or(16.0 / 9.0);
    let base_video = session.project().active().video;

    let created = execute_auto_shorts(
        &media.id,
        total_duration,
        source_aspect,
        base_video,
        &highlights,
        words,
        &speaker_tracks,
        |cmd| {
            session
                .apply_within(Some("auto-shorts"), cmd)
                .ok()
                .and_then(|v| v.created_id)
        },
    );
    session.end_gesture();
    Ok(created)
}
