// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 PrimiasArt and ChillStudio contributors

//! Smart editing helpers for Chill Studio (NKI Edition):
//!
//! 1. **Word-by-Word / TikTok Viral Captions** ([`split_into_word_groups`],
//!    [`word_caption_commands`]).
//! 2. **Smart Cut 1-Click** — Auto Silence Removal ([`find_silent_spans`],
//!    [`remove_silence_commands`]) and Auto Beat Sync ([`find_beat_times`],
//!    [`beat_split_commands`]).
//! 3. **Pro Subtitle & Reframe Workflow** — `.srt` / `.vtt` subtitle export
//!    ([`export_srt`], [`export_vtt`]) and 1-Click Smart Vertical 9:16 Reframe
//!    ([`smart_reframe_commands`]).
//! 4. **NKI AI Copilot** — Natural-language Vietnamese & English prompt parser
//!    and command generator ([`CopilotAction`], [`parse_copilot_prompt`],
//!    [`copilot_timeline_commands`]).

use crate::commands::{ClipMove, ClipPatch, Command, TrimEdge};
use crate::model::{
    AppliedFilter, ClipKind, KeyEase, KeyProperty, MediaKind, Project, TextStyle, Timeline,
    VideoSettings, ranges,
};

// ============================================================================
// Group 1: Word-by-Word / Short-Phrase TikTok Captions
// ============================================================================

/// Splits a sentence or transcript segment into punchy short word groups
/// (e.g. 1–3 words per pop-in title) suitable for TikTok / Reels / Shorts.
pub fn split_into_word_groups(text: &str, max_words_per_group: usize) -> Vec<String> {
    let limit = max_words_per_group.clamp(1, 10);
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut groups = Vec::new();
    let mut current = Vec::with_capacity(limit);
    for word in words {
        current.push(word);
        let ends_clause = word.ends_with(['.', ',', '!', '?', ';', ':', '。', '！', '？']);
        if current.len() >= limit || ends_clause {
            groups.push(current.join(" "));
            current.clear();
        }
    }
    if !current.is_empty() {
        groups.push(current.join(" "));
    }
    groups
}

/// Default TikTok Viral pop-in caption style when no custom style is provided.
pub fn tiktok_caption_style(content: String, font_size: f64) -> TextStyle {
    TextStyle {
        content,
        font_family: "Hanken Grotesk".to_owned(),
        font_size,
        font_weight: 800.0,
        color: "#ffee00".to_owned(),
        stroke_width: 0.008,
        stroke_color: "#000000".to_owned(),
        shadow: true,
        ..TextStyle::default()
    }
}

/// Converts timed transcript segments `(start_sec, end_sec, text)` into
/// word-by-word or short-phrase `Command::AddTextClip` commands on a single
/// shared caption track, subdividing each segment's duration proportionally
/// across its word groups.
pub fn word_caption_commands(
    segments: &[(f64, f64, String)],
    clip_start: f64,
    clip_speed: f64,
    max_words_per_group: usize,
    offset_y: f64,
    font_size: f64,
    base_style: Option<&TextStyle>,
) -> Vec<Command> {
    let speed = clip_speed.max(ranges::MIN_SPEED);
    let mut commands = Vec::new();
    for (seg_start, seg_end, text) in segments {
        let groups = split_into_word_groups(text, max_words_per_group);
        if groups.is_empty() {
            continue;
        }
        let timeline_start = clip_start + (*seg_start / speed);
        let total_duration = ((*seg_end - *seg_start) / speed).max(0.2);
        let total_chars: usize = groups.iter().map(|g| g.chars().count().max(1)).sum();
        let mut cursor = timeline_start;
        for (idx, group) in groups.iter().enumerate() {
            let weight = group.chars().count().max(1) as f64 / total_chars.max(1) as f64;
            let dur = if idx + 1 == groups.len() {
                (timeline_start + total_duration - cursor).max(ranges::MIN_CLIP_DURATION)
            } else {
                (total_duration * weight).max(0.12)
            };
            let style = match base_style {
                Some(base) => TextStyle {
                    content: group.clone(),
                    font_size,
                    max_width: 0.0,
                    max_height: 0.0,
                    ..base.clone()
                },
                None => tiktok_caption_style(group.clone(), font_size),
            };
            commands.push(Command::AddTextClip {
                track_id: None,
                above: true,
                start: cursor,
                style: Some(style),
                duration: Some(dur),
                offset_y: Some(offset_y),
            });
            cursor += dur;
        }
    }
    commands
}

/// Visual preset mode when generating captions from speech or script.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CaptionStyleMode {
    /// Standard broadcast phrases (up to ~8 words per line).
    #[default]
    Phrase,
    /// CapCut / Hormozi word-by-word gold highlight (`karaoke = 1`) over 3–4 word phrases.
    Karaoke,
    /// Punchy 1–2 word viral TikTok pop cards synced to exact word timestamps.
    PopWords,
    /// Progressive word-by-word reveal (`karaoke = 5`) over 4–5 word phrases.
    WordReveal,
}

impl CaptionStyleMode {
    /// Parses a UI segmented-control index (`0..=3`).
    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Karaoke,
            2 => Self::PopWords,
            3 => Self::WordReveal,
            _ => Self::Phrase,
        }
    }
}

/// Builds caption [`Command::AddTextClip`] commands directly from word-level
/// [`TranscriptWord`] timestamps (with automatic pause/punctuation grouping)
/// styled according to [`CaptionStyleMode`].
pub fn timed_caption_commands(
    words: &[TranscriptWord],
    clip_start: f64,
    clip_speed: f64,
    mode: CaptionStyleMode,
    offset_y: f64,
    font_size: f64,
    base_style: Option<&TextStyle>,
) -> Vec<Command> {
    if words.is_empty() {
        return Vec::new();
    }
    let speed = clip_speed.max(ranges::MIN_SPEED);
    let max_words = match mode {
        CaptionStyleMode::Phrase => 8,
        CaptionStyleMode::Karaoke => 4,
        CaptionStyleMode::PopWords => 2,
        CaptionStyleMode::WordReveal => 5,
    };
    let max_gap_sec = match mode {
        CaptionStyleMode::PopWords => 0.28,
        _ => 0.55,
    };

    let mut groups: Vec<(f64, f64, String)> = Vec::new();
    let mut cur_words: Vec<&str> = Vec::with_capacity(max_words);
    let mut g_start = 0.0_f64;
    let mut g_end = 0.0_f64;

    for w in words {
        let token = w.word.trim();
        if token.is_empty() {
            continue;
        }
        if !cur_words.is_empty() && (w.start - g_end > max_gap_sec || cur_words.len() >= max_words) {
            groups.push((g_start, g_end, cur_words.join(" ")));
            cur_words.clear();
        }
        if cur_words.is_empty() {
            g_start = w.start.max(0.0);
        }
        g_end = w.end.max(g_start + 0.08);
        cur_words.push(token);
        let ends_punct = token.ends_with(['.', '!', '?', ',', ';', ':', '。', '！', '？']);
        if ends_punct || cur_words.len() >= max_words {
            groups.push((g_start, g_end, cur_words.join(" ")));
            cur_words.clear();
        }
    }
    if !cur_words.is_empty() {
        groups.push((g_start, g_end, cur_words.join(" ")));
    }

    let mut commands = Vec::with_capacity(groups.len());
    for (idx, (s0, s1, content)) in groups.iter().enumerate() {
        let mut t_start = clip_start + (*s0 / speed);
        let mut t_dur = ((*s1 - *s0) / speed).max(0.16);
        if let Some((next_s0, _, _)) = groups.get(idx + 1) {
            let next_t = clip_start + (*next_s0 / speed);
            if t_start + t_dur > next_t - 0.01 {
                t_dur = (next_t - t_start).max(ranges::MIN_CLIP_DURATION);
            } else if next_t - (t_start + t_dur) < 0.14 {
                // Close tiny micro-gaps between back-to-back spoken phrases so captions don't flicker.
                t_dur = (next_t - t_start).max(t_dur);
            }
        }
        t_start = t_start.max(0.0);

        let style = match (mode, base_style) {
            (CaptionStyleMode::Karaoke, Some(base)) => TextStyle {
                content: content.clone(),
                font_size: font_size * 1.08,
                font_weight: base.font_weight.max(800.0),
                stroke_width: base.stroke_width.max(0.008),
                karaoke: if base.karaoke > 0 { base.karaoke } else { 1 },
                max_width: 0.0,
                max_height: 0.0,
                ..base.clone()
            },
            (CaptionStyleMode::Karaoke, None) => TextStyle {
                content: content.clone(),
                font_family: "Hanken Grotesk".to_owned(),
                font_size: font_size * 1.08,
                font_weight: 800.0,
                color: "#ffffff".to_owned(),
                stroke_width: 0.009,
                stroke_color: "#000000".to_owned(),
                shadow: true,
                karaoke: 1,
                ..TextStyle::default()
            },
            (CaptionStyleMode::PopWords, Some(base)) => TextStyle {
                content: content.clone(),
                font_size: font_size * 1.15,
                font_weight: base.font_weight.max(800.0),
                stroke_width: base.stroke_width.max(0.009),
                max_width: 0.0,
                max_height: 0.0,
                ..base.clone()
            },
            (CaptionStyleMode::PopWords, None) => tiktok_caption_style(content.clone(), font_size * 1.15),
            (CaptionStyleMode::WordReveal, Some(base)) => TextStyle {
                content: content.clone(),
                font_size,
                karaoke: 5,
                max_width: 0.0,
                max_height: 0.0,
                ..base.clone()
            },
            (CaptionStyleMode::WordReveal, None) => TextStyle {
                content: content.clone(),
                font_family: "Hanken Grotesk".to_owned(),
                font_size,
                font_weight: 700.0,
                color: "#ffffff".to_owned(),
                stroke_width: 0.006,
                stroke_color: "#000000".to_owned(),
                shadow: true,
                karaoke: 5,
                ..TextStyle::default()
            },
            (CaptionStyleMode::Phrase, Some(base)) => TextStyle {
                content: content.clone(),
                font_size,
                max_width: 0.0,
                max_height: 0.0,
                ..base.clone()
            },
            (CaptionStyleMode::Phrase, None) => TextStyle {
                content: content.clone(),
                font_family: "Hanken Grotesk".to_owned(),
                font_size,
                font_weight: 600.0,
                ..TextStyle::default()
            },
        };
        commands.push(Command::AddTextClip {
            track_id: None,
            above: true,
            start: t_start,
            style: Some(style),
            duration: Some(t_dur),
            offset_y: Some(offset_y),
        });
    }
    commands
}

// ============================================================================
// Group 2: Smart Cut 1-Click — Auto Silence Removal & Auto Beat Sync
// ============================================================================

/// Scans interleaved `f32` PCM audio samples and returns silent intervals
/// `(start_sec, end_sec)` in source seconds where the RMS level stays below
/// `threshold_db` (e.g. `-38.0` dB) for at least `min_silence_secs`.
///
/// `padding_secs` is preserved inside both edges of each silent span so spoken
/// words are never clipped abruptly.
pub fn find_silent_spans(
    samples: &[f32],
    sample_rate: u32,
    channels: u32,
    threshold_db: f32,
    min_silence_secs: f64,
    padding_secs: f64,
) -> Vec<(f64, f64)> {
    if samples.is_empty() || sample_rate == 0 || channels == 0 {
        return Vec::new();
    }
    let ch = channels as usize;
    let total_frames = samples.len() / ch;
    if total_frames == 0 {
        return Vec::new();
    }
    // 25 ms analysis window.
    let window_frames = ((sample_rate as usize) / 40).max(1);
    let linear_threshold = 10.0_f32.powf(threshold_db / 20.0);
    let min_dur = min_silence_secs.max(0.1);
    let pad = padding_secs.clamp(0.0, min_dur * 0.45);

    let mut spans = Vec::new();
    let mut silent_start: Option<f64> = None;

    let mut frame = 0;
    while frame < total_frames {
        let end_frame = (frame + window_frames).min(total_frames);
        let count = (end_frame - frame) * ch;
        let slice = &samples[frame * ch..end_frame * ch];
        let sum_sq: f32 = slice.iter().map(|&s| s * s).sum();
        let rms = (sum_sq / count.max(1) as f32).sqrt();
        let t_start = frame as f64 / sample_rate as f64;

        if rms < linear_threshold {
            if silent_start.is_none() {
                silent_start = Some(t_start);
            }
        } else if let Some(s0) = silent_start.take()
            && t_start - s0 >= min_dur
        {
            let padded_start = s0 + pad;
            let padded_end = t_start - pad;
            if padded_end - padded_start >= ranges::MIN_CLIP_DURATION * 2.0 {
                spans.push((padded_start, padded_end));
            }
        }
        frame = end_frame;
    }

    if let Some(s0) = silent_start {
        let total_secs = total_frames as f64 / sample_rate as f64;
        if total_secs - s0 >= min_dur {
            let padded_start = s0 + pad;
            let padded_end = total_secs - pad;
            if padded_end - padded_start >= ranges::MIN_CLIP_DURATION * 2.0 {
                spans.push((padded_start, padded_end));
            }
        }
    }

    spans
}

/// Builds a reverse-order sequence of [`Command::SplitClips`] and ripple
/// [`Command::TrimClip`] commands that excise `silent_spans` (given in
/// clip-local source seconds relative to `0..clip_duration * clip_speed`) from
/// `clip_id` without changing its head ID before earlier cuts run.
///
/// Because `Command::SplitClips` preserves `clip_id` on the head piece and
/// mints a fresh ID for the tail piece, processing silent intervals from
/// **latest to earliest** guarantees that `clip_id` always covers every
/// remaining cut!
pub fn remove_silence_commands(
    clip_id: &str,
    clip_start: f64,
    clip_duration: f64,
    clip_speed: f64,
    silent_spans: &[(f64, f64)],
) -> Vec<Command> {
    let speed = clip_speed.max(ranges::MIN_SPEED);
    let clip_end = clip_start + clip_duration;
    let margin = ranges::MIN_CLIP_DURATION * 1.5;

    // Convert source-relative silent spans into timeline coordinates clamped
    // inside (clip_start + margin .. clip_end - margin).
    let mut timeline_spans: Vec<(f64, f64)> = silent_spans
        .iter()
        .filter_map(|&(s0, s1)| {
            let t0 = (clip_start + s0 / speed).max(clip_start + margin);
            let t1 = (clip_start + s1 / speed).min(clip_end - margin);
            (t1 - t0 >= margin).then_some((t0, t1))
        })
        .collect();

    timeline_spans.sort_by(|a, b| b.0.total_cmp(&a.0));

    let mut commands = Vec::new();
    for (t0, t1) in timeline_spans {
        // 1. Split at the end of the silent span (`t1`). `clip_id` remains the
        //    head (`clip_start..t1`), and the tail (`t1..`) gets a new ID.
        commands.push(Command::SplitClips {
            clip_ids: vec![clip_id.to_owned()],
            time: t1,
        });
        // 2. Ripple-trim the end of `clip_id` back from `t1` to `t0`, closing
        //    the silent gap and pulling the newly split tail left by `t1 - t0`.
        commands.push(Command::TrimClip {
            clip_id: clip_id.to_owned(),
            edge: TrimEdge::End,
            delta: -(t1 - t0),
            ripple: true,
        });
    }
    commands
}

/// Detects musical beat / percussive onset times (in source seconds) from
/// interleaved `f32` PCM audio samples using positive spectral/energy flux
/// peaks above a local moving average.
pub fn find_beat_times(
    samples: &[f32],
    sample_rate: u32,
    channels: u32,
    min_interval_secs: f64,
    sensitivity: f32,
) -> Vec<f64> {
    if samples.is_empty() || sample_rate == 0 || channels == 0 {
        return Vec::new();
    }
    let ch = channels as usize;
    let total_frames = samples.len() / ch;
    // 20 ms hop size.
    let hop_frames = ((sample_rate as usize) / 50).max(1);
    if total_frames < hop_frames * 4 {
        return Vec::new();
    }

    let mut energies = Vec::with_capacity(total_frames / hop_frames + 1);
    let mut frame = 0;
    while frame < total_frames {
        let end = (frame + hop_frames).min(total_frames);
        let slice = &samples[frame * ch..end * ch];
        let e: f32 = slice.iter().map(|&s| s * s).sum::<f32>() / (slice.len().max(1) as f32);
        energies.push(e.sqrt());
        frame = end;
    }

    // Positive first-order energy flux (onset strength).
    let mut flux = vec![0.0_f32; energies.len()];
    for i in 1..energies.len() {
        flux[i] = (energies[i] - energies[i - 1]).max(0.0);
    }

    let sens = sensitivity.clamp(0.5, 4.0);
    let min_gap = min_interval_secs.max(0.12);
    let local_radius = 12usize; // ~240ms each side
    let mut beats = Vec::new();
    let mut last_beat = -min_gap;

    for i in 1..flux.len().saturating_sub(1) {
        if flux[i] <= flux[i - 1] || flux[i] < flux[i + 1] {
            continue;
        }
        let lo = i.saturating_sub(local_radius);
        let hi = (i + local_radius + 1).min(flux.len());
        let mean: f32 = flux[lo..hi].iter().sum::<f32>() / ((hi - lo).max(1) as f32);
        // Require peak to stand well above local mean and above noise floor.
        if flux[i] > mean * (1.8 / sens) && flux[i] > 0.015 {
            let t = (i * hop_frames) as f64 / sample_rate as f64;
            if t - last_beat >= min_gap {
                beats.push(t);
                last_beat = t;
            }
        }
    }
    beats
}

/// Generates reverse-order [`Command::SplitClips`] commands at each beat
/// timestamp so a clip (or set of clips) is sliced on the beat in one undoable
/// batch.
pub fn beat_split_commands(
    clip_ids: &[String],
    clip_start: f64,
    clip_duration: f64,
    clip_speed: f64,
    beat_times_source: &[f64],
) -> Vec<Command> {
    if clip_ids.is_empty() {
        return Vec::new();
    }
    let speed = clip_speed.max(ranges::MIN_SPEED);
    let clip_end = clip_start + clip_duration;
    let margin = ranges::MIN_CLIP_DURATION * 1.5;

    let mut times: Vec<f64> = beat_times_source
        .iter()
        .map(|&b| clip_start + b / speed)
        .filter(|&t| t > clip_start + margin && t < clip_end - margin)
        .collect();
    times.sort_by(|a, b| b.total_cmp(a));

    times
        .into_iter()
        .map(|time| Command::SplitClips {
            clip_ids: clip_ids.to_vec(),
            time,
        })
        .collect()
}

// ============================================================================
// Group 4: Pro Workflow — SRT / VTT Subtitle Export & Smart 9:16 Reframe
// ============================================================================

/// Formats a timestamp in seconds as `HH:MM:SS,mmm` (for SubRip `.srt`) or
/// `HH:MM:SS.mmm` (for WebVTT `.vtt`).
fn format_subtitle_timestamp(seconds: f64, comma_separator: bool) -> String {
    let total_ms = (seconds.max(0.0) * 1000.0).round() as u64;
    let ms = total_ms % 1000;
    let total_secs = total_ms / 1000;
    let s = total_secs % 60;
    let m = (total_secs / 60) % 60;
    let h = total_secs / 3600;
    let sep = if comma_separator { ',' } else { '.' };
    format!("{h:02}:{m:02}:{s:02}{sep}{ms:03}")
}

/// Collects all visible text clips on `timeline` in chronological order.
fn ordered_subtitle_cues(timeline: &Timeline) -> Vec<(f64, f64, String)> {
    let hidden_tracks: std::collections::HashSet<&str> = timeline
        .tracks
        .iter()
        .filter(|t| !t.visible)
        .map(|t| t.id.as_str())
        .collect();

    let mut cues: Vec<(f64, f64, String)> = timeline
        .clips
        .iter()
        .filter(|clip| {
            clip.kind == ClipKind::Text && !hidden_tracks.contains(clip.track_id.as_str())
        })
        .filter_map(|clip| {
            let text = clip.text.as_ref()?.content.trim();
            (!text.is_empty()).then(|| (clip.start, clip.start + clip.duration, text.to_owned()))
        })
        .collect();

    cues.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    cues
}

/// Exports all visible text clips on `timeline` as a SubRip (`.srt`) document.
pub fn export_srt(timeline: &Timeline) -> String {
    let cues = ordered_subtitle_cues(timeline);
    let mut out = String::new();
    for (idx, (start, end, text)) in cues.into_iter().enumerate() {
        let index = idx + 1;
        let t0 = format_subtitle_timestamp(start, true);
        let t1 = format_subtitle_timestamp(end, true);
        out.push_str(&format!("{index}\n{t0} --> {t1}\n{text}\n\n"));
    }
    out
}

/// Exports all visible text clips on `timeline` as a WebVTT (`.vtt`) document.
pub fn export_vtt(timeline: &Timeline) -> String {
    let cues = ordered_subtitle_cues(timeline);
    let mut out = String::from("WEBVTT\n\n");
    for (idx, (start, end, text)) in cues.into_iter().enumerate() {
        let index = idx + 1;
        let t0 = format_subtitle_timestamp(start, false);
        let t1 = format_subtitle_timestamp(end, false);
        out.push_str(&format!("{index}\n{t0} --> {t1}\n{text}\n\n"));
    }
    out
}

fn parse_subtitle_timestamp(token: &str) -> Option<f64> {
    let clean = token.trim().split_whitespace().next()?;
    let (hms, millis_part) = match clean.split_once([',', '.']) {
        Some((l, r)) => (l, Some(r)),
        None => (clean, None),
    };
    let parts: Vec<&str> = hms.split(':').collect();
    let (hours, mins, secs) = match parts.as_slice() {
        [h, m, s] => (
            h.parse::<u64>().ok()?,
            m.parse::<u64>().ok()?,
            s.parse::<u64>().ok()?,
        ),
        [m, s] => (0, m.parse::<u64>().ok()?, s.parse::<u64>().ok()?),
        _ => return None,
    };
    let frac = if let Some(ms) = millis_part {
        let digits: String = ms.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            0.0
        } else {
            let val = digits.parse::<f64>().ok()?;
            val / 10_f64.powi(digits.len() as i32)
        }
    } else {
        0.0
    };
    Some((hours * 3600 + mins * 60 + secs) as f64 + frac)
}

fn strip_subtitle_markup(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_angle = false;
    let mut in_assa = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_angle {
            if ch == '>' {
                in_angle = false;
            }
            continue;
        }
        if in_assa {
            if ch == '}' {
                in_assa = false;
            }
            continue;
        }
        if ch == '<' {
            in_angle = true;
            continue;
        }
        if ch == '{' && chars.peek() == Some(&'\\') {
            in_assa = true;
            continue;
        }
        out.push(ch);
    }
    out.trim().to_owned()
}

/// Parses a SubRip (`.srt`) or WebVTT (`.vtt`) document into ordered
/// `(start_secs, end_secs, text)` cues, preserving multi-line and bilingual
/// two-line subtitle blocks while stripping formatting tags.
pub fn import_subtitles(raw: &str) -> Vec<(f64, f64, String)> {
    let normalized = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut cues = Vec::new();
    for block in normalized.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }
        let first_upper = lines[0].to_ascii_uppercase();
        if first_upper.starts_with("WEBVTT")
            || first_upper.starts_with("NOTE")
            || first_upper.starts_with("STYLE")
        {
            if !lines.iter().any(|l| l.contains("-->")) {
                continue;
            }
        }
        let Some(arrow_pos) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let Some((lhs, rhs)) = lines[arrow_pos].split_once("-->") else {
            continue;
        };
        let (Some(start), Some(end)) = (parse_subtitle_timestamp(lhs), parse_subtitle_timestamp(rhs))
        else {
            continue;
        };
        if end <= start {
            continue;
        }
        let payload: Vec<String> = lines[arrow_pos + 1..]
            .iter()
            .map(|l| strip_subtitle_markup(l))
            .filter(|l| !l.is_empty())
            .collect();
        if payload.is_empty() {
            continue;
        }
        cues.push((start, end, payload.join("\n")));
    }
    cues.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    cues
}

/// Converts parsed `(start, end, text)` subtitle cues into [`Command::AddTextClip`]
/// edits offset by `time_offset`, applying the requested [`CaptionStyleMode`]
/// while keeping multi-line / bilingual cues intact.
pub fn imported_subtitle_commands(
    cues: &[(f64, f64, String)],
    time_offset: f64,
    mode: CaptionStyleMode,
    offset_y: f64,
    font_size: f64,
    base: Option<&TextStyle>,
) -> Vec<Command> {
    if mode == CaptionStyleMode::PopWords {
        return word_caption_commands(cues, time_offset.max(0.0), 1.0, 2, offset_y, font_size, base);
    }
    cues.iter()
        .filter_map(|(s, e, text)| {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return None;
            }
            let start = (time_offset + *s).max(0.0);
            let dur = (*e - *s).max(ranges::MIN_CLIP_DURATION * 2.0);
            let mut style = match base {
                Some(b) => TextStyle {
                    content: trimmed.to_owned(),
                    font_size,
                    max_width: 0.0,
                    max_height: 0.0,
                    ..b.clone()
                },
                None => TextStyle {
                    content: trimmed.to_owned(),
                    font_family: "Hanken Grotesk".to_owned(),
                    font_size,
                    font_weight: if mode == CaptionStyleMode::Phrase {
                        600.0
                    } else {
                        800.0
                    },
                    stroke_width: if mode == CaptionStyleMode::Phrase {
                        0.0
                    } else {
                        0.035
                    },
                    stroke_color: "#000000".to_owned(),
                    ..TextStyle::default()
                },
            };
            match mode {
                CaptionStyleMode::Karaoke => style.karaoke = 1,
                CaptionStyleMode::WordReveal => style.karaoke = 5,
                CaptionStyleMode::Phrase | CaptionStyleMode::PopWords => {}
            }
            Some(Command::AddTextClip {
                track_id: None,
                above: true,
                start,
                style: Some(style),
                duration: Some(dur),
                offset_y: Some(offset_y),
            })
        })
        .collect()
}

/// Returns `true` when `word` matches a common Vietnamese or English vocal
/// filler token (`"ừm"`, `"ờm"`, `"ờ"`, `"ừ"`, `"um"`, `"uh"`, `"erm"`, `"hmm"`).
pub fn is_filler_word(word: &str) -> bool {
    const FILLERS: &[&str] = &[
        "ừm", "ờm", "ưm", "ờ", "ừ", "ơ", "um", "uh", "uhm", "erm", "hmm", "hm",
    ];
    let norm = normalize_word(word);
    FILLERS.contains(&norm.as_str())
}

/// Generates commands to reframe the active timeline to `(target_width, target_height)`
/// (e.g. `1080x1920` for 9:16 TikTok/Reels/Shorts, `1080x1080` for 1:1, or
/// `1920x1080` for 16:9 YouTube) and automatically scales visual clips so they
/// fill the new frame without letterbox/pillarbox black bars.
pub fn smart_reframe_commands(
    project: &Project,
    target_width: u32,
    target_height: u32,
) -> Vec<Command> {
    if target_width == 0 || target_height == 0 {
        return Vec::new();
    }
    let timeline = project.active();
    let mut commands = Vec::new();

    let new_video = VideoSettings {
        width: target_width,
        height: target_height,
        ..timeline.video
    };
    commands.push(Command::SetTimelineVideo {
        timeline_id: timeline.id.clone(),
        video: new_video,
    });

    let target_aspect = target_width as f64 / target_height as f64;
    for clip in &timeline.clips {
        if !clip.kind.is_visual() {
            continue;
        }
        // Determine source aspect ratio from media bin (fallback to 16:9 if unknown).
        let source_aspect = project
            .media_by_id(&clip.media_id)
            .and_then(|m| Some(m.width? as f64 / m.height?.max(1) as f64))
            .unwrap_or(16.0 / 9.0);

        // Because the engine fits a clip inside the frame at scale = 1.0, the
        // multiplier needed to cover ("fill") the target aspect without black
        // bars is max(source_aspect / target_aspect, target_aspect / source_aspect).
        let fill_scale = (source_aspect / target_aspect)
            .max(target_aspect / source_aspect)
            .clamp(ranges::MIN_SCALE, ranges::MAX_SCALE);

        commands.push(Command::SetClipTransform {
            clip_id: clip.id.clone(),
            scale: Some(fill_scale),
            offset_x: Some(0.0),
            offset_y: Some(0.0),
            rotation: None,
            stretch_x: None,
            stretch_y: None,
        });
    }

    commands
}

/// Computes the weighted horizontal center-of-mass `u` in `0.0..=1.0` from an
/// 8-bit subject probability mask (`width * height` row-major bytes).
///
/// Upper-frame rows (`y < 0.6 * height`, where a speaker's face and shoulders
/// sit) receive double weight so hand gestures near the bottom edge do not
/// yank the camera sideways. Returns `None` when the mask is blank.
pub fn mask_horizontal_center(mask: &[u8], width: u32, height: u32) -> Option<f64> {
    if width == 0 || height == 0 || mask.len() < (width as usize).saturating_mul(height as usize) {
        return None;
    }
    let w = width as usize;
    let h = height as usize;
    let head_rows = (h * 3) / 5;
    let mut weighted_x = 0.0_f64;
    let mut total_weight = 0.0_f64;

    for y in 0..h {
        let row_weight = if y <= head_rows { 2.0 } else { 1.0 };
        let row = &mask[y * w..(y + 1) * w];
        for (x, &prob) in row.iter().enumerate() {
            if prob < 32 {
                continue;
            }
            let wt = f64::from(prob) * row_weight;
            let u = (x as f64 + 0.5) / w as f64;
            weighted_x += u * wt;
            total_weight += wt;
        }
    }

    // Require at least ~0.8% of the frame to hold a confident subject.
    let min_mass = (w * h) as f64 * 255.0 * 0.008;
    if total_weight < min_mass {
        None
    } else {
        Some((weighted_x / total_weight).clamp(0.0, 1.0))
    }
}

/// Smooths raw `(at_fraction, u_center)` speaker observations using a 3-point
/// temporal low-pass filter followed by camera-tripod deadzone hysteresis,
/// keeping the frame steady during small head nods and panning smoothly when
/// the speaker shifts position.
pub fn smooth_speaker_track(samples: &[(f64, f64)], deadzone: f64) -> Vec<(f64, f64)> {
    if samples.is_empty() {
        return Vec::new();
    }
    let dz = deadzone.clamp(0.0, 0.25);
    let mut filtered = Vec::with_capacity(samples.len());
    for i in 0..samples.len() {
        let prev = samples[i.saturating_sub(1)].1;
        let curr = samples[i].1;
        let next = samples[(i + 1).min(samples.len() - 1)].1;
        let smooth_u = (0.25 * prev + 0.5 * curr + 0.25 * next).clamp(0.0, 1.0);
        filtered.push((samples[i].0.clamp(0.0, 1.0), smooth_u));
    }

    let mut locked = Vec::with_capacity(filtered.len());
    let mut anchor_u = filtered[0].1;
    locked.push((filtered[0].0, anchor_u));
    for &(at, u) in &filtered[1..] {
        if (u - anchor_u).abs() > dz {
            anchor_u = u;
        }
        locked.push((at, anchor_u));
    }

    // Prune interior points whose `u` matches both neighbors so we emit clean,
    // minimal eased keyframes.
    let mut keyframes = Vec::with_capacity(locked.len());
    for i in 0..locked.len() {
        let keep = i == 0
            || i + 1 == locked.len()
            || (locked[i].1 - locked[i - 1].1).abs() > 1e-4
            || (locked[i + 1].1 - locked[i].1).abs() > 1e-4;
        if keep {
            keyframes.push(locked[i]);
        }
    }
    keyframes
}

/// Converts a normalized horizontal subject position `u` (`0.0` left, `0.5`
/// center, `1.0` right) into the exact `Clip::offset_x` value needed to center
/// the subject inside `target_aspect` when scaled to fill without black bars.
pub fn speaker_offset_x_for_center(u: f64, source_aspect: f64, target_aspect: f64) -> f64 {
    if source_aspect <= target_aspect || target_aspect <= 0.0 {
        return 0.0;
    }
    let fill_scale = (source_aspect / target_aspect).clamp(ranges::MIN_SCALE, ranges::MAX_SCALE);
    let max_pan = (0.5 * (fill_scale - 1.0)).clamp(0.0, ranges::MAX_OFFSET);
    ((0.5 - u.clamp(0.0, 1.0)) * fill_scale).clamp(-max_pan, max_pan)
}

/// Reframes the active timeline to `(target_width, target_height)` and applies
/// smoothed `KeyProperty::OffsetX` speaker-tracking keyframes from `clip_tracks`
/// (`clip_id -> Vec<(at_fraction, u_center)>`) so speakers stay centered inside
/// 9:16 vertical or 1:1 square frames without exposing black bars.
pub fn tracked_reframe_commands(
    project: &Project,
    target_width: u32,
    target_height: u32,
    clip_tracks: &std::collections::BTreeMap<String, Vec<(f64, f64)>>,
) -> Vec<Command> {
    if target_width == 0 || target_height == 0 {
        return Vec::new();
    }
    let timeline = project.active();
    let mut commands = Vec::new();

    commands.push(Command::SetTimelineVideo {
        timeline_id: timeline.id.clone(),
        video: VideoSettings {
            width: target_width,
            height: target_height,
            ..timeline.video
        },
    });

    let target_aspect = target_width as f64 / target_height as f64;
    for clip in &timeline.clips {
        if !clip.kind.is_visual() {
            continue;
        }
        let source_aspect = project
            .media_by_id(&clip.media_id)
            .and_then(|m| Some(m.width? as f64 / m.height?.max(1) as f64))
            .unwrap_or(16.0 / 9.0);
        let fill_scale = (source_aspect / target_aspect)
            .max(target_aspect / source_aspect)
            .clamp(ranges::MIN_SCALE, ranges::MAX_SCALE);

        commands.push(Command::ClearClipKeys {
            clip_id: clip.id.clone(),
            property: KeyProperty::OffsetX,
        });

        let smoothed = clip_tracks
            .get(&clip.id)
            .map(|pts| smooth_speaker_track(pts, 0.04))
            .unwrap_or_default();

        let initial_offset_x = smoothed
            .first()
            .map(|&(_, u)| speaker_offset_x_for_center(u, source_aspect, target_aspect))
            .unwrap_or(0.0);

        commands.push(Command::SetClipTransform {
            clip_id: clip.id.clone(),
            scale: Some(fill_scale),
            offset_x: Some(initial_offset_x),
            offset_y: Some(0.0),
            rotation: None,
            stretch_x: None,
            stretch_y: None,
        });

        if smoothed.len() >= 2
            && smoothed
                .iter()
                .any(|&(_, u)| (u - smoothed[0].1).abs() > 1e-3)
        {
            for (at, u) in smoothed {
                let offset_x = speaker_offset_x_for_center(u, source_aspect, target_aspect);
                commands.push(Command::SetClipKey {
                    clip_id: clip.id.clone(),
                    property: KeyProperty::OffsetX,
                    at,
                    value: offset_x,
                    ease: KeyEase::IN_OUT,
                });
            }
        }
    }

    commands
}

// ============================================================================
// Step 2: Transcript-Based Video Editing & Filler Word Removal
// ============================================================================

/// A timed word anchored to clip-local source seconds (`0..clip_duration * speed`),
/// used for Descript-style text-based video editing and filler-word removal.
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptWord {
    /// Start time in clip-local source seconds.
    pub start: f64,
    /// End time in clip-local source seconds.
    pub end: f64,
    /// The spoken word text.
    pub word: String,
}

/// Subdivides segment-level `(start_sec, end_sec, text)` tuples proportionally
/// by character count into [`TranscriptWord`]s when explicit token timestamps
/// are unavailable.
pub fn words_from_segments(segments: &[(f64, f64, String)]) -> Vec<TranscriptWord> {
    let mut out = Vec::new();
    for (seg_start, seg_end, text) in segments {
        let tokens: Vec<&str> = text.split_whitespace().collect();
        if tokens.is_empty() || *seg_end <= *seg_start {
            continue;
        }
        let span = *seg_end - *seg_start;
        let total_chars: usize = tokens.iter().map(|w| w.chars().count().max(1)).sum();
        let mut cursor = *seg_start;
        for (idx, tok) in tokens.iter().enumerate() {
            let weight = tok.chars().count().max(1) as f64 / total_chars.max(1) as f64;
            let end = if idx + 1 == tokens.len() {
                *seg_end
            } else {
                (cursor + span * weight).min(*seg_end)
            };
            out.push(TranscriptWord {
                start: cursor,
                end: end.max(cursor + 0.02),
                word: (*tok).to_owned(),
            });
            cursor = end;
        }
    }
    out
}

/// Formats timed [`TranscriptWord`]s into a single clean, space-separated
/// editable transcript string.
pub fn format_editable_transcript(words: &[TranscriptWord]) -> String {
    words
        .iter()
        .map(|w| w.word.trim())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Normalizes a word token for case- and punctuation-insensitive alignment.
fn normalize_word(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// Merges sorted `(start, end)` cut intervals that touch or sit within
/// `merge_gap_secs` of one another, shrinking each edge inward by `pad_secs`
/// so adjacent kept words are never clipped.
fn merge_cut_intervals(
    raw: &[(f64, f64)],
    merge_gap_secs: f64,
    pad_secs: f64,
) -> Vec<(f64, f64)> {
    if raw.is_empty() {
        return Vec::new();
    }
    let mut sorted = raw.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (s, e) in sorted {
        if e <= s {
            continue;
        }
        if let Some(last) = merged.last_mut()
            && s - last.1 <= merge_gap_secs
        {
            last.1 = last.1.max(e);
        } else {
            merged.push((s, e));
        }
    }

    merged
        .into_iter()
        .filter_map(|(s, e)| {
            let span = e - s;
            let pad = pad_secs.min(span * 0.25);
            let s_pad = s + pad;
            let e_pad = e - pad;
            (e_pad - s_pad >= ranges::MIN_CLIP_DURATION * 1.5).then_some((s_pad, e_pad))
        })
        .collect()
}

/// Detects Vietnamese and English vocal filler words (e.g. `"ừm"`, `"ờm"`,
/// `"ờ"`, `"ừ"`, `"à"`, `"um"`, `"uh"`, `"erm"`, `"hmm"`, plus conversational
/// two-word crutches like `"kiểu như"`, `"thì là"` when `aggressive` is set)
/// and returns merged `(start_sec, end_sec)` cut intervals in source seconds.
pub fn find_filler_word_spans(words: &[TranscriptWord], aggressive: bool) -> Vec<(f64, f64)> {
    const SINGLE_FILLERS: &[&str] = &[
        "ừm", "ờm", "ưm", "ờ", "ừ", "ơ", "um", "uh", "uhm", "erm", "hmm", "hm",
    ];
    const HESITATION_A: &[&str] = &["à", "ah", "er"];
    const CRUTCH_BIGRAMS: &[(&str, &str)] = &[
        ("kiểu", "như"),
        ("thì", "là"),
        ("nghĩa", "là"),
        ("you", "know"),
        ("i", "mean"),
    ];

    let norm: Vec<String> = words.iter().map(|w| normalize_word(&w.word)).collect();
    let mut marked = vec![false; words.len()];

    for i in 0..words.len() {
        let token = norm[i].as_str();
        if SINGLE_FILLERS.contains(&token) {
            marked[i] = true;
            continue;
        }
        // "à" / "ah" is treated as a hesitation filler when followed by a
        // punctuation pause or >= 180ms gap, or at the very start of a phrase.
        if HESITATION_A.contains(&token) {
            let has_punct = words[i].word.ends_with([',', '.', '…', ';']);
            let pause_after = words
                .get(i + 1)
                .is_none_or(|next| next.start - words[i].end >= 0.18);
            let pause_before = i == 0 || words[i].start - words[i - 1].end >= 0.25;
            if has_punct || (pause_before && pause_after) || aggressive {
                marked[i] = true;
                continue;
            }
        }
        if aggressive
            && i + 1 < words.len()
            && CRUTCH_BIGRAMS.contains(&(token, norm[i + 1].as_str()))
        {
            marked[i] = true;
            marked[i + 1] = true;
        }
    }

    let raw: Vec<(f64, f64)> = words
        .iter()
        .zip(marked)
        .filter_map(|(w, is_filler)| is_filler.then_some((w.start, w.end)))
        .collect();
    merge_cut_intervals(&raw, 0.18, 0.015)
}

/// Aligns `original` timed words against `edited_text` (case- and
/// punctuation-insensitively) and returns source-second `(start, end)` cut
/// spans for every deleted word, phrase, or sentence.
pub fn transcript_edit_spans(original: &[TranscriptWord], edited_text: &str) -> Vec<(f64, f64)> {
    if original.is_empty() {
        return Vec::new();
    }
    let orig_norm: Vec<String> = original.iter().map(|w| normalize_word(&w.word)).collect();
    let edit_norm: Vec<String> = edited_text
        .split_whitespace()
        .map(normalize_word)
        .filter(|w| !w.is_empty())
        .collect();

    if edit_norm.is_empty() {
        return Vec::new();
    }

    let n = orig_norm.len();
    let m = edit_norm.len();
    // Exact LCS dynamic programming for transcripts up to 2,500 words; greedy
    // lookahead window alignment for very long recordings so memory stays O(N).
    let kept = if n.saturating_mul(m) <= 6_250_000 {
        let stride = m + 1;
        let mut dp = vec![0u32; (n + 1) * stride];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                dp[i * stride + j] = if !orig_norm[i].is_empty() && orig_norm[i] == edit_norm[j] {
                    1 + dp[(i + 1) * stride + j + 1]
                } else {
                    dp[(i + 1) * stride + j].max(dp[i * stride + j + 1])
                };
            }
        }
        let mut kept_flags = vec![false; n];
        let (mut i, mut j) = (0, 0);
        while i < n && j < m {
            if !orig_norm[i].is_empty() && orig_norm[i] == edit_norm[j] {
                kept_flags[i] = true;
                i += 1;
                j += 1;
            } else if dp[(i + 1) * stride + j] >= dp[i * stride + j + 1] {
                i += 1;
            } else {
                j += 1;
            }
        }
        kept_flags
    } else {
        let mut kept_flags = vec![false; n];
        let mut j = 0;
        for i in 0..n {
            if orig_norm[i].is_empty() {
                kept_flags[i] = true;
                continue;
            }
            let hi = (j + 64).min(m);
            if let Some(offset) = edit_norm[j..hi].iter().position(|e| e == &orig_norm[i]) {
                kept_flags[i] = true;
                j += offset + 1;
            }
        }
        kept_flags
    };

    // Bridge short natural pauses between consecutive deleted words so cutting
    // a whole sentence leaves no dead air behind.
    let mut raw = Vec::new();
    let mut idx = 0;
    while idx < n {
        if kept[idx] {
            idx += 1;
            continue;
        }
        let start = if idx > 0 && kept[idx - 1] {
            // Cut halfway into the preceding micro-pause when deleting mid-stream.
            let prev_end = original[idx - 1].end;
            if original[idx].start - prev_end <= 0.35 {
                0.5 * (prev_end + original[idx].start)
            } else {
                original[idx].start
            }
        } else {
            original[idx].start
        };
        let mut end = original[idx].end;
        while idx + 1 < n && !kept[idx + 1] {
            idx += 1;
            end = end.max(original[idx].end);
        }
        if idx + 1 < n && kept[idx + 1] && original[idx + 1].start - end <= 0.35 {
            end = 0.5 * (end + original[idx + 1].start);
        }
        raw.push((start, end));
        idx += 1;
    }

    merge_cut_intervals(&raw, 0.22, 0.01)
}

/// Generates reverse-order ripple cut commands that delete every word/sentence
/// omitted from `edited_text` out of `clip_id` in one undoable batch.
pub fn transcript_edit_commands(
    clip_id: &str,
    clip_start: f64,
    clip_duration: f64,
    clip_speed: f64,
    original: &[TranscriptWord],
    edited_text: &str,
) -> Vec<Command> {
    let spans = transcript_edit_spans(original, edited_text);
    remove_silence_commands(clip_id, clip_start, clip_duration, clip_speed, &spans)
}

/// Generates reverse-order ripple cut commands that excise detected Vietnamese
/// and English filler words from `clip_id` in one undoable batch.
pub fn remove_filler_commands(
    clip_id: &str,
    clip_start: f64,
    clip_duration: f64,
    clip_speed: f64,
    words: &[TranscriptWord],
    aggressive: bool,
) -> Vec<Command> {
    let spans = find_filler_word_spans(words, aggressive);
    remove_silence_commands(clip_id, clip_start, clip_duration, clip_speed, &spans)
}

// ============================================================================
// Step 4: Auto Viral Shorts Finder (1 Long Video -> N Vertical 9:16 Shorts)
// ============================================================================

/// One high-engagement highlight window selected from a long recording for
/// automatic conversion into a vertical 9:16 Short.
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortHighlight {
    /// Start time in source seconds.
    pub start: f64,
    /// End time in source seconds.
    pub end: f64,
    /// Composite engagement score (`0.0..=1.0`).
    pub score: f64,
    /// Short descriptive label derived from the opening hook words.
    pub title: String,
}

/// Scores a long recording's audio energy, vocal dynamics, speech density, and
/// Vietnamese/English hook keywords to extract up to `count` non-overlapping
/// highlight windows (`min_short_secs..=max_short_secs`), snapped to clean
/// sentence or pause boundaries.
pub fn find_viral_highlights(
    samples: &[f32],
    sample_rate: u32,
    channels: u32,
    words: &[TranscriptWord],
    total_duration: f64,
    count: usize,
    min_short_secs: f64,
    max_short_secs: f64,
) -> Vec<ShortHighlight> {
    let count = count.clamp(1, 20);
    let min_len = min_short_secs.clamp(5.0, 55.0);
    let max_len = max_short_secs.clamp(min_len + 2.0, 60.0);
    if total_duration < min_len {
        if total_duration >= 3.0 {
            return vec![ShortHighlight {
                start: 0.0,
                end: total_duration,
                score: 1.0,
                title: hook_title_for_window(words, 0.0, total_duration, 1),
            }];
        }
        return Vec::new();
    }

    // Build 0.5-second bins across `0..total_duration`.
    let bin_sec = 0.5_f64;
    let num_bins = ((total_duration / bin_sec).ceil() as usize).max(1);
    let mut rms_bins = vec![0.0_f64; num_bins];

    if !samples.is_empty() && sample_rate > 0 && channels > 0 {
        let ch = channels as usize;
        let frames_per_bin = ((sample_rate as f64 * bin_sec).round() as usize).max(1);
        let total_frames = samples.len() / ch;
        for (b, slot) in rms_bins.iter_mut().enumerate() {
            let f0 = b * frames_per_bin;
            if f0 >= total_frames {
                break;
            }
            let f1 = (f0 + frames_per_bin).min(total_frames);
            let slice = &samples[f0 * ch..f1 * ch];
            let mean_sq =
                slice.iter().map(|&s| f64::from(s) * f64::from(s)).sum::<f64>()
                    / (slice.len().max(1) as f64);
            *slot = mean_sq.sqrt();
        }
    }

    let peak_rms = rms_bins.iter().copied().fold(1e-6_f64, f64::max);
    for r in &mut rms_bins {
        *r = (*r / peak_rms).clamp(0.0, 1.0);
    }

    // Dynamic vocal excitement (local first-difference of normalized RMS).
    let mut flux_bins = vec![0.0_f64; num_bins];
    for i in 1..num_bins {
        flux_bins[i] = (rms_bins[i] - rms_bins[i - 1]).abs().min(1.0);
    }

    // Transcript-driven hook & speech density bonus per bin.
    const HOOK_WORDS: &[&str] = &[
        "bí", "quyết", "quan", "trọng", "đột", "phá", "sai", "lầm", "mẹo", "tại", "sao", "cách",
        "nhất", "đỉnh", "secret", "mistake", "important", "why", "how", "best", "tip", "hack",
    ];
    let mut text_bins = vec![0.0_f64; num_bins];
    for w in words {
        let b = ((w.start / bin_sec).floor() as usize).min(num_bins - 1);
        let norm = normalize_word(&w.word);
        let mut bonus = 0.25;
        if HOOK_WORDS.contains(&norm.as_str()) {
            bonus += 0.45;
        }
        if w.word.contains(['?', '!']) {
            bonus += 0.35;
        }
        text_bins[b] = (text_bins[b] + bonus).min(1.0);
    }

    let has_words = !words.is_empty();
    let bin_scores: Vec<f64> = (0..num_bins)
        .map(|i| {
            // Penalize near-silence bins heavily so dead air never ranks high.
            let silence_gate = if rms_bins[i] < 0.05 && (!has_words || text_bins[i] == 0.0) {
                0.1
            } else {
                1.0
            };
            let raw = if has_words {
                0.42 * rms_bins[i] + 0.23 * flux_bins[i] + 0.35 * text_bins[i]
            } else {
                0.65 * rms_bins[i] + 0.35 * flux_bins[i]
            };
            (raw * silence_gate).clamp(0.0, 1.0)
        })
        .collect();

    // Prefix sum for O(1) window scoring.
    let mut prefix = vec![0.0_f64; num_bins + 1];
    for i in 0..num_bins {
        prefix[i + 1] = prefix[i] + bin_scores[i];
    }

    let target_len = ((min_len + max_len) * 0.5).min(total_duration);
    let win_bins = ((target_len / bin_sec).round() as usize).clamp(1, num_bins);

    let mut candidates: Vec<(f64, f64, f64)> = Vec::new();
    for start_bin in 0..=num_bins.saturating_sub(win_bins) {
        let end_bin = (start_bin + win_bins).min(num_bins);
        let mean_score = (prefix[end_bin] - prefix[start_bin]) / ((end_bin - start_bin) as f64);
        let raw_start = start_bin as f64 * bin_sec;
        let raw_end = (end_bin as f64 * bin_sec).min(total_duration);
        let (snapped_start, snapped_end) =
            snap_window_to_sentences(words, raw_start, raw_end, min_len, max_len, total_duration);
        candidates.push((snapped_start, snapped_end, mean_score));
    }

    // Sort highest score first and apply non-maximum suppression (no overlap).
    candidates.sort_by(|a, b| b.2.total_cmp(&a.2));
    let mut chosen: Vec<ShortHighlight> = Vec::with_capacity(count);
    for (s, e, score) in candidates {
        if chosen.len() >= count {
            break;
        }
        let overlaps = chosen
            .iter()
            .any(|c| s < c.end + 3.0 && e > c.start - 3.0);
        if !overlaps {
            let idx = chosen.len() + 1;
            chosen.push(ShortHighlight {
                start: s,
                end: e,
                score,
                title: hook_title_for_window(words, s, e, idx),
            });
        }
    }

    // Return in chronological source order so Short #1..#N follow the talk.
    chosen.sort_by(|a, b| a.start.total_cmp(&b.start));
    for (i, item) in chosen.iter_mut().enumerate() {
        if item.title.starts_with("Highlight ") {
            item.title = format!("Highlight {}", i + 1);
        }
    }
    chosen
}

fn snap_window_to_sentences(
    words: &[TranscriptWord],
    raw_start: f64,
    raw_end: f64,
    min_len: f64,
    max_len: f64,
    total_duration: f64,
) -> (f64, f64) {
    if words.is_empty() {
        return (raw_start, raw_end);
    }
    // Snap start to the nearest word that starts a sentence (after `.?!` or
    // pause >= 0.35s) within ±4.0s of `raw_start`.
    let mut best_start = raw_start;
    let mut best_dist = f64::MAX;
    for (i, w) in words.iter().enumerate() {
        let is_boundary = i == 0
            || words[i - 1].word.ends_with(['.', '!', '?', '。', '！', '？'])
            || w.start - words[i - 1].end >= 0.35;
        let dist = (w.start - raw_start).abs();
        if is_boundary && dist <= 4.0 && dist < best_dist {
            best_dist = dist;
            best_start = (w.start - 0.08).max(0.0);
        }
    }

    // Snap end to the nearest sentence-ending word within `[best_start + min_len, best_start + max_len]`.
    let min_e = (best_start + min_len).min(total_duration);
    let max_e = (best_start + max_len).min(total_duration);
    let desired_e = raw_end.clamp(min_e, max_e);
    let mut best_end = desired_e;
    let mut best_end_dist = f64::MAX;
    for (i, w) in words.iter().enumerate() {
        if w.end < min_e || w.end > max_e {
            continue;
        }
        let ends_sentence = w.word.ends_with(['.', '!', '?', '。', '！', '？'])
            || words.get(i + 1).is_none_or(|next| next.start - w.end >= 0.4);
        let dist = (w.end - desired_e).abs();
        if ends_sentence && dist < best_end_dist {
            best_end_dist = dist;
            best_end = (w.end + 0.12).min(total_duration);
        }
    }
    (best_start, best_end.max(best_start + min_len.min(total_duration - best_start)))
}

fn hook_title_for_window(words: &[TranscriptWord], start: f64, end: f64, index: usize) -> String {
    let snippet: Vec<&str> = words
        .iter()
        .filter(|w| w.start >= start - 0.1 && w.end <= end + 0.1)
        .take(5)
        .map(|w| w.word.trim())
        .filter(|w| !w.is_empty())
        .collect();
    if snippet.is_empty() {
        format!("Highlight {index}")
    } else {
        snippet.join(" ")
    }
}

/// Builds `highlights.len()` vertical 9:16 timelines (`1080 × 1920`), each
/// trimmed to `[h.start, h.end]`, reframed with speaker-tracking `OffsetX`
/// keyframes (`speaker_tracks[i]`), and topped with TikTok pop-in word-group
/// captions sliced from `words`.
///
/// Calls `run_cmd` for each [`Command`] (returning `Outcome::created_id`), so
/// the caller can wrap the entire multi-timeline build inside one undo gesture!
/// Returns the timeline IDs created.
pub fn execute_auto_shorts(
    media_id: &str,
    media_duration: f64,
    source_aspect: f64,
    base_video: VideoSettings,
    highlights: &[ShortHighlight],
    words: &[TranscriptWord],
    speaker_tracks: &[Vec<(f64, f64)>],
    mut run_cmd: impl FnMut(Command) -> Option<String>,
) -> Vec<String> {
    let mut created_timelines = Vec::with_capacity(highlights.len());
    let target_w = 1080_u32;
    let target_h = 1920_u32;
    let target_aspect = target_w as f64 / target_h as f64;
    let fill_scale = (source_aspect / target_aspect)
        .max(target_aspect / source_aspect)
        .clamp(ranges::MIN_SCALE, ranges::MAX_SCALE);

    for (idx, h) in highlights.iter().enumerate() {
        let short_dur = (h.end - h.start).max(ranges::MIN_CLIP_DURATION);
        let Some(tl_id) = run_cmd(Command::AddTimeline) else {
            continue;
        };
        let _ = run_cmd(Command::RenameTimeline {
            timeline_id: tl_id.clone(),
            name: format!("Short #{}: {}", idx + 1, h.title),
        });
        let _ = run_cmd(Command::SetTimelineVideo {
            timeline_id: tl_id.clone(),
            video: VideoSettings {
                width: target_w,
                height: target_h,
                ..base_video
            },
        });

        let Some(clip_id) = run_cmd(Command::AddClipAtFirstFree {
            media_id: media_id.to_owned(),
            start: 0.0,
        }) else {
            continue;
        };

        if h.start > 1e-4 {
            let _ = run_cmd(Command::TrimClip {
                clip_id: clip_id.clone(),
                edge: TrimEdge::Start,
                delta: h.start,
                ripple: true,
            });
        }
        let remaining_after_head = (media_duration - h.start).max(ranges::MIN_CLIP_DURATION);
        let tail_delta = short_dur - remaining_after_head;
        if tail_delta.abs() > 1e-4 {
            let _ = run_cmd(Command::TrimClip {
                clip_id: clip_id.clone(),
                edge: TrimEdge::End,
                delta: tail_delta,
                ripple: false,
            });
        }

        let _ = run_cmd(Command::UpdateClip {
            clip_id: clip_id.clone(),
            patch: ClipPatch {
                fade_in: Some(0.15_f64.min(short_dur * 0.1)),
                fade_out: Some(0.25_f64.min(short_dur * 0.15)),
                ..ClipPatch::default()
            },
        });

        let smoothed = speaker_tracks
            .get(idx)
            .map(|pts| smooth_speaker_track(pts, 0.04))
            .unwrap_or_default();
        let initial_offset_x = smoothed
            .first()
            .map(|&(_, u)| speaker_offset_x_for_center(u, source_aspect, target_aspect))
            .unwrap_or(0.0);

        let _ = run_cmd(Command::SetClipTransform {
            clip_id: clip_id.clone(),
            scale: Some(fill_scale),
            offset_x: Some(initial_offset_x),
            offset_y: Some(0.0),
            rotation: None,
            stretch_x: None,
            stretch_y: None,
        });

        if smoothed.len() >= 2
            && smoothed
                .iter()
                .any(|&(_, u)| (u - smoothed[0].1).abs() > 1e-3)
        {
            for (at, u) in smoothed {
                let offset_x = speaker_offset_x_for_center(u, source_aspect, target_aspect);
                let _ = run_cmd(Command::SetClipKey {
                    clip_id: clip_id.clone(),
                    property: KeyProperty::OffsetX,
                    at,
                    value: offset_x,
                    ease: KeyEase::IN_OUT,
                });
            }
        }

        // Slice transcript words inside `[h.start, h.end]` and generate punchy
        // TikTok pop-in captions along the Short!
        let local_words: Vec<&TranscriptWord> = words
            .iter()
            .filter(|w| w.end > h.start + 0.05 && w.start < h.end - 0.05)
            .collect();
        if !local_words.is_empty() {
            let mut cursor_words = Vec::new();
            let mut g_start = 0.0;
            let mut g_end = 0.0;
            for w in local_words {
                let ws = (w.start - h.start).clamp(0.0, short_dur);
                let we = (w.end - h.start).clamp(ws + 0.04, short_dur);
                if cursor_words.is_empty() {
                    g_start = ws;
                }
                g_end = we;
                cursor_words.push(w.word.as_str());
                let ends_clause =
                    w.word.ends_with(['.', ',', '!', '?', ';', ':', '。', '！', '？']);
                if cursor_words.len() >= 3 || ends_clause {
                    let text = cursor_words.join(" ");
                    cursor_words.clear();
                    let _ = run_cmd(Command::AddTextClip {
                        track_id: None,
                        above: true,
                        start: g_start,
                        style: Some(tiktok_caption_style(text, 0.058)),
                        duration: Some((g_end - g_start).max(0.18)),
                        offset_y: Some(0.28),
                    });
                }
            }
            if !cursor_words.is_empty() {
                let text = cursor_words.join(" ");
                let _ = run_cmd(Command::AddTextClip {
                    track_id: None,
                    above: true,
                    start: g_start,
                    style: Some(tiktok_caption_style(text, 0.058)),
                    duration: Some((g_end - g_start).max(0.18)),
                    offset_y: Some(0.28),
                });
            }
        }

        created_timelines.push(tl_id);
    }

    if let Some(first) = created_timelines.first() {
        let _ = run_cmd(Command::SelectTimeline {
            timeline_id: first.clone(),
        });
    }
    created_timelines
}

// ============================================================================
// Group 5: NKI AI Copilot — Vietnamese & English Natural Language Commands
// ============================================================================

/// High-level action parsed from a natural-language Vietnamese or English
/// NKI Copilot command.
#[derive(Clone, PartialEq, Debug)]
pub enum CopilotAction {
    /// Reframe the active timeline and auto-fill visual clips (e.g. 9:16, 1:1, 16:9).
    SmartReframe {
        /// Target frame width in pixels.
        width: u32,
        /// Target frame height in pixels.
        height: u32,
    },
    /// Change playback speed on all media clips in the active timeline.
    SetSpeedAll {
        /// Playback speed multiplier.
        speed: f64,
    },
    /// Close gaps between sequential clips on every track.
    RemoveGaps,
    /// Auto-cut silent segments from audio/video clips.
    RemoveSilence {
        /// Silence RMS threshold in dBFS (e.g. `-38.0`).
        threshold_db: f32,
        /// Minimum silence duration in seconds before cutting.
        min_silence_secs: f64,
    },
    /// Split clips on detected musical beats.
    BeatSync {
        /// Onset detection sensitivity multiplier.
        sensitivity: f32,
    },
    /// Add TikTok pop-in word-by-word captions starting at the playhead.
    AddWordCaptions {
        /// Script text to split into short word groups.
        text: String,
        /// Maximum number of words per pop-in title clip.
        max_words: usize,
    },
    /// Remove spoken filler words (`"ừm"`, `"ờ"`, `"um"`, `"uh"`, etc.) from a clip.
    RemoveFillers {
        /// Also cut two-word conversational crutches (`"kiểu như"`, `"thì là"`).
        aggressive: bool,
    },
    /// Cut video segments whose words were deleted from an editable transcript.
    TranscriptCut {
        /// Edited transcript text to align against the clip's timed words;
        /// empty asks the editor to load the transcript into the script box first.
        edited_text: String,
    },
    /// Automatically extract top viral highlights from a long video into
    /// multiple vertical 9:16 Shorts timelines with speaker tracking & captions.
    AutoShorts {
        /// Number of Shorts timelines to generate (`1..=20`).
        count: usize,
        /// Maximum duration in seconds per Short (`15.0..=60.0`).
        max_duration: f64,
    },
    /// 1-Click Studio Voice Cleanup: chains `chillstudio.denoise`,
    /// `chillstudio.enhance-voice`, and `chillstudio.loudness` (-16 LUFS) onto
    /// the target clip (or all audible clips on the active timeline).
    StudioVoice {
        /// Optional clip ID; `None` upgrades every audible clip on the timeline.
        clip_id: Option<String>,
    },
    /// Beat-Synced Auto-Montage: detects musical beats on an audio asset and
    /// lays/trims B-roll visual clips from the bin onto consecutive beat bars.
    BeatMontage,
    /// 1-Click Auto Ducking: smoothly lowers background music volume whenever
    /// spoken dialogue or captions are active on sibling tracks.
    AutoDuck,
}

// ============================================================================
// Step 5 Quick Wins: 1-Click Studio Voice Cleanup & Beat-Synced Auto-Montage
// ============================================================================

/// Visual bin asset descriptor passed to [`execute_beat_montage`].
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrollAsset {
    /// Bin media ID (`"m1"`, `"m2"`, ...).
    pub media_id: String,
    /// Media kind (`MediaKind::Video` or `MediaKind::Image`).
    pub kind: MediaKind,
    /// Probed duration in seconds when known (`None` for stills).
    pub duration: Option<f64>,
}

/// Generates [`Command::UpdateClip`] edits that attach (or refresh) the 3-stage
/// broadcast Studio Voice audio chain (`chillstudio.denoise` ->
/// `chillstudio.enhance-voice` -> `chillstudio.loudness` at `-16.0` LUFS) on
/// `clip_id` (or on every audible video/audio clip in the active timeline).
pub fn studio_voice_cleanup_commands(project: &Project, clip_id: Option<&str>) -> Vec<Command> {
    let timeline = project.active();
    let stage_specs: [(&str, &str, f64); 3] = [
        ("chillstudio.denoise", "strength", 55.0),
        ("chillstudio.enhance-voice", "amount", 65.0),
        ("chillstudio.loudness", "target", -16.0),
    ];

    timeline
        .clips
        .iter()
        .filter(|clip| {
            if let Some(target) = clip_id {
                return clip.id == target;
            }
            if clip.muted == Some(true) {
                return false;
            }
            match clip.kind {
                ClipKind::Audio => true,
                ClipKind::Video => project
                    .media_by_id(&clip.media_id)
                    .is_some_and(|m| m.has_audio),
                _ => false,
            }
        })
        .map(|clip| {
            // Preserve any user filters that are not part of the Studio Voice trio.
            let mut filters: Vec<AppliedFilter> = clip
                .filters
                .iter()
                .filter(|f| !stage_specs.iter().any(|(id, _, _)| f.id == *id))
                .cloned()
                .collect();
            for (effect_id, param_key, param_val) in stage_specs {
                let mut f = AppliedFilter::new(effect_id);
                f.params.insert(param_key.to_owned(), param_val);
                filters.push(f);
            }
            Command::UpdateClip {
                clip_id: clip.id.clone(),
                patch: ClipPatch {
                    filters: Some(filters),
                    ..ClipPatch::default()
                },
            }
        })
        .collect()
}

/// Builds a Beat-Synced Auto-Montage on the active timeline: places the music
/// clip (`audio_media_id`) from `0.0..audio_duration` and lays `broll_assets`
/// across consecutive musical beat intervals `[t_i, t_{i+1}]` on a dedicated
/// visual track, muting camera scratch audio and trimming each cut to land
/// cleanly on the beat.
///
/// Calls `run_cmd` for each [`Command`] (returning `Outcome::created_id`), so
/// the caller can wrap the entire montage inside one undo gesture. Returns the
/// number of B-roll cuts placed.
pub fn execute_beat_montage(
    audio_media_id: &str,
    audio_duration: f64,
    broll_assets: &[BrollAsset],
    beat_times: &[f64],
    mut run_cmd: impl FnMut(Command) -> Option<String>,
) -> usize {
    if broll_assets.is_empty() || audio_duration < 0.5 {
        return 0;
    }

    // 1. Place the music bed at t = 0.0 with a smooth tail fade-out.
    if let Some(music_clip_id) = run_cmd(Command::AddClipAtFirstFree {
        media_id: audio_media_id.to_owned(),
        start: 0.0,
    }) {
        let _ = run_cmd(Command::UpdateClip {
            clip_id: music_clip_id,
            patch: ClipPatch {
                fade_out: Some(0.8_f64.min(audio_duration * 0.15)),
                ..ClipPatch::default()
            },
        });
    }

    // 2. Build clean beat cut boundaries across `0.0..audio_duration` with a
    //    minimum cut length of 0.6s so edits feel musical rather than strobing.
    let mut cuts = vec![0.0_f64];
    for &b in beat_times {
        if b >= cuts.last().copied().unwrap_or(0.0) + 0.6 && b <= audio_duration - 0.5 {
            cuts.push(b);
        }
    }
    if cuts.len() < 2 {
        // Fallback when audio has weak transients: steady 2.0s musical bars.
        let mut t = 2.0;
        while t <= audio_duration - 0.6 {
            cuts.push(t);
            t += 2.0;
        }
    }
    cuts.push(audio_duration);

    // 3. Create a dedicated visual track at the top for B-roll montage clips.
    let Some(broll_track_id) = run_cmd(Command::AddTrack { bottom: false }) else {
        return 0;
    };

    let mut placed = 0usize;
    for (idx, window) in cuts.windows(2).enumerate() {
        let (t0, t1) = (window[0], window[1]);
        let interval_len = (t1 - t0).max(ranges::MIN_CLIP_DURATION);
        let asset = &broll_assets[idx % broll_assets.len()];

        let Some(clip_id) = run_cmd(Command::AddClip {
            media_id: asset.media_id.clone(),
            track_id: broll_track_id.clone(),
            start: t0,
            ripple: false,
        }) else {
            continue;
        };

        // Initial placed length in `chillstudio-project`: 5.0s for images or
        // unknown durations, otherwise `asset.duration`.
        let mut current_len = match asset.kind {
            MediaKind::Image => 5.0,
            _ => asset.duration.unwrap_or(5.0),
        };

        // If a video B-roll clip is shorter than the beat interval, gently
        // slow-motion it (down to 0.25x) so it covers the bar cleanly.
        if asset.kind == MediaKind::Video && current_len + 1e-4 < interval_len {
            let slow_speed = (current_len / interval_len).clamp(0.25, 1.0);
            let _ = run_cmd(Command::SetClipSpeed {
                clip_id: clip_id.clone(),
                speed: slow_speed,
            });
            current_len /= slow_speed;
        }

        let delta = interval_len - current_len;
        if delta.abs() > 1e-4 {
            let _ = run_cmd(Command::TrimClip {
                clip_id: clip_id.clone(),
                edge: TrimEdge::End,
                delta,
                ripple: false,
            });
        }

        // Mute embedded camera scratch audio on video B-roll so only the music plays.
        if asset.kind == MediaKind::Video {
            let _ = run_cmd(Command::UpdateClip {
                clip_id,
                patch: ClipPatch {
                    muted: Some(true),
                    ..ClipPatch::default()
                },
            });
        }

        placed += 1;
    }

    placed
}

/// Scans interleaved `f32` PCM samples and returns active speech/vocal intervals
/// `(start_sec, end_sec)` in source seconds where RMS exceeds `threshold_db`
/// (e.g. `-36.0` dBFS), merging gaps shorter than `merge_gap_secs` so music
/// stays smoothly ducked across natural word pauses.
pub fn find_speech_spans(
    samples: &[f32],
    sample_rate: u32,
    channels: u32,
    threshold_db: f32,
    min_speech_secs: f64,
    merge_gap_secs: f64,
) -> Vec<(f64, f64)> {
    if samples.is_empty() || sample_rate == 0 || channels == 0 {
        return Vec::new();
    }
    let ch = channels as usize;
    let total_frames = samples.len() / ch;
    if total_frames == 0 {
        return Vec::new();
    }
    let win = ((sample_rate as usize) / 25).max(1); // 40 ms window
    let linear_thresh = 10.0_f32.powf(threshold_db / 20.0);
    let mut raw: Vec<(f64, f64)> = Vec::new();
    let mut active_start: Option<f64> = None;

    let mut f = 0;
    while f < total_frames {
        let end = (f + win).min(total_frames);
        let slice = &samples[f * ch..end * ch];
        let rms = (slice.iter().map(|&s| s * s).sum::<f32>() / slice.len().max(1) as f32).sqrt();
        let t0 = f as f64 / sample_rate as f64;
        let t1 = end as f64 / sample_rate as f64;
        if rms >= linear_thresh {
            if active_start.is_none() {
                active_start = Some(t0);
            }
        } else if let Some(s0) = active_start.take() {
            raw.push((s0, t0));
        }
        if end == total_frames
            && let Some(s0) = active_start.take()
        {
            raw.push((s0, t1));
        }
        f = end;
    }

    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (s0, s1) in raw {
        if let Some(last) = merged.last_mut()
            && s0 - last.1 <= merge_gap_secs.max(0.05)
        {
            last.1 = last.1.max(s1);
        } else {
            merged.push((s0, s1));
        }
    }
    merged
        .into_iter()
        .filter(|(s0, s1)| s1 - s0 >= min_speech_secs.max(0.08))
        .collect()
}

/// Builds [`Command`]s that smoothly duck `music_clip_id`'s [`KeyProperty::Volume`]
/// down to `base_volume * duck_ratio` (e.g. `0.22` ≈ `-13 dB`) across every
/// timeline-space `(start_sec, end_sec)` interval in `speech_spans`.
pub fn auto_duck_commands(
    music_clip_id: &str,
    music_start: f64,
    music_duration: f64,
    base_volume: f64,
    speech_spans: &[(f64, f64)],
    duck_ratio: f64,
) -> Vec<Command> {
    if music_duration <= 0.05 || speech_spans.is_empty() {
        return Vec::new();
    }
    let m_end = music_start + music_duration;
    let mut clipped: Vec<(f64, f64)> = speech_spans
        .iter()
        .filter_map(|&(s0, s1)| {
            let a = s0.max(music_start);
            let b = s1.min(m_end);
            (b - a >= 0.08).then_some((a, b))
        })
        .collect();
    if clipped.is_empty() {
        return Vec::new();
    }
    clipped.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (a, b) in clipped {
        if let Some(last) = merged.last_mut()
            && a - last.1 <= 0.50
        {
            last.1 = last.1.max(b);
        } else {
            merged.push((a, b));
        }
    }

    let base_v = base_volume.max(0.05);
    let duck_v = (base_v * duck_ratio.clamp(0.05, 0.85)).max(0.0);
    let ramp_down = 0.22_f64;
    let ramp_up = 0.36_f64;

    let mut commands = vec![Command::ClearClipKeys {
        clip_id: music_clip_id.to_owned(),
        property: KeyProperty::Volume,
    }];
    let to_at = |t: f64| ((t - music_start) / music_duration).clamp(0.0, 1.0);

    // Anchor head at normal volume unless speech already starts at the very head.
    if merged[0].0 > music_start + 0.05 {
        commands.push(Command::SetClipKey {
            clip_id: music_clip_id.to_owned(),
            property: KeyProperty::Volume,
            at: 0.0,
            value: base_v,
            ease: KeyEase::LINEAR,
        });
    }

    for &(s0, s1) in &merged {
        let pre = (s0 - ramp_down).max(music_start);
        if pre > music_start + 0.01 {
            commands.push(Command::SetClipKey {
                clip_id: music_clip_id.to_owned(),
                property: KeyProperty::Volume,
                at: to_at(pre),
                value: base_v,
                ease: KeyEase::LINEAR,
            });
        }
        commands.push(Command::SetClipKey {
            clip_id: music_clip_id.to_owned(),
            property: KeyProperty::Volume,
            at: to_at(s0),
            value: duck_v,
            ease: KeyEase::IN_OUT,
        });
        commands.push(Command::SetClipKey {
            clip_id: music_clip_id.to_owned(),
            property: KeyProperty::Volume,
            at: to_at(s1),
            value: duck_v,
            ease: KeyEase::LINEAR,
        });
        let post = (s1 + ramp_up).min(m_end);
        if post > s1 + 0.02 {
            commands.push(Command::SetClipKey {
                clip_id: music_clip_id.to_owned(),
                property: KeyProperty::Volume,
                at: to_at(post),
                value: base_v,
                ease: KeyEase::IN_OUT,
            });
        }
    }
    commands
}

/// Parses a natural-language Vietnamese or English command (with or without a
/// leading `/`) into a structured [`CopilotAction`].
pub fn parse_copilot_prompt(prompt: &str) -> Option<CopilotAction> {
    let trimmed = prompt.trim().trim_start_matches('/').trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_lowercase();

    // 1. Word-by-word / TikTok caption prefix:
    //    "[tiktok] ...", "[word] ...", "tiktok: ...", "phụ đề tiktok: ..."
    for prefix in [
        "[tiktok]",
        "[word]",
        "tiktok:",
        "phụ đề tiktok:",
        "phu de tiktok:",
        "caption tiktok:",
    ] {
        if lower.starts_with(prefix) {
            let content = trimmed[prefix.len()..].trim();
            if !content.is_empty() {
                return Some(CopilotAction::AddWordCaptions {
                    text: content.to_owned(),
                    max_words: 3,
                });
            }
        }
    }

    // 1b. Transcript-based video editing ("[edit] ...", "/edit ...", "/cắt theo chữ: ..."):
    for prefix in [
        "[edit]",
        "edit:",
        "cắt theo chữ:",
        "cat theo chu:",
        "sửa chữ:",
    ] {
        if lower.starts_with(prefix) {
            let content = trimmed[prefix.len()..].trim();
            return Some(CopilotAction::TranscriptCut {
                edited_text: content.to_owned(),
            });
        }
    }
    if lower == "edit"
        || lower == "transcript"
        || lower == "soạn chữ"
        || lower == "sửa video bằng chữ"
    {
        return Some(CopilotAction::TranscriptCut {
            edited_text: String::new(),
        });
    }

    // 1c. Filler-word removal ("/xóa từ đệm", "/filler", "/lọc từ thừa"):
    if lower.contains("từ đệm")
        || lower.contains("tu dem")
        || lower.contains("từ thừa")
        || lower.contains("filler")
        || lower.contains("ừm ờ")
    {
        let aggressive =
            lower.contains("mạnh") || lower.contains("aggressive") || lower.contains("kiểu như");
        return Some(CopilotAction::RemoveFillers { aggressive });
    }

    // 1d. Auto Viral Shorts Finder ("/tạo 5 shorts", "/auto shorts", "/cắt 3 clip ngắn"):
    if (lower.contains("tạo") && lower.contains("short"))
        || lower.contains("auto short")
        || lower.contains("viral short")
        || lower.contains("cắt thành short")
        || lower.contains("clip ngắn")
        || lower.contains("highlight")
    {
        let count = extract_number(&lower)
            .map(|n| (n.round() as usize).clamp(1, 15))
            .unwrap_or(3);
        return Some(CopilotAction::AutoShorts {
            count,
            max_duration: 45.0,
        });
    }

    // 1e. 1-Click Studio Voice Cleanup ("/lọc ồn", "/khử ồn", "/studio voice", "/làm sạch giọng"):
    if lower.contains("lọc ồn")
        || lower.contains("loc on")
        || lower.contains("khử ồn")
        || lower.contains("khu on")
        || lower.contains("studio voice")
        || lower.contains("enhance voice")
        || lower.contains("làm sạch giọng")
        || lower.contains("lam sach giong")
        || lower.contains("denoise")
    {
        return Some(CopilotAction::StudioVoice { clip_id: None });
    }

    // 1f. Beat-Synced Auto-Montage ("/montage", "/dựng theo nhạc", "/ghép b-roll theo beat"):
    if lower.contains("montage")
        || lower.contains("dựng theo nhạc")
        || lower.contains("dung theo nhac")
        || lower.contains("b-roll")
        || lower.contains("broll")
        || (lower.contains("ghép") && (lower.contains("nhạc") || lower.contains("beat")))
    {
        return Some(CopilotAction::BeatMontage);
    }

    // 2. Smart Reframe (9:16 vertical, 1:1 square, 16:9 landscape):
    if lower.contains("9:16")
        || lower.contains("khung dọc")
        || lower.contains("video dọc")
        || lower.contains("chuyển sang dọc")
        || lower.contains("reframe vertical")
        || lower.contains("shorts")
        || lower.contains("reels")
    {
        return Some(CopilotAction::SmartReframe {
            width: 1080,
            height: 1920,
        });
    }
    if lower.contains("1:1") || lower.contains("khung vuông") || lower.contains("video vuông") {
        return Some(CopilotAction::SmartReframe {
            width: 1080,
            height: 1080,
        });
    }
    if lower.contains("16:9") || lower.contains("khung ngang") || lower.contains("video ngang") {
        return Some(CopilotAction::SmartReframe {
            width: 1920,
            height: 1080,
        });
    }

    // 3. Auto Silence Removal:
    if lower.contains("khoảng lặng")
        || lower.contains("khoang lang")
        || lower.contains("im lặng")
        || lower.contains("silence")
        || lower.contains("cắt đoạn im")
    {
        return Some(CopilotAction::RemoveSilence {
            threshold_db: -38.0,
            min_silence_secs: 0.4,
        });
    }

    // 4. Auto Beat Sync:
    if lower.contains("beat")
        || lower.contains("nhịp nhạc")
        || lower.contains("nhip nhac")
        || lower.contains("theo nhịp")
    {
        return Some(CopilotAction::BeatSync { sensitivity: 1.3 });
    }

    // 5. Remove timeline gaps:
    if lower.contains("khoảng trống")
        || lower.contains("khoang trong")
        || lower.contains("dồn clip")
        || lower.contains("close gap")
        || lower.contains("remove gap")
    {
        return Some(CopilotAction::RemoveGaps);
    }

    // 6. Speed changes ("tăng tốc 1.5x", "speed 2x", "chậm 0.5x"):
    if lower.contains("dìm nhạc")
        || lower.contains("dim nhac")
        || lower.contains("hạ nhạc")
        || lower.contains("ha nhac")
        || lower.contains("auto duck")
        || lower.contains("duck music")
    {
        return Some(CopilotAction::AutoDuck);
    }

    if lower.contains("tăng tốc")
        || lower.contains("tang toc")
        || lower.contains("chậm")
        || lower.contains("tốc độ")
        || lower.contains("toc do")
        || lower.contains("speed")
    {
        let speed = extract_number(&lower).unwrap_or_else(|| {
            if lower.contains("chậm") || lower.contains("slow") {
                0.5
            } else {
                1.5
            }
        });
        return Some(CopilotAction::SetSpeedAll {
            speed: speed.clamp(ranges::MIN_SPEED, ranges::MAX_SPEED),
        });
    }

    None
}

fn extract_number(text: &str) -> Option<f64> {
    for token in text.split(|c: char| !c.is_ascii_digit() && c != '.') {
        let cleaned = token.trim_matches('.');
        if !cleaned.is_empty()
            && let Ok(val) = cleaned.parse::<f64>()
            && val > 0.0
        {
            return Some(val);
        }
    }
    None
}

/// Generates pure timeline commands for [`CopilotAction`] variants that do not
/// require decoding external media files (`SmartReframe`, `SetSpeedAll`,
/// `RemoveGaps`, `AddWordCaptions`).
pub fn copilot_timeline_commands(
    project: &Project,
    action: &CopilotAction,
    playhead: f64,
) -> Vec<Command> {
    let timeline = project.active();
    match action {
        CopilotAction::SmartReframe { width, height } => {
            smart_reframe_commands(project, *width, *height)
        }
        CopilotAction::SetSpeedAll { speed } => timeline
            .clips
            .iter()
            .filter(|c| matches!(c.kind, ClipKind::Video | ClipKind::Audio))
            .map(|c| Command::SetClipSpeed {
                clip_id: c.id.clone(),
                speed: *speed,
            })
            .collect(),
        CopilotAction::RemoveGaps => {
            let mut moves = Vec::new();
            for track in &timeline.tracks {
                let mut track_clips: Vec<_> = timeline
                    .clips
                    .iter()
                    .filter(|c| c.track_id == track.id)
                    .collect();
                track_clips.sort_by(|a, b| a.start.total_cmp(&b.start));
                let mut cursor = 0.0;
                for clip in track_clips {
                    if (clip.start - cursor).abs() > 1e-4 {
                        moves.push(ClipMove {
                            clip_id: clip.id.clone(),
                            track_id: track.id.clone(),
                            start: cursor,
                        });
                    }
                    cursor += clip.duration;
                }
            }
            if moves.is_empty() {
                Vec::new()
            } else {
                vec![Command::MoveClips { moves }]
            }
        }
        CopilotAction::AddWordCaptions { text, max_words } => {
            let groups = split_into_word_groups(text, *max_words);
            let duration_total = (text.chars().count() as f64 / 14.0).clamp(1.2, 30.0);
            let segs = vec![(0.0, duration_total, text.clone())];
            let _ = groups;
            word_caption_commands(&segs, playhead.max(0.0), 1.0, *max_words, 0.28, 0.065, None)
        }
        CopilotAction::StudioVoice { clip_id } => {
            studio_voice_cleanup_commands(project, clip_id.as_deref())
        }
        CopilotAction::RemoveSilence { .. }
        | CopilotAction::BeatSync { .. }
        | CopilotAction::RemoveFillers { .. }
        | CopilotAction::TranscriptCut { .. }
        | CopilotAction::AutoShorts { .. }
        | CopilotAction::BeatMontage
        | CopilotAction::AutoDuck => Vec::new(),
    }
}

/// Parses a single or compound Vietnamese/English NKI Copilot instruction
/// (e.g. `"chuyển sang khung dọc 9:16 rồi lọc ồn và xóa khoảng trống"`) into an
/// ordered sequence of [`CopilotAction`] steps.
pub fn parse_copilot_actions(prompt: &str) -> Vec<CopilotAction> {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let lower = trimmed.to_lowercase();
    // Verbatim text-payload prefixes (`[tiktok]`, `[word]`, `[edit]`) must not
    // be split on conjunctions inside the user's caption/transcript text!
    for verbatim in [
        "[tiktok]",
        "[word]",
        "[edit]",
        "tiktok:",
        "edit:",
        "phụ đề tiktok:",
        "cắt theo chữ:",
        "sửa chữ:",
    ] {
        if lower.trim_start_matches('/').trim().starts_with(verbatim) {
            return parse_copilot_prompt(trimmed).into_iter().collect();
        }
    }

    // Split compound editing instructions on natural Vietnamese & English
    // step connectors (`";"` / `" rồi "` / `" sau đó "` / `" và "` / `" then "`).
    let mut clauses = vec![trimmed.to_owned()];
    for sep in [
        ";",
        ", sau đó ",
        " sau đó ",
        ", rồi ",
        " rồi ",
        " và ",
        ", then ",
        " then ",
        " and then ",
    ] {
        let mut next = Vec::new();
        for piece in clauses {
            split_clause_case_insensitive(&piece, sep, &mut next);
        }
        clauses = next;
    }

    let parsed: Vec<CopilotAction> = clauses
        .iter()
        .filter_map(|clause| parse_copilot_prompt(clause))
        .collect();
    if !parsed.is_empty() {
        parsed
    } else {
        parse_copilot_prompt(trimmed).into_iter().collect()
    }
}

fn split_clause_case_insensitive(text: &str, sep_lower: &str, out: &mut Vec<String>) {
    let sep_chars: Vec<char> = sep_lower.chars().collect();
    if sep_chars.is_empty() {
        out.push(text.to_owned());
        return;
    }
    let mut last = 0usize;
    let mut iter = text.char_indices().peekable();
    while let Some(&(byte_idx, _)) = iter.peek() {
        let tail = &text[byte_idx..];
        let mut tail_chars = tail.chars();
        let mut matched_bytes = 0usize;
        let mut ok = true;
        for &sc in &sep_chars {
            let Some(tc) = tail_chars.next() else {
                ok = false;
                break;
            };
            let mut lower_tc = tc.to_lowercase();
            if lower_tc.next() != Some(sc) || lower_tc.next().is_some() {
                ok = false;
                break;
            }
            matched_bytes += tc.len_utf8();
        }
        if ok {
            out.push(text[last..byte_idx].to_owned());
            last = byte_idx + matched_bytes;
            while iter.peek().is_some_and(|&(idx, _)| idx < last) {
                iter.next();
            }
        } else {
            iter.next();
        }
    }
    out.push(text[last..].to_owned());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;
    use crate::model::{Clip, Track};

    #[test]
    fn word_groups_split_cleanly_for_tiktok_captions() {
        let groups =
            split_into_word_groups("Xin chào các bạn, chào mừng đến với Chill Studio NKI!", 3);
        assert_eq!(
            groups,
            vec![
                "Xin chào các",
                "bạn,",
                "chào mừng đến",
                "với Chill Studio",
                "NKI!",
            ]
        );
        let cmds = word_caption_commands(
            &[(0.0, 3.0, "Chào mừng bạn đến Chill Studio".to_owned())],
            1.0,
            1.0,
            2,
            0.3,
            0.06,
            None,
        );
        assert_eq!(cmds.len(), 3);
    }

    #[test]
    fn silence_detection_and_reverse_ripple_cut_preserve_head_id() {
        let sr = 1000;
        let mut pcm = vec![0.5_f32; 1000]; // 0.0..1.0s loud
        pcm.extend(vec![0.0_f32; 1000]); // 1.0..2.0s silent
        pcm.extend(vec![0.5_f32; 1000]); // 2.0..3.0s loud

        let spans = find_silent_spans(&pcm, sr, 1, -30.0, 0.4, 0.05);
        assert_eq!(spans.len(), 1);
        assert!(spans[0].0 >= 1.04 && spans[0].1 <= 1.96);

        let mut editor = Editor::new();
        let added = editor
            .apply(Command::AddTextClip {
                track_id: Some("T1".to_owned()),
                above: false,
                start: 0.0,
                style: None,
                duration: Some(3.0),
                offset_y: None,
            })
            .unwrap();
        let cid = added.created_id.expect("minted c1");
        assert_eq!(cid, "c1");

        let cmds = remove_silence_commands(&cid, 0.0, 3.0, 1.0, &[(1.0, 2.0)]);
        let outcome = editor.apply(Command::Batch { commands: cmds }).unwrap();
        assert!(outcome.applied);
        let clips = &editor.project().active().clips;
        assert_eq!(clips.len(), 2);
        assert_eq!(clips[0].id, "c1");
        // Total duration shrunk from 3.0s to 2.0s with no gap between the two pieces!
        assert!((editor.project().active().duration() - 2.0).abs() < 1e-6);
    }

    #[test]
    fn beat_detection_finds_periodic_impulses() {
        let sr = 1000;
        let mut pcm = vec![0.001_f32; 3000];
        for beat_ms in [500usize, 1200, 1900, 2600] {
            for sample in &mut pcm[beat_ms..beat_ms + 25] {
                *sample = 0.9;
            }
        }
        let beats = find_beat_times(&pcm, sr, 1, 0.3, 1.5);
        assert_eq!(beats.len(), 4);
    }

    #[test]
    fn srt_and_vtt_export_format_text_clips() {
        let mut timeline = Timeline {
            id: "TL1".to_owned(),
            name: "Main".to_owned(),
            video: VideoSettings::default(),
            tracks: vec![Track {
                id: "T1".to_owned(),
                visible: true,
                muted: false,
                extra: Default::default(),
            }],
            clips: Vec::new(),
            extra: Default::default(),
        };
        let mut c1 = Clip::blank("c1", "T1", ClipKind::Text, "Xin chào", 1.5, 2.25);
        c1.text = Some(TextStyle {
            content: "Xin chào NKI".to_owned(),
            ..TextStyle::default()
        });
        timeline.clips.push(std::sync::Arc::new(c1));

        let srt = export_srt(&timeline);
        assert!(srt.contains("1\n00:00:01,500 --> 00:00:03,750\nXin chào NKI"));

        let vtt = export_vtt(&timeline);
        assert!(vtt.starts_with("WEBVTT\n\n"));
        assert!(vtt.contains("00:00:01.500 --> 00:00:03.750"));
    }

    #[test]
    fn copilot_parses_vietnamese_and_english_commands() {
        assert_eq!(
            parse_copilot_prompt("/chuyển sang khung dọc 9:16"),
            Some(CopilotAction::SmartReframe {
                width: 1080,
                height: 1920
            })
        );
        assert_eq!(
            parse_copilot_prompt("xóa khoảng lặng"),
            Some(CopilotAction::RemoveSilence {
                threshold_db: -38.0,
                min_silence_secs: 0.4
            })
        );
        assert_eq!(
            parse_copilot_prompt("tăng tốc 1.5x"),
            Some(CopilotAction::SetSpeedAll { speed: 1.5 })
        );
        assert_eq!(
            parse_copilot_prompt("[tiktok] Chill Studio đỉnh quá"),
            Some(CopilotAction::AddWordCaptions {
                text: "Chill Studio đỉnh quá".to_owned(),
                max_words: 3
            })
        );
    }

    #[test]
    fn transcript_edit_cuts_deleted_phrases_and_removes_fillers() {
        let words = vec![
            TranscriptWord {
                start: 0.0,
                end: 0.5,
                word: "Xin".to_owned(),
            },
            TranscriptWord {
                start: 0.5,
                end: 1.0,
                word: "chào,".to_owned(),
            },
            TranscriptWord {
                start: 1.1,
                end: 1.6,
                word: "ừm".to_owned(),
            },
            TranscriptWord {
                start: 1.7,
                end: 2.3,
                word: "đoạn".to_owned(),
            },
            TranscriptWord {
                start: 2.3,
                end: 2.9,
                word: "này".to_owned(),
            },
            TranscriptWord {
                start: 2.9,
                end: 3.5,
                word: "bị".to_owned(),
            },
            TranscriptWord {
                start: 3.5,
                end: 4.0,
                word: "xóa,".to_owned(),
            },
            TranscriptWord {
                start: 4.1,
                end: 4.6,
                word: "Chill".to_owned(),
            },
            TranscriptWord {
                start: 4.6,
                end: 5.2,
                word: "Studio!".to_owned(),
            },
        ];

        let filler_spans = find_filler_word_spans(&words, false);
        assert_eq!(filler_spans.len(), 1);
        assert!(filler_spans[0].0 >= 1.1 && filler_spans[0].1 <= 1.6);

        let mut editor = Editor::new();
        let added = editor
            .apply(Command::AddTextClip {
                track_id: Some("T1".to_owned()),
                above: false,
                start: 0.0,
                style: None,
                duration: Some(5.2),
                offset_y: None,
            })
            .unwrap();
        let cid = added.created_id.unwrap();

        // User deletes "ừm đoạn này bị xóa," from the transcript!
        let cmds = transcript_edit_commands(&cid, 0.0, 5.2, 1.0, &words, "Xin chào Chill Studio");
        let outcome = editor.apply(Command::Batch { commands: cmds }).unwrap();
        assert!(outcome.applied);
        // ~3.0s middle section excised and rippled closed!
        let new_dur = editor.project().active().duration();
        assert!(new_dur < 2.3 && new_dur > 2.0, "new_dur={new_dur}");
    }

    #[test]
    fn speaker_tracking_reframe_centers_subject_without_black_bars() {
        // 10x10 synthetic mask with bright subject on the left (columns 1..=3).
        let mut mask = vec![0u8; 100];
        for y in 0..8 {
            for x in 1..=3 {
                mask[y * 10 + x] = 240;
            }
        }
        let center = mask_horizontal_center(&mask, 10, 10).expect("subject detected");
        assert!((center - 0.25).abs() < 0.06, "center={center}");

        // Check 16:9 -> 9:16 pan clamping: extreme u=0.0 never exceeds max_pan.
        let src_aspect = 16.0 / 9.0;
        let dst_aspect = 9.0 / 16.0;
        let fill_scale = src_aspect / dst_aspect;
        let max_pan = 0.5 * (fill_scale - 1.0);
        let pan_left_edge = speaker_offset_x_for_center(0.0, src_aspect, dst_aspect);
        assert!((pan_left_edge - max_pan).abs() < 1e-6);
        let pan_mid = speaker_offset_x_for_center(0.5, src_aspect, dst_aspect);
        assert!(pan_mid.abs() < 1e-6);

        // Smooth track filters small jitter within deadzone and pans on real move.
        let raw = vec![(0.0, 0.25), (0.25, 0.26), (0.5, 0.25), (0.75, 0.75), (1.0, 0.76)];
        let smooth = smooth_speaker_track(&raw, 0.04);
        assert!(smooth.len() >= 2);
        assert!(smooth.first().unwrap().1 < 0.35);
        assert!(smooth.last().unwrap().1 > 0.65);
    }

    #[test]
    fn auto_viral_shorts_finds_peaks_and_builds_vertical_timelines() {
        // 90s synthetic audio @ 100 Hz: quiet everywhere except two energetic
        // bursts at 10..30s and 55..75s.
        let sr = 100_u32;
        let mut samples = vec![0.01_f32; 90 * 100];
        for s in &mut samples[10 * 100..30 * 100] {
            *s = 0.85;
        }
        for s in &mut samples[55 * 100..75 * 100] {
            *s = 0.95;
        }
        let words = vec![
            TranscriptWord {
                start: 10.2,
                end: 11.0,
                word: "Bí".to_owned(),
            },
            TranscriptWord {
                start: 11.0,
                end: 12.0,
                word: "quyết!".to_owned(),
            },
            TranscriptWord {
                start: 55.2,
                end: 56.5,
                word: "Đột".to_owned(),
            },
            TranscriptWord {
                start: 56.5,
                end: 58.0,
                word: "phá?".to_owned(),
            },
        ];

        let highlights = find_viral_highlights(&samples, sr, 1, &words, 90.0, 2, 15.0, 25.0);
        assert_eq!(highlights.len(), 2);
        assert!(highlights[0].start < 20.0 && highlights[0].end > 18.0);
        assert!(highlights[1].start > 45.0 && highlights[1].end <= 90.0);

        // Execute multi-timeline Shorts builder inside one undo gesture!
        let mut editor = Editor::new();
        let m_out = editor
            .apply(Command::AddMedia {
                item: crate::commands::NewMedia {
                    path: "/tmp/podcast.mp4".to_owned(),
                    name: "podcast.mp4".to_owned(),
                    duration: Some(90.0),
                    kind: crate::model::MediaKind::Video,
                    width: Some(1920),
                    height: Some(1080),
                    frame_rate: Some(30.0),
                    frame_rate_fraction: Some("30/1".to_owned()),
                    video_codec: Some("h264".to_owned()),
                    audio_codec: Some("aac".to_owned()),
                    has_audio: true,
                    audio_tracks: Vec::new(),
                    origin: None,
                    color_space: Default::default(),
                },
            })
            .unwrap();
        let media_id = m_out.created_id.unwrap();

        let tracks = vec![vec![(0.0, 0.3), (1.0, 0.7)], vec![(0.0, 0.5), (1.0, 0.5)]];
        let created = execute_auto_shorts(
            &media_id,
            90.0,
            16.0 / 9.0,
            VideoSettings::default(),
            &highlights,
            &words,
            &tracks,
            |cmd| {
                editor
                    .apply_within(Some("auto-shorts"), cmd)
                    .ok()
                    .and_then(|o| o.created_id)
            },
        );
        editor.end_gesture();

        assert_eq!(created.len(), 2);
        // Original timeline + 2 Shorts timelines = 3 timelines total!
        assert_eq!(editor.project().timelines.len(), 3);
        let short1 = editor.project().active();
        assert_eq!((short1.video.width, short1.video.height), (1080, 1920));
        assert!(short1.name.starts_with("Short #1:"));
        // Single undo reverts all generated Shorts timelines in one step!
        editor.undo();
        assert_eq!(editor.project().timelines.len(), 1);
    }

    #[test]
    fn studio_voice_beat_montage_and_compound_copilot_work_with_undo() {
        let mut editor = Editor::new();
        let music_id = editor
            .apply(Command::AddMedia {
                item: crate::commands::NewMedia {
                    path: "/tmp/bgm.mp3".to_owned(),
                    name: "bgm.mp3".to_owned(),
                    duration: Some(6.0),
                    kind: MediaKind::Audio,
                    width: None,
                    height: None,
                    frame_rate: None,
                    frame_rate_fraction: None,
                    video_codec: None,
                    audio_codec: Some("mp3".to_owned()),
                    has_audio: true,
                    audio_tracks: Vec::new(),
                    origin: None,
                    color_space: Default::default(),
                },
            })
            .unwrap()
            .created_id
            .unwrap();
        let broll1_id = editor
            .apply(Command::AddMedia {
                item: crate::commands::NewMedia {
                    path: "/tmp/shot1.mp4".to_owned(),
                    name: "shot1.mp4".to_owned(),
                    duration: Some(4.0),
                    kind: MediaKind::Video,
                    width: Some(1920),
                    height: Some(1080),
                    frame_rate: Some(30.0),
                    frame_rate_fraction: Some("30/1".to_owned()),
                    video_codec: Some("h264".to_owned()),
                    audio_codec: Some("aac".to_owned()),
                    has_audio: true,
                    audio_tracks: Vec::new(),
                    origin: None,
                    color_space: Default::default(),
                },
            })
            .unwrap()
            .created_id
            .unwrap();
        let broll2_id = editor
            .apply(Command::AddMedia {
                item: crate::commands::NewMedia {
                    path: "/tmp/still2.png".to_owned(),
                    name: "still2.png".to_owned(),
                    duration: None,
                    kind: MediaKind::Image,
                    width: Some(1920),
                    height: Some(1080),
                    frame_rate: None,
                    frame_rate_fraction: None,
                    video_codec: None,
                    audio_codec: None,
                    has_audio: false,
                    audio_tracks: Vec::new(),
                    origin: None,
                    color_space: Default::default(),
                },
            })
            .unwrap()
            .created_id
            .unwrap();

        let assets = vec![
            BrollAsset {
                media_id: broll1_id,
                kind: MediaKind::Video,
                duration: Some(4.0),
            },
            BrollAsset {
                media_id: broll2_id,
                kind: MediaKind::Image,
                duration: None,
            },
        ];
        let placed = execute_beat_montage(&music_id, 6.0, &assets, &[1.8, 3.8], |cmd| {
            editor
                .apply_within(Some("beat-montage"), cmd)
                .ok()
                .and_then(|o| o.created_id)
        });
        editor.end_gesture();
        assert_eq!(placed, 3);
        // 1 music clip + 3 beat-synced B-roll clips = 4 clips total.
        assert_eq!(editor.project().active().clips.len(), 4);

        // Apply 1-Click Studio Voice Cleanup to the audible music clip!
        let voice_cmds = studio_voice_cleanup_commands(editor.project(), None);
        assert_eq!(voice_cmds.len(), 1); // video B-roll was muted, music clip is unmuted!
        editor.apply(Command::Batch { commands: voice_cmds }).unwrap();
        let music_clip = editor
            .project()
            .active()
            .clips
            .iter()
            .find(|c| c.kind == ClipKind::Audio)
            .unwrap();
        assert_eq!(music_clip.filters.len(), 3);
        assert_eq!(music_clip.filters[0].id, "chillstudio.denoise");
        assert_eq!(music_clip.filters[1].id, "chillstudio.enhance-voice");
        assert_eq!(music_clip.filters[2].id, "chillstudio.loudness");

        // Compound Copilot parsing in Vietnamese!
        let actions =
            parse_copilot_actions("/chuyển sang khung dọc 9:16 rồi lọc ồn và xóa khoảng trống");
        assert_eq!(
            actions,
            vec![
                CopilotAction::SmartReframe {
                    width: 1080,
                    height: 1920
                },
                CopilotAction::StudioVoice { clip_id: None },
                CopilotAction::RemoveGaps,
            ]
        );
    }

    #[test]
    fn srt_and_vtt_bilingual_subtitles_roundtrip_and_convert_to_clips() {
        let srt = "\u{feff}1\r\n00:00:01,250 --> 00:00:03,750\r\n<i>Hello everyone!</i>\r\nXin chào mọi người!\r\n\r\n2\r\n00:00:04,000 --> 00:00:06,500\r\n{\\an8}Welcome to Chill Studio\r\n";
        let cues = import_subtitles(srt);
        assert_eq!(cues.len(), 2);
        assert!((cues[0].0 - 1.25).abs() < 1e-3);
        assert!((cues[0].1 - 3.75).abs() < 1e-3);
        assert_eq!(cues[0].2, "Hello everyone!\nXin chào mọi người!");
        assert_eq!(cues[1].2, "Welcome to Chill Studio");

        let cmds = imported_subtitle_commands(
            &cues,
            0.0,
            CaptionStyleMode::Karaoke,
            0.35,
            0.05,
            None,
        );
        assert_eq!(cmds.len(), 2);
        let mut editor = crate::Editor::new(Project::new("SubTest"));
        editor.apply(Command::Batch { commands: cmds }).unwrap();
        let exported_vtt = export_vtt(editor.project().active());
        let reparsed = import_subtitles(&exported_vtt);
        assert_eq!(reparsed.len(), 2);
        assert_eq!(reparsed[0].2, "Hello everyone!\nXin chào mọi người!");
        assert!(is_filler_word("Ừm,"));
        assert!(is_filler_word("uh..."));
        assert!(!is_filler_word("studio"));
    }
}
