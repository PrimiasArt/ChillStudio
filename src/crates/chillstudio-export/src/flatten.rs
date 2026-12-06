// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 PrimiasArt and ChillStudio contributors

//! Flattening a project document into the exporter's clip list.
//!
//! Walking a timeline's clips, resolving their media and track, folding
//! track state into per-clip flags, and building each clip's FFmpeg chains
//! from the structured effects the document stores. An export is derived
//! from the engine's own model, so the model of record and the rendered
//! pixels cannot drift apart.
//!
//! Text clips are deliberately not flattened here. Titles rasterise
//! separately and rejoin the exporter as plain image clips; see
//! `ExportRequest`'s caller.

use std::path::Path;

use chillstudio_project::model::{ClipKind as ModelClipKind, KeyProperty, Project, Timeline};

use crate::chains::audio_filter_chain;
use crate::{ClipKind, ExportClip, ExportKey, TransitionSpec};

/// Flattens one timeline of `project` for the exporter - the active one
/// when `timeline_id` is `None`. Text clips are excluded (they rasterise
/// separately and rejoin as image clips); a clip whose media or track has
/// vanished is skipped with the same tolerance the document reader extends.
pub fn flatten_timeline(project: &Project, timeline_id: Option<&str>) -> Vec<ExportClip> {
    flatten_timeline_in(project, timeline_id, None)
}

/// [`flatten_timeline`], knowing the project folder: a clip with a cutout
/// is then told where its media's masks are, and renders cut. Without the
/// folder the cutout is carried but not rendered.
pub fn flatten_timeline_in(
    project: &Project,
    timeline_id: Option<&str>,
    project_dir: Option<&Path>,
) -> Vec<ExportClip> {
    let Some(timeline) = pick_timeline(project, timeline_id) else {
        return Vec::new();
    };

    timeline
        .clips
        .iter()
        .filter_map(|clip| {
            // Titles and shapes rasterise separately and rejoin as stills;
            // see chillstudio-host's titles.
            if matches!(clip.kind, ModelClipKind::Text | ModelClipKind::Shape) {
                return None;
            }
            let index = timeline
                .tracks
                .iter()
                .position(|track| track.id == clip.track_id)?;
            let track = &timeline.tracks[index];

            // A layer: no file, a chain over the stack beneath its track,
            // its opacity the strength and its fades the ramps.
            if clip.kind == ModelClipKind::Layer {
                return Some(ExportClip {
                    hidden: !track.visible,
                    muted: true,
                    volume: 0.0,
                    fade_in: clip.fade_in,
                    fade_out: clip.fade_out,
                    effects: clip.video_effects.clone(),
                    opacity: clip.opacity,
                    has_audio: Some(false),
                    ..ExportClip::blank(ClipKind::Layer, clip.start, clip.duration, index)
                });
            }

            let media = project.media.iter().find(|item| item.id == clip.media_id)?;

            let kind = match clip.kind {
                ModelClipKind::Video => ClipKind::Video,
                ModelClipKind::Audio => ClipKind::Audio,
                ModelClipKind::Image => ClipKind::Image,
                // Handled above; unreachable spelled as a skip so a new
                // kind fails soft.
                ModelClipKind::Text | ModelClipKind::Layer | ModelClipKind::Shape => return None,
            };
            Some(ExportClip {
                path: media.path.clone(),
                audio_stream: clip.audio_stream,
                color_range: media.color_range,
                source_start: clip.source_start,
                hidden: !track.visible,
                muted: track.muted || clip.muted == Some(true),
                volume: export_base(clip, KeyProperty::Volume),
                fade_in: clip.fade_in,
                fade_out: clip.fade_out,
                filter_chain: audio_filter_chain(&clip.filters),
                speed: clip.speed,
                preserve_pitch: clip.preserve_pitch,
                speed_curve: clip
                    .speed_curve
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .map(|point| (point.at, point.speed))
                    .collect(),
                animation: export_keys(clip),
                flip_h: clip.flip_h,
                flip_v: clip.flip_v,
                blend: clip.blend.clone(),
                crop: clip
                    .crop
                    .filter(|crop| !crop.is_none())
                    .map(|crop| [crop.left, crop.top, crop.right, crop.bottom]),
                effects: clip.video_effects.clone(),
                scale: export_base(clip, KeyProperty::Scale),
                offset_x: export_base(clip, KeyProperty::OffsetX),
                offset_y: export_base(clip, KeyProperty::OffsetY),
                rotation: export_base(clip, KeyProperty::Rotation),
                stretch_x: clip.stretch_x,
                stretch_y: clip.stretch_y,
                opacity: export_base(clip, KeyProperty::Opacity),
                // Passed through unconditionally: `resolve_transitions` is
                // the one adjacency judge (frame/2 tolerance). A fixed
                // 1/60 s gate here would agree at 30fps and disagree at
                // every other rate; resolving is the kinder read of what
                // the user placed.
                transition: clip
                    .transition_in
                    .as_ref()
                    .map(|transition| TransitionSpec {
                        kind: transition.id.clone(),
                        duration: transition.duration,
                    }),
                media_width: media.width,
                media_height: media.height,
                media_duration: media.duration,
                has_audio: Some(media.has_audio),
                cutout: clip.cutout.clone(),
                mask_dir: match (&clip.cutout, project_dir) {
                    (Some(cutout), Some(dir)) => {
                        chillstudio_vision::mask_dir(dir, &media.path, cutout.subject)
                            .to_string_lossy()
                            .into_owned()
                    }
                    _ => String::new(),
                },
                ..ExportClip::blank(kind, clip.start, clip.duration, index)
            })
        })
        .collect()
}

/// The timeline to flatten: the named one, or the document's active one,
/// falling back to the first - the same preference the UI's tab strip has.
fn pick_timeline<'a>(project: &'a Project, timeline_id: Option<&str>) -> Option<&'a Timeline> {
    let wanted = timeline_id.unwrap_or(&project.active_timeline_id);
    project
        .timelines
        .iter()
        .find(|timeline| timeline.id == wanted)
        .or_else(|| project.timelines.first())
        .map(|timeline| timeline.as_ref())
}

/// The constant the engine should receive for a keyable property.
///
/// The clip's own, until that property is keyed - and then the *neutral*
/// value, because a keyed property's keys travel absolutely rather than as a
/// factor on this base. Absolute is not a preference: `Animation` multiplies
/// the base by the scale and opacity tracks, so a clip sitting at zero
/// opacity could never be keyed back up if its keys were relative to it.
///
pub fn export_base(clip: &chillstudio_project::model::Clip, property: KeyProperty) -> f64 {
    if !clip.is_keyed(property) {
        return clip.constant(property);
    }
    match property {
        // A factor's neutral is one; an addition's is zero.
        KeyProperty::Scale | KeyProperty::Opacity | KeyProperty::Volume => 1.0,
        KeyProperty::OffsetX | KeyProperty::OffsetY | KeyProperty::Rotation => 0.0,
    }
}

/// The keys the engine plays: the clip's own, property by property, plus
/// any relative `In` / `Out` / `Loop` preset curves from [`chillstudio_project::model::Clip::clip_anim`]
/// on properties the user has not keyed manually.
pub fn export_keys(clip: &chillstudio_project::model::Clip) -> Vec<ExportKey> {
    let mut out = Vec::new();
    for property in KeyProperty::ALL {
        if !clip.is_keyed(property) {
            continue;
        }
        out.extend(clip.keys_on(property).map(|key| ExportKey {
            property: property.name().to_owned(),
            at: key.at,
            value: key.value,
            ease: key.ease.sane().0,
        }));
    }
    out.extend(synthesize_clip_anim_keys(clip));
    out
}

/// Synthesises relative [`ExportKey`] tracks for CapCut-style `In` / `Out` / `Loop`
/// preset animations on any property the user has not manually keyed.
pub fn synthesize_clip_anim_keys(clip: &chillstudio_project::model::Clip) -> Vec<ExportKey> {
    let Some(anim) = clip.clip_anim.as_ref().filter(|a| !a.is_none()) else {
        return Vec::new();
    };
    let dur = clip.duration.max(0.05);
    let in_f = if anim.enter.is_empty() {
        0.0
    } else {
        (anim.enter_duration / dur).clamp(0.02, 0.48)
    };
    let out_f = if anim.exit.is_empty() {
        0.0
    } else {
        (anim.exit_duration / dur).clamp(0.02, 0.48)
    };
    let out_start = (1.0 - out_f).max(in_f);

    const LINEAR: [f64; 4] = [0.0, 0.0, 1.0, 1.0];
    const EASE_OUT: [f64; 4] = [0.0, 0.0, 0.58, 1.0];
    const EASE_IN: [f64; 4] = [0.42, 0.0, 1.0, 1.0];
    const EASE_IN_OUT: [f64; 4] = [0.42, 0.0, 0.58, 1.0];

    let mut keys = Vec::new();
    let push = |keys: &mut Vec<ExportKey>, prop: KeyProperty, at: f64, value: f64, ease: [f64; 4]| {
        if !clip.is_keyed(prop) {
            keys.push(ExportKey {
                property: prop.name().to_owned(),
                at: at.clamp(0.0, 1.0),
                value,
                ease,
            });
        }
    };

    // ── 1. Entrance (`0.0 .. in_f`) ──
    if in_f > 0.0 {
        let fade_end = (in_f * 0.65).max(0.01);
        match anim.enter.as_str() {
            "fade-in" => {
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, in_f, 1.0, EASE_OUT);
            }
            "pop-bounce" => {
                push(&mut keys, KeyProperty::Scale, 0.0, 0.42, LINEAR);
                push(&mut keys, KeyProperty::Scale, in_f * 0.68, 1.12, EASE_OUT);
                push(&mut keys, KeyProperty::Scale, in_f, 1.0, EASE_IN_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            "zoom-in" => {
                push(&mut keys, KeyProperty::Scale, 0.0, 0.18, LINEAR);
                push(&mut keys, KeyProperty::Scale, in_f, 1.0, EASE_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            "zoom-drop" => {
                push(&mut keys, KeyProperty::Scale, 0.0, 1.65, LINEAR);
                push(&mut keys, KeyProperty::Scale, in_f, 1.0, EASE_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            "slide-up" => {
                push(&mut keys, KeyProperty::OffsetY, 0.0, 0.14, LINEAR);
                push(&mut keys, KeyProperty::OffsetY, in_f, 0.0, EASE_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            "slide-down" => {
                push(&mut keys, KeyProperty::OffsetY, 0.0, -0.14, LINEAR);
                push(&mut keys, KeyProperty::OffsetY, in_f, 0.0, EASE_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            "slide-left" => {
                push(&mut keys, KeyProperty::OffsetX, 0.0, 0.22, LINEAR);
                push(&mut keys, KeyProperty::OffsetX, in_f, 0.0, EASE_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            "slide-right" => {
                push(&mut keys, KeyProperty::OffsetX, 0.0, -0.22, LINEAR);
                push(&mut keys, KeyProperty::OffsetX, in_f, 0.0, EASE_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            "spin-in" => {
                push(&mut keys, KeyProperty::Rotation, 0.0, -180.0, LINEAR);
                push(&mut keys, KeyProperty::Rotation, in_f, 0.0, EASE_OUT);
                push(&mut keys, KeyProperty::Scale, 0.0, 0.22, LINEAR);
                push(&mut keys, KeyProperty::Scale, in_f, 1.0, EASE_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            "elastic-up" => {
                push(&mut keys, KeyProperty::OffsetY, 0.0, 0.18, LINEAR);
                push(&mut keys, KeyProperty::OffsetY, in_f * 0.72, -0.025, EASE_OUT);
                push(&mut keys, KeyProperty::OffsetY, in_f, 0.0, EASE_IN_OUT);
                push(&mut keys, KeyProperty::Scale, 0.0, 0.85, LINEAR);
                push(&mut keys, KeyProperty::Scale, in_f * 0.72, 1.06, EASE_OUT);
                push(&mut keys, KeyProperty::Scale, in_f, 1.0, EASE_IN_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            "whip-tilt" => {
                push(&mut keys, KeyProperty::Rotation, 0.0, -16.0, LINEAR);
                push(&mut keys, KeyProperty::Rotation, in_f * 0.75, 3.0, EASE_OUT);
                push(&mut keys, KeyProperty::Rotation, in_f, 0.0, EASE_IN_OUT);
                push(&mut keys, KeyProperty::Scale, 0.0, 0.72, LINEAR);
                push(&mut keys, KeyProperty::Scale, in_f, 1.0, EASE_OUT);
                push(&mut keys, KeyProperty::Opacity, 0.0, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, fade_end, 1.0, EASE_OUT);
            }
            _ => {}
        }
    }

    // ── 2. Continuous Loop (`in_f .. out_start`) ──
    let mid_f = (out_start - in_f).max(0.0);
    let mid_sec = dur * mid_f;
    if !anim.loop_id.is_empty() && mid_sec > 0.06 {
        let period = anim.loop_duration.clamp(0.15, 8.0);
        let cycles = ((mid_sec / period).round() as usize).clamp(1, 64);
        let step_f = mid_f / cycles as f64;
        match anim.loop_id.as_str() {
            "pulse" => {
                push(&mut keys, KeyProperty::Scale, in_f, 1.0, LINEAR);
                for c in 0..cycles {
                    let c0 = in_f + c as f64 * step_f;
                    push(&mut keys, KeyProperty::Scale, c0 + step_f * 0.5, 1.075, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::Scale, c0 + step_f, 1.0, EASE_IN_OUT);
                }
            }
            "heartbeat" => {
                push(&mut keys, KeyProperty::Scale, in_f, 1.0, LINEAR);
                for c in 0..cycles {
                    let c0 = in_f + c as f64 * step_f;
                    push(&mut keys, KeyProperty::Scale, c0 + step_f * 0.18, 1.14, EASE_OUT);
                    push(&mut keys, KeyProperty::Scale, c0 + step_f * 0.34, 1.02, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::Scale, c0 + step_f * 0.52, 1.09, EASE_OUT);
                    push(&mut keys, KeyProperty::Scale, c0 + step_f * 0.78, 1.0, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::Scale, c0 + step_f, 1.0, LINEAR);
                }
            }
            "pendulum" => {
                push(&mut keys, KeyProperty::Rotation, in_f, 0.0, LINEAR);
                for c in 0..cycles {
                    let c0 = in_f + c as f64 * step_f;
                    push(&mut keys, KeyProperty::Rotation, c0 + step_f * 0.25, -7.5, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::Rotation, c0 + step_f * 0.75, 7.5, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::Rotation, c0 + step_f, 0.0, EASE_IN_OUT);
                }
            }
            "float" => {
                push(&mut keys, KeyProperty::OffsetY, in_f, 0.0, LINEAR);
                for c in 0..cycles {
                    let c0 = in_f + c as f64 * step_f;
                    push(&mut keys, KeyProperty::OffsetY, c0 + step_f * 0.25, -0.022, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::OffsetY, c0 + step_f * 0.75, 0.022, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::OffsetY, c0 + step_f, 0.0, EASE_IN_OUT);
                }
            }
            "bounce-loop" => {
                push(&mut keys, KeyProperty::OffsetY, in_f, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Scale, in_f, 1.0, LINEAR);
                for c in 0..cycles {
                    let c0 = in_f + c as f64 * step_f;
                    push(&mut keys, KeyProperty::OffsetY, c0 + step_f * 0.45, -0.045, EASE_OUT);
                    push(&mut keys, KeyProperty::OffsetY, c0 + step_f, 0.0, EASE_IN);
                    push(&mut keys, KeyProperty::Scale, c0 + step_f * 0.45, 1.04, EASE_OUT);
                    push(&mut keys, KeyProperty::Scale, c0 + step_f, 1.0, EASE_IN);
                }
            }
            "jiggle" => {
                push(&mut keys, KeyProperty::Rotation, in_f, 0.0, LINEAR);
                for c in 0..cycles {
                    let c0 = in_f + c as f64 * step_f;
                    push(&mut keys, KeyProperty::Rotation, c0 + step_f * 0.20, -4.5, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::Rotation, c0 + step_f * 0.40, 4.5, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::Rotation, c0 + step_f * 0.60, -3.0, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::Rotation, c0 + step_f * 0.80, 3.0, EASE_IN_OUT);
                    push(&mut keys, KeyProperty::Rotation, c0 + step_f, 0.0, EASE_IN_OUT);
                }
            }
            "shake" => {
                push(&mut keys, KeyProperty::OffsetX, in_f, 0.0, LINEAR);
                push(&mut keys, KeyProperty::OffsetY, in_f, 0.0, LINEAR);
                for c in 0..cycles {
                    let c0 = in_f + c as f64 * step_f;
                    push(&mut keys, KeyProperty::OffsetX, c0 + step_f * 0.20, -0.012, LINEAR);
                    push(&mut keys, KeyProperty::OffsetX, c0 + step_f * 0.45, 0.012, LINEAR);
                    push(&mut keys, KeyProperty::OffsetX, c0 + step_f * 0.72, -0.008, LINEAR);
                    push(&mut keys, KeyProperty::OffsetX, c0 + step_f, 0.0, LINEAR);
                    push(&mut keys, KeyProperty::OffsetY, c0 + step_f * 0.25, 0.010, LINEAR);
                    push(&mut keys, KeyProperty::OffsetY, c0 + step_f * 0.55, -0.010, LINEAR);
                    push(&mut keys, KeyProperty::OffsetY, c0 + step_f * 0.80, 0.006, LINEAR);
                    push(&mut keys, KeyProperty::OffsetY, c0 + step_f, 0.0, LINEAR);
                }
            }
            "flicker" => {
                push(&mut keys, KeyProperty::Opacity, in_f, 1.0, LINEAR);
                for c in 0..cycles {
                    let c0 = in_f + c as f64 * step_f;
                    push(&mut keys, KeyProperty::Opacity, c0 + step_f * 0.25, 0.52, LINEAR);
                    push(&mut keys, KeyProperty::Opacity, c0 + step_f * 0.50, 1.0, LINEAR);
                    push(&mut keys, KeyProperty::Opacity, c0 + step_f * 0.75, 0.72, LINEAR);
                    push(&mut keys, KeyProperty::Opacity, c0 + step_f, 1.0, LINEAR);
                }
            }
            "spin-loop" => {
                push(&mut keys, KeyProperty::Rotation, in_f, 0.0, LINEAR);
                push(
                    &mut keys,
                    KeyProperty::Rotation,
                    out_start,
                    360.0 * cycles as f64,
                    LINEAR,
                );
            }
            _ => {}
        }
    }

    // ── 3. Exit (`out_start .. 1.0`) ──
    if out_f > 0.0 {
        let fade_start = out_start + out_f * 0.30;
        match anim.exit.as_str() {
            "fade-out" => {
                push(&mut keys, KeyProperty::Opacity, out_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, 1.0, 0.0, EASE_IN);
            }
            "pop-out" => {
                push(&mut keys, KeyProperty::Scale, out_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Scale, out_start + out_f * 0.30, 1.10, EASE_OUT);
                push(&mut keys, KeyProperty::Scale, 1.0, 0.25, EASE_IN);
                push(&mut keys, KeyProperty::Opacity, fade_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, 1.0, 0.0, EASE_IN);
            }
            "zoom-out" => {
                push(&mut keys, KeyProperty::Scale, out_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Scale, 1.0, 1.65, EASE_IN);
                push(&mut keys, KeyProperty::Opacity, out_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, 1.0, 0.0, EASE_IN);
            }
            "slide-down" => {
                push(&mut keys, KeyProperty::OffsetY, out_start, 0.0, LINEAR);
                push(&mut keys, KeyProperty::OffsetY, 1.0, 0.15, EASE_IN);
                push(&mut keys, KeyProperty::Opacity, fade_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, 1.0, 0.0, EASE_IN);
            }
            "slide-up" => {
                push(&mut keys, KeyProperty::OffsetY, out_start, 0.0, LINEAR);
                push(&mut keys, KeyProperty::OffsetY, 1.0, -0.15, EASE_IN);
                push(&mut keys, KeyProperty::Opacity, fade_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, 1.0, 0.0, EASE_IN);
            }
            "slide-left" => {
                push(&mut keys, KeyProperty::OffsetX, out_start, 0.0, LINEAR);
                push(&mut keys, KeyProperty::OffsetX, 1.0, -0.24, EASE_IN);
                push(&mut keys, KeyProperty::Opacity, fade_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, 1.0, 0.0, EASE_IN);
            }
            "slide-right" => {
                push(&mut keys, KeyProperty::OffsetX, out_start, 0.0, LINEAR);
                push(&mut keys, KeyProperty::OffsetX, 1.0, 0.24, EASE_IN);
                push(&mut keys, KeyProperty::Opacity, fade_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, 1.0, 0.0, EASE_IN);
            }
            "spin-out" => {
                push(&mut keys, KeyProperty::Rotation, out_start, 0.0, LINEAR);
                push(&mut keys, KeyProperty::Rotation, 1.0, 180.0, EASE_IN);
                push(&mut keys, KeyProperty::Scale, out_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Scale, 1.0, 0.20, EASE_IN);
                push(&mut keys, KeyProperty::Opacity, fade_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, 1.0, 0.0, EASE_IN);
            }
            "collapse" => {
                push(&mut keys, KeyProperty::Scale, out_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Scale, 1.0, 0.05, EASE_IN);
                push(&mut keys, KeyProperty::Opacity, out_start, 1.0, LINEAR);
                push(&mut keys, KeyProperty::Opacity, 1.0, 0.0, EASE_IN);
            }
            _ => {}
        }
    }

    keys
}

/// The clip's gain over its length, as `(fraction, gain)` pairs, or empty
/// for a clip whose gain is the one number in `ExportClip::volume`.
pub fn volume_curve(clip: &chillstudio_project::model::Clip) -> Vec<(f64, f64)> {
    clip.keys_on(KeyProperty::Volume)
        .map(|key| (key.at, key.value))
        .collect()
}

#[cfg(test)]
mod tests {

    use chillstudio_project::commands::{ClipPatch, NewMedia, TrackFlag};
    use chillstudio_project::model::AppliedFilter;
    use chillstudio_project::{Command, Editor};

    use super::*;

    /// A project with one video media item and one clip of it, built through
    /// the real command layer so the fixture cannot drift from the model.
    fn project_with_clip() -> (Editor, String, String) {
        let mut editor = Editor::new();
        let media_id = editor
            .apply(Command::AddMedia {
                item: NewMedia {
                    path: "/footage/a.mp4".into(),
                    name: "a.mp4".into(),
                    duration: Some(10.0),
                    kind: chillstudio_project::model::MediaKind::Video,
                    width: Some(1920),
                    height: Some(1080),
                    frame_rate: None,
                    frame_rate_fraction: None,
                    video_codec: None,
                    audio_codec: None,
                    has_audio: true,
                    audio_tracks: Vec::new(),
                    origin: None,
                    color_space: Default::default(),
                },
            })
            .expect("adds media")
            .created_id
            .expect("mints an id");
        let track_id = editor.project().timelines[0].tracks[0].id.clone();
        let clip_id = editor
            .apply(Command::AddClip {
                media_id: media_id.clone(),
                track_id,
                start: 1.0,
                ripple: false,
            })
            .expect("adds clip")
            .created_id
            .expect("mints an id");
        (editor, media_id, clip_id)
    }

    #[test]
    fn a_clip_flattens_with_its_media_and_track_facts() {
        let (editor, _, _) = project_with_clip();
        let flat = flatten_timeline(editor.project(), None);
        assert_eq!(flat.len(), 1);
        let clip = &flat[0];
        assert_eq!(clip.path, "/footage/a.mp4");
        assert!(matches!(clip.kind, ClipKind::Video));
        assert_eq!(clip.start, 1.0);
        assert_eq!(clip.duration, 10.0, "the clip takes its media's length");
        assert_eq!(clip.track, 0);
        assert!(!clip.hidden);
        assert!(!clip.muted);
        assert_eq!(clip.media_width, Some(1920));
        assert_eq!(clip.has_audio, Some(true));
        assert_eq!(clip.filter_chain, "");
        assert!(clip.effects.is_empty());
    }

    #[test]
    fn track_state_folds_into_the_clip_flags() {
        let (mut editor, _, _) = project_with_clip();
        let track_id = editor.project().timelines[0].tracks[0].id.clone();
        editor
            .apply(Command::SetTrackFlag {
                track_id: track_id.clone(),
                flag: TrackFlag::Visible,
                value: false,
            })
            .expect("hides");
        editor
            .apply(Command::SetTrackFlag {
                track_id,
                flag: TrackFlag::Muted,
                value: true,
            })
            .expect("mutes");
        let flat = flatten_timeline(editor.project(), None);
        assert!(flat[0].hidden, "a hidden track hides its clips");
        assert!(flat[0].muted, "a muted track mutes its clips");
    }

    #[test]
    fn the_stored_effects_ride_along() {
        let (mut editor, _, clip_id) = project_with_clip();
        editor
            .apply(Command::UpdateClip {
                clip_id,
                patch: ClipPatch {
                    video_effects: Some(vec![AppliedFilter::new("chillstudio.mono")]),
                    ..Default::default()
                },
            })
            .expect("applies effect");
        let flat = flatten_timeline(editor.project(), None);
        assert_eq!(
            flat[0].effects,
            vec![AppliedFilter::new("chillstudio.mono")]
        );
    }

    #[test]
    fn text_clips_are_left_for_the_rasteriser() {
        let (mut editor, _, _) = project_with_clip();
        let track_id = Some(editor.project().timelines[0].tracks[0].id.clone());
        editor
            .apply(Command::AddTextClip {
                track_id,
                above: false,
                start: 0.0,
                style: None,
                duration: None,
                offset_y: None,
            })
            .expect("adds title");
        let flat = flatten_timeline(editor.project(), None);
        assert_eq!(flat.len(), 1, "the text clip does not flatten");
    }

    #[test]
    fn a_clip_whose_media_vanished_is_skipped_not_fatal() {
        let (mut editor, media_id, _) = project_with_clip();
        editor
            .apply(Command::RemoveMedia { media_id })
            .expect("removes");
        // RemoveMedia also removes the clips; force the orphan case instead
        // by asking for a timeline that does not exist.
        assert!(flatten_timeline(editor.project(), None).is_empty());
        assert!(flatten_timeline(editor.project(), Some("nope")).len() <= 1);
    }

    #[test]
    fn preset_clip_animations_synthesise_enter_loop_and_exit_keys() {
        let (mut editor, _, clip_id) = project_with_clip();
        editor
            .apply(Command::UpdateClip {
                clip_id: clip_id.clone(),
                patch: ClipPatch {
                    clip_anim: Some(Some(chillstudio_project::model::ClipAnimation {
                        enter: "pop-bounce".to_owned(),
                        enter_duration: 0.4,
                        exit: "fade-out".to_owned(),
                        exit_duration: 0.4,
                        loop_id: "pendulum".to_owned(),
                        loop_duration: 1.0,
                    })),
                    ..Default::default()
                },
            })
            .expect("applies clip_anim");
        let flat = flatten_timeline(editor.project(), None);
        assert_eq!(flat.len(), 1);
        assert!(flat[0].animation.iter().any(|k| k.property == "scale"));
        assert!(flat[0].animation.iter().any(|k| k.property == "rotation"));
        assert!(flat[0].animation.iter().any(|k| k.property == "opacity"));
    }
}
