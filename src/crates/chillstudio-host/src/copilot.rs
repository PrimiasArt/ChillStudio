// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 PrimiasArt and ChillStudio contributors

//! Step 5 NKI AI Copilot & Ecosystem Automation:
//!
//! 1. **LLM-Powered AI Copilot** ([`plan_with_gemini`]): translates arbitrary
//!    Vietnamese or English editing instructions into validated
//!    `chillstudio_project` [`Command`] batches via the Gemini Interactions API
//!    (`GEMINI_API_KEY` / `CHILLSTUDIO_AI_KEY`).
//! 2. **Beat-Synced Auto-Montage** ([`run_beat_montage`]): analyses musical
//!    beats on an audio asset in the bin and cuts visual B-roll clips onto
//!    consecutive beat bars in one undoable gesture.
//! 3. **Chill Automation Scene Manifest Importer** ([`AutomationManifest`],
//!    [`build_project_from_manifest`]): builds a complete, ready-to-edit
//!    `.chillstudio` project folder from a declarative JSON scene manifest
//!    (scenes, voiceovers, ducked BGM, captions).

use chillstudio_project::commands::{ClipPatch, Command, TrimEdge};
use chillstudio_project::model::{AppliedFilter, MediaKind, Project, TextStyle, ranges};
use chillstudio_project::smart::{
    BrollAsset, execute_beat_montage, find_beat_times, word_caption_commands,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::projects::{self, ProjectInfo};
use crate::session::Session;

/// Default Gemini Interactions REST endpoint.
const DEFAULT_GEMINI_ENDPOINT: &str = "https://generativelanguage.googleapis.com/v1beta/interactions";
/// Default fast general-purpose Gemini model ID (override with `CHILLSTUDIO_AI_MODEL`).
const DEFAULT_GEMINI_MODEL: &str = "gemini-4-hydrogen";

/// Resolves the Gemini API key from an explicit parameter or environment
/// variables (`GEMINI_API_KEY`, then `CHILLSTUDIO_AI_KEY`).
pub fn resolve_api_key(explicit: Option<&str>) -> Option<String> {
    if let Some(key) = explicit.map(str::trim).filter(|k| !k.is_empty()) {
        return Some(key.to_owned());
    }
    for var in ["GEMINI_API_KEY", "CHILLSTUDIO_AI_KEY"] {
        if let Ok(val) = std::env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_owned());
            }
        }
    }
    None
}

/// Returns `true` when an explicit or environment AI API key is configured.
pub fn has_ai_key(explicit: Option<&str>) -> bool {
    resolve_api_key(explicit).is_some()
}

/// Summarises `project`'s active timeline and bin media, sends `prompt` to the
/// Gemini Interactions API, and returns a validated sequence of [`Command`]s
/// ready to commit as one atomic undo step.
pub fn plan_with_gemini(
    project: &Project,
    prompt: &str,
    api_key: Option<&str>,
) -> Result<Vec<Command>, String> {
    let key = resolve_api_key(api_key).ok_or_else(|| {
        "No AI API key configured (set GEMINI_API_KEY or CHILLSTUDIO_AI_KEY)".to_owned()
    })?;
    let endpoint = std::env::var("CHILLSTUDIO_AI_ENDPOINT")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_GEMINI_ENDPOINT.to_owned());
    let model = std::env::var("CHILLSTUDIO_AI_MODEL")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_GEMINI_MODEL.to_owned());

    let context = summarize_project_for_llm(project);
    let system_instruction = "\
You are the NKI AI Video Editing Copilot inside Chill Studio. \
Translate the user's Vietnamese or English editing instruction into a JSON array of ChillStudio `Command` objects. \
Return ONLY valid JSON: either `[ ... ]` or `{\"commands\": [ ... ]}`.\n\
Each Command has `\"op\"` in camelCase plus camelCase fields:\n\
- `{\"op\": \"setTimelineVideo\", \"timelineId\": \"TL1\", \"video\": {\"width\": 1080, \"height\": 1920, \"rateNum\": 30, \"rateDen\": 1}}`\n\
- `{\"op\": \"addClip\", \"mediaId\": \"m1\", \"trackId\": \"T1\", \"start\": 0.0, \"ripple\": false}`\n\
- `{\"op\": \"addClipAtFirstFree\", \"mediaId\": \"m1\", \"start\": 0.0}`\n\
- `{\"op\": \"addTextClip\", \"trackId\": null, \"above\": true, \"start\": 0.0, \"duration\": 3.0, \"offsetY\": 0.3, \"style\": {\"content\": \"Hello\", \"fontSize\": 0.05}}`\n\
- `{\"op\": \"trimClip\", \"clipId\": \"c1\", \"edge\": \"start\"|\"end\", \"delta\": 1.0, \"ripple\": true}`\n\
- `{\"op\": \"splitClips\", \"clipIds\": [\"c1\"], \"time\": 5.0}`\n\
- `{\"op\": \"removeClips\", \"clipIds\": [\"c1\"], \"ripple\": true}`\n\
- `{\"op\": \"moveClips\", \"moves\": [{\"clipId\": \"c1\", \"trackId\": \"T1\", \"start\": 0.0}]}`\n\
- `{\"op\": \"setClipSpeed\", \"clipId\": \"c1\", \"speed\": 1.5}`\n\
- `{\"op\": \"setClipTransform\", \"clipId\": \"c1\", \"scale\": 1.2, \"offsetX\": 0.0, \"offsetY\": 0.0}`\n\
- `{\"op\": \"updateClip\", \"clipId\": \"c1\", \"patch\": {\"volume\": 0.8, \"fadeIn\": 0.3, \"fadeOut\": 0.5, \"muted\": false, \"opacity\": 1.0, \"filters\": [{\"id\": \"chillstudio.denoise\", \"params\": {\"strength\": 55.0}, \"enabled\": true}], \"videoEffects\": [{\"id\": \"chillstudio.warm\", \"params\": {}, \"enabled\": true}]}}`\n\
- `{\"op\": \"addTrack\", \"bottom\": false}`\n\
Built-in audio filter IDs: `chillstudio.denoise` (`strength` 0..100), `chillstudio.enhance-voice` (`amount` 0..100), `chillstudio.loudness` (`target` -30..-12).\n\
Built-in video effect IDs: `chillstudio.warm`, `chillstudio.cool`, `chillstudio.vignette`, `chillstudio.halation`, `chillstudio.corona`, `chillstudio.grain`.\n\
Only reference existing `timelineId`, `trackId`, `clipId`, and `mediaId` values from the provided project snapshot.";

    let user_input = format!(
        "Current project snapshot:\n{context}\n\nUser instruction:\n{}",
        prompt.trim()
    );
    let payload = json!({
        "model": model,
        "system_instruction": system_instruction,
        "input": user_input,
        "response_format": {
            "type": "text",
            "mime_type": "application/json"
        }
    });
    let payload_str =
        serde_json::to_string(&payload).map_err(|e| format!("failed to encode AI request: {e}"))?;

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(15))
        .timeout_read(std::time::Duration::from_secs(45))
        .build();

    let response = agent
        .post(&endpoint)
        .set("Content-Type", "application/json")
        .set("x-goog-api-key", &key)
        .send_string(&payload_str)
        .map_err(|err| match err {
            ureq::Error::Status(code, resp) => {
                let detail = resp.into_string().unwrap_or_default();
                let snippet: String = detail.chars().take(240).collect();
                format!("Gemini API returned HTTP {code}: {snippet}")
            }
            other => format!("Gemini API request failed: {other}"),
        })?;

    let body = response
        .into_string()
        .map_err(|e| format!("failed reading Gemini API response: {e}"))?;
    parse_gemini_commands(&body, project)
}

fn summarize_project_for_llm(project: &Project) -> String {
    let tl = project.active();
    let media_summary: Vec<serde_json::Value> = project
        .media
        .iter()
        .take(60)
        .map(|m| {
            json!({
                "id": m.id,
                "name": m.name,
                "kind": m.kind,
                "duration": m.duration,
                "width": m.width,
                "height": m.height,
                "hasAudio": m.has_audio,
            })
        })
        .collect();
    let tracks_summary: Vec<serde_json::Value> = tl
        .tracks
        .iter()
        .map(|t| json!({"id": t.id, "visible": t.visible, "muted": t.muted}))
        .collect();
    let clips_summary: Vec<serde_json::Value> = tl
        .clips
        .iter()
        .take(120)
        .map(|c| {
            json!({
                "id": c.id,
                "trackId": c.track_id,
                "kind": c.kind,
                "mediaId": c.media_id,
                "name": c.name,
                "start": c.start,
                "duration": c.duration,
                "sourceStart": c.source_start,
                "speed": c.speed,
                "volume": c.volume,
                "muted": c.muted,
                "scale": c.scale,
                "offsetX": c.offset_x,
                "offsetY": c.offset_y,
                "text": c.text.as_ref().map(|t| &t.content),
            })
        })
        .collect();
    json!({
        "activeTimelineId": tl.id,
        "timelineName": tl.name,
        "video": tl.video,
        "duration": tl.duration(),
        "tracks": tracks_summary,
        "clips": clips_summary,
        "media": media_summary,
    })
    .to_string()
}

/// Extracts and dry-run validates [`Command`] items from a Gemini Interactions
/// (or classic `generateContent`) JSON response payload against `project`.
pub fn parse_gemini_commands(response_body: &str, project: &Project) -> Result<Vec<Command>, String> {
    let root: serde_json::Value = serde_json::from_str(response_body)
        .map_err(|e| format!("AI response is not valid JSON: {e}"))?;

    // 1. Extract model text from Gemini Interactions (`steps[*].content[*].text`),
    //    `output_text`, or `generateContent` (`candidates[0].content.parts[0].text`).
    let mut extracted_text = String::new();
    if let Some(steps) = root.get("steps").and_then(|v| v.as_array()) {
        for step in steps {
            if step.get("type").and_then(|t| t.as_str()) == Some("model_output")
                && let Some(contents) = step.get("content").and_then(|c| c.as_array())
            {
                for part in contents {
                    if let Some(t) = part.get("text").and_then(|t| t.as_str()) {
                        extracted_text.push_str(t);
                    }
                }
            }
        }
    }
    if extracted_text.trim().is_empty()
        && let Some(out) = root.get("output_text").and_then(|v| v.as_str())
    {
        extracted_text.push_str(out);
    }
    if extracted_text.trim().is_empty()
        && let Some(cand_text) = root
            .get("candidates")
            .and_then(|c| c.as_array())
            .and_then(|c| c.first())
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(|p| p.as_array())
            .and_then(|p| p.first())
            .and_then(|p| p.get("text"))
            .and_then(|t| t.as_str())
    {
        extracted_text.push_str(cand_text);
    }

    let cleaned = strip_markdown_json_fence(extracted_text.trim());
    if cleaned.is_empty() {
        return Err("AI returned an empty command plan".to_owned());
    }

    let parsed_val: serde_json::Value = serde_json::from_str(cleaned)
        .map_err(|e| format!("AI output is not valid Command JSON: {e}"))?;
    let cmd_array = if parsed_val.is_array() {
        parsed_val
    } else if let Some(arr) = parsed_val.get("commands").cloned() {
        arr
    } else {
        // Single command object returned directly.
        serde_json::Value::Array(vec![parsed_val])
    };

    let raw_commands: Vec<Command> = serde_json::from_value(cmd_array)
        .map_err(|e| format!("AI returned unrecognised Command schema: {e}"))?;

    // Dry-run validate sequentially on an isolated copy of `project` so invalid
    // commands are rejected cleanly before touching the live session.
    let doc = chillstudio_project::to_document(
        &chillstudio_project::DocumentSettings {
            name: "copilot-stage".to_owned(),
            width: project.active().video.width,
            height: project.active().video.height,
            rate_num: project.active().video.rate_num,
            rate_den: project.active().video.rate_den,
        },
        project,
    );
    let valid: Vec<Command> = if let Some(mut stage) = chillstudio_project::Editor::from_document(&doc) {
        raw_commands
            .into_iter()
            .filter(|cmd| stage.apply(cmd.clone()).is_ok())
            .collect()
    } else {
        raw_commands
    };

    if valid.is_empty() {
        return Err("AI produced no applicable commands for this timeline".to_owned());
    }
    Ok(valid)
}

fn strip_markdown_json_fence(text: &str) -> &str {
    let trimmed = text.trim();
    if let Some(rest) = trimmed.strip_prefix("```") {
        let after_lang = rest
            .find('\n')
            .map(|idx| &rest[idx + 1..])
            .unwrap_or(rest);
        return after_lang
            .trim_end()
            .strip_suffix("```")
            .unwrap_or(after_lang)
            .trim();
    }
    trimmed
}

// ============================================================================
// Beat-Synced Auto-Montage Runner
// ============================================================================

/// Detects musical beats on an audio (or audio-carrying) bin item in `session`
/// and cuts all visual B-roll bin items onto consecutive beat intervals as a
/// single undoable edit gesture. Returns the number of B-roll clips placed.
pub fn run_beat_montage(session: &mut Session) -> Result<usize, String> {
    let project = session.project();
    let music_media = project
        .media
        .iter()
        .find(|m| m.kind == MediaKind::Audio)
        .or_else(|| {
            project
                .media
                .iter()
                .find(|m| m.kind == MediaKind::Video && m.has_audio)
        })
        .cloned()
        .ok_or_else(|| "import a music or audio file into the bin first".to_owned())?;

    let broll_assets: Vec<BrollAsset> = project
        .media
        .iter()
        .filter(|m| {
            m.id != music_media.id && matches!(m.kind, MediaKind::Video | MediaKind::Image)
        })
        .map(|m| BrollAsset {
            media_id: m.id.clone(),
            kind: m.kind,
            duration: m.duration,
        })
        .collect();
    if broll_assets.is_empty() {
        return Err("import at least one B-roll video or image into the bin first".to_owned());
    }

    let audio_dur = music_media.duration.unwrap_or(15.0).max(1.0);
    let opts = chillstudio_media::AudioOptions {
        start: Some(0.0),
        duration: Some(audio_dur),
        filters: Vec::new(),
        rate: 8_000,
        channels: 1,
        format: chillstudio_media::SampleFormat::F32,
        stream: None,
    };
    let samples = chillstudio_media::AudioDecoder::open(&music_media.path, &opts)
        .and_then(|mut dec| dec.collect_f32())
        .unwrap_or_default();
    let beats = find_beat_times(&samples, 8_000, 1, 0.35, 1.35);

    let placed = execute_beat_montage(
        &music_media.id,
        audio_dur,
        &broll_assets,
        &beats,
        |cmd| {
            session
                .apply_within(Some("beat-montage"), cmd)
                .ok()
                .and_then(|v| v.created_id)
        },
    );
    session.end_gesture();
    Ok(placed)
}

// ============================================================================
// Chill Automation Ecosystem Bridge — Scene Manifest -> .chillstudio Project
// ============================================================================

/// One scene in a declarative [`AutomationManifest`].
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneSpec {
    /// Path to the visual video or image asset for this scene.
    pub visual: String,
    /// Optional path to the spoken voiceover audio file for this scene.
    #[serde(default)]
    pub voiceover: Option<String>,
    /// Optional explicit scene duration in seconds; defaults to the voiceover's
    /// probed duration, or the visual's duration (`5.0`s for stills).
    #[serde(default)]
    pub duration: Option<f64>,
    /// Optional subtitle or narration script rendered over this scene.
    #[serde(default)]
    pub caption: Option<String>,
    /// When `true`, attaches the 3-stage Studio Voice cleanup chain to `voiceover`.
    #[serde(default)]
    pub clean_voice: bool,
}

/// Declarative multi-scene project specification bridging automated content
/// pipelines (such as Chill Automation) directly into a non-destructive,
/// ready-to-edit `.chillstudio` project folder.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationManifest {
    /// Parent directory where the `.chillstudio` project folder will be created.
    pub location: String,
    /// Project display name.
    pub name: String,
    /// Output frame width (`1080` when absent).
    #[serde(default)]
    pub width: Option<u32>,
    /// Output frame height (`1920` when absent).
    #[serde(default)]
    pub height: Option<u32>,
    /// Frame rate numerator (`30` when absent).
    #[serde(default)]
    pub rate_num: Option<i64>,
    /// Frame rate denominator (`1` when absent).
    #[serde(default)]
    pub rate_den: Option<i64>,
    /// Ordered scenes assembled sequentially along the timeline.
    pub scenes: Vec<SceneSpec>,
    /// Optional background music path placed underneath all scenes.
    #[serde(default)]
    pub bgm: Option<String>,
    /// Linear gain for `bgm` (`0.18` ducked background level when absent).
    #[serde(default)]
    pub bgm_volume: Option<f64>,
    /// Whether scene captions render as TikTok pop-in word groups (`true` when absent).
    #[serde(default)]
    pub tiktok_captions: Option<bool>,
}

/// Probes all referenced media files, creates a new `.chillstudio` project
/// folder on disk, lays out every scene's visual, voiceover, ducked background
/// music, and captions across dedicated tracks, saves the project, and returns
/// its [`ProjectInfo`] and open [`Session`].
pub fn build_project_from_manifest(
    manifest: &AutomationManifest,
) -> Result<(ProjectInfo, Session), String> {
    if manifest.scenes.is_empty() {
        return Err("manifest must contain at least one scene".to_owned());
    }

    let width = manifest.width.unwrap_or(1080).max(16);
    let height = manifest.height.unwrap_or(1920).max(16);
    let rate_num = manifest.rate_num.unwrap_or(30).max(1);
    let rate_den = manifest.rate_den.unwrap_or(1).max(1);
    let target_aspect = width as f64 / height as f64;
    let use_tiktok = manifest.tiktok_captions.unwrap_or(true);

    // 1. Pre-flight probe every media file before touching disk so a missing
    //    asset fails cleanly without leaving an empty project folder behind.
    let mut probed_scenes = Vec::with_capacity(manifest.scenes.len());
    for (idx, scene) in manifest.scenes.iter().enumerate() {
        let vis = crate::media::probe(&scene.visual)
            .map_err(|e| format!("scene {} visual ({}): {e}", idx + 1, scene.visual))?;
        let vo = match scene.voiceover.as_deref() {
            Some(vo_path) if !vo_path.trim().is_empty() => Some(
                crate::media::probe(vo_path)
                    .map_err(|e| format!("scene {} voiceover ({vo_path}): {e}", idx + 1))?,
            ),
            _ => None,
        };
        probed_scenes.push((scene, vis, vo));
    }
    let probed_bgm = match manifest.bgm.as_deref() {
        Some(bgm_path) if !bgm_path.trim().is_empty() => {
            Some(crate::media::probe(bgm_path).map_err(|e| format!("bgm ({bgm_path}): {e}"))?)
        }
        _ => None,
    };

    // 2. Create project folder and open session.
    let info = projects::create(
        &manifest.location,
        &manifest.name,
        width,
        height,
        rate_num,
        rate_den,
    )?;
    let mut session = Session::open_info(&info)?;

    // Helper that imports a probed file or reuses its existing bin ID when two
    // scenes point at the same path.
    let import_or_reuse =
        |session: &mut Session, summary: &crate::media::MediaSummary| -> Result<String, String> {
            let item = summary.to_new_media();
            let path_key = item.path.clone();
            let view = session.apply_within(Some("from-manifest"), Command::AddMedia { item })?;
            if let Some(id) = view.created_id {
                return Ok(id);
            }
            session
                .project()
                .media
                .iter()
                .find(|m| m.path == path_key)
                .map(|m| m.id.clone())
                .ok_or_else(|| format!("failed to resolve imported media ID for {path_key}"))
        };

    // Starter timelines come with tracks T1..T4; use dedicated lanes cleanly:
    // bottom track for ducked BGM, T1 for voiceovers, T2 for visuals, and
    // `above: true` for captions over everything!
    let bgm_track_id = session
        .apply_within(Some("from-manifest"), Command::AddTrack { bottom: true })?
        .created_id
        .unwrap_or_else(|| "T1".to_owned());
    let vo_track_id = "T1".to_owned();
    let vis_track_id = "T2".to_owned();

    let mut cursor = 0.0_f64;
    for (scene, vis_summary, vo_summary) in &probed_scenes {
        let vis_media_id = import_or_reuse(&mut session, vis_summary)?;
        let vo_media_id = match vo_summary {
            Some(vo) => Some(import_or_reuse(&mut session, vo)?),
            None => None,
        };

        let vo_dur = vo_summary.as_ref().and_then(|v| v.duration);
        let vis_default_dur = match vis_summary.kind {
            MediaKind::Image => 5.0,
            _ => vis_summary.duration.unwrap_or(5.0),
        };
        let scene_dur = scene
            .duration
            .or(vo_dur)
            .unwrap_or(vis_default_dur)
            .max(ranges::MIN_CLIP_DURATION);

        // Place visual clip at `cursor` on `vis_track_id`.
        if let Some(vis_clip_id) = session
            .apply_within(
                Some("from-manifest"),
                Command::AddClip {
                    media_id: vis_media_id,
                    track_id: vis_track_id.clone(),
                    start: cursor,
                    ripple: false,
                },
            )?
            .created_id
        {
            // Scale visual to fill `(width, height)` cleanly without black bars.
            if let Some(video_info) = &vis_summary.video
                && video_info.width > 0
                && video_info.height > 0
            {
                let src_aspect = video_info.width as f64 / video_info.height as f64;
                let fill_scale = (src_aspect / target_aspect)
                    .max(target_aspect / src_aspect)
                    .clamp(ranges::MIN_SCALE, ranges::MAX_SCALE);
                if (fill_scale - 1.0).abs() > 1e-3 {
                    let _ = session.apply_within(
                        Some("from-manifest"),
                        Command::SetClipTransform {
                            clip_id: vis_clip_id.clone(),
                            scale: Some(fill_scale),
                            offset_x: Some(0.0),
                            offset_y: Some(0.0),
                            rotation: None,
                            stretch_x: None,
                            stretch_y: None,
                        },
                    );
                }
            }

            let mut current_len = vis_default_dur;
            if vis_summary.kind == MediaKind::Video && current_len + 1e-4 < scene_dur {
                let slow_speed = (current_len / scene_dur).clamp(0.25, 1.0);
                let _ = session.apply_within(
                    Some("from-manifest"),
                    Command::SetClipSpeed {
                        clip_id: vis_clip_id.clone(),
                        speed: slow_speed,
                    },
                );
                current_len /= slow_speed;
            }
            let delta = scene_dur - current_len;
            if delta.abs() > 1e-4 {
                let _ = session.apply_within(
                    Some("from-manifest"),
                    Command::TrimClip {
                        clip_id: vis_clip_id.clone(),
                        edge: TrimEdge::End,
                        delta,
                        ripple: false,
                    },
                );
            }
            if vo_media_id.is_some() && vis_summary.kind == MediaKind::Video {
                let _ = session.apply_within(
                    Some("from-manifest"),
                    Command::UpdateClip {
                        clip_id: vis_clip_id,
                        patch: ClipPatch {
                            muted: Some(true),
                            ..ClipPatch::default()
                        },
                    },
                );
            }
        }

        // Place voiceover clip at `cursor` on `vo_track_id`.
        if let Some(vo_id) = vo_media_id
            && let Some(vo_clip_id) = session
                .apply_within(
                    Some("from-manifest"),
                    Command::AddClip {
                        media_id: vo_id,
                        track_id: vo_track_id.clone(),
                        start: cursor,
                        ripple: false,
                    },
                )?
                .created_id
        {
            if let Some(raw_vo_len) = vo_dur {
                let vo_delta = scene_dur.min(raw_vo_len) - raw_vo_len;
                if vo_delta.abs() > 1e-4 {
                    let _ = session.apply_within(
                        Some("from-manifest"),
                        Command::TrimClip {
                            clip_id: vo_clip_id.clone(),
                            edge: TrimEdge::End,
                            delta: vo_delta,
                            ripple: false,
                        },
                    );
                }
            }
            if scene.clean_voice {
                let mut filters = Vec::with_capacity(3);
                for (id, k, v) in [
                    ("chillstudio.denoise", "strength", 55.0),
                    ("chillstudio.enhance-voice", "amount", 65.0),
                    ("chillstudio.loudness", "target", -16.0),
                ] {
                    let mut f = AppliedFilter::new(id);
                    f.params.insert(k.to_owned(), v);
                    filters.push(f);
                }
                let _ = session.apply_within(
                    Some("from-manifest"),
                    Command::UpdateClip {
                        clip_id: vo_clip_id,
                        patch: ClipPatch {
                            filters: Some(filters),
                            ..ClipPatch::default()
                        },
                    },
                );
            }
        }

        // Place captions over `[cursor, cursor + scene_dur]`.
        if let Some(caption_text) = scene.caption.as_deref().map(str::trim)
            && !caption_text.is_empty()
        {
            if use_tiktok {
                let segs = vec![(0.0, scene_dur, caption_text.to_owned())];
                for cmd in word_caption_commands(&segs, cursor, 1.0, 3, 0.28, 0.058, None) {
                    let _ = session.apply_within(Some("from-manifest"), cmd);
                }
            } else {
                let _ = session.apply_within(
                    Some("from-manifest"),
                    Command::AddTextClip {
                        track_id: None,
                        above: true,
                        start: cursor,
                        duration: Some(scene_dur),
                        offset_y: Some(0.32),
                        style: Some(TextStyle {
                            content: caption_text.to_owned(),
                            font_size: 0.048,
                            ..TextStyle::default()
                        }),
                    },
                );
            }
        }

        cursor += scene_dur;
    }

    // Place ducked BGM underneath the full timeline span `0.0..cursor`.
    if let Some(bgm_summary) = &probed_bgm
        && cursor > 0.1
    {
        let bgm_id = import_or_reuse(&mut session, bgm_summary)?;
        if let Some(bgm_clip_id) = session
            .apply_within(
                Some("from-manifest"),
                Command::AddClip {
                    media_id: bgm_id,
                    track_id: bgm_track_id,
                    start: 0.0,
                    ripple: false,
                },
            )?
            .created_id
        {
            let bgm_raw_len = bgm_summary.duration.unwrap_or(5.0);
            let bgm_delta = cursor.min(bgm_raw_len) - bgm_raw_len;
            if bgm_delta.abs() > 1e-4 {
                let _ = session.apply_within(
                    Some("from-manifest"),
                    Command::TrimClip {
                        clip_id: bgm_clip_id.clone(),
                        edge: TrimEdge::End,
                        delta: bgm_delta,
                        ripple: false,
                    },
                );
            }
            let _ = session.apply_within(
                Some("from-manifest"),
                Command::UpdateClip {
                    clip_id: bgm_clip_id,
                    patch: ClipPatch {
                        volume: Some(manifest.bgm_volume.unwrap_or(0.18).max(0.0)),
                        fade_in: Some(0.4_f64.min(cursor * 0.1)),
                        fade_out: Some(1.2_f64.min(cursor * 0.2)),
                        ..ClipPatch::default()
                    },
                },
            );
        }
    }

    session.end_gesture();
    session.save(None)?;
    Ok((info, session))
}

/// Computes 1-Click Auto Ducking [`Command`]s for `target_clip_id` (or the
/// longest background audio clip on the active timeline), lowering its gain
/// smoothly whenever speech or dialogue plays on sibling tracks.
pub fn compute_auto_duck_commands(
    project: &Project,
    target_clip_id: Option<&str>,
) -> Vec<Command> {
    use chillstudio_project::model::ClipKind;
    let timeline = project.active();
    let target = match target_clip_id {
        Some(id) => timeline.clip(id).cloned(),
        None => timeline
            .clips
            .iter()
            .filter(|c| c.kind == ClipKind::Audio && c.muted != Some(true))
            .max_by(|a, b| a.duration.total_cmp(&b.duration))
            .map(|c| (**c).clone()),
    };
    let Some(music) = target else {
        return Vec::new();
    };

    let mut speech_spans: Vec<(f64, f64)> = Vec::new();
    for clip in &timeline.clips {
        if clip.id == music.id || clip.muted == Some(true) {
            continue;
        }
        let track_muted = timeline
            .tracks
            .iter()
            .find(|t| t.id == clip.track_id)
            .is_some_and(|t| t.muted);
        if track_muted {
            continue;
        }
        let has_sound = match clip.kind {
            ClipKind::Audio => clip.track_id != music.track_id,
            ClipKind::Video => project
                .media_by_id(&clip.media_id)
                .is_some_and(|m| m.has_audio),
            _ => false,
        };
        if !has_sound {
            continue;
        }
        let Some(media) = project.media_by_id(&clip.media_id) else {
            continue;
        };
        let speed = clip.speed.max(0.0625);
        let opts = chillstudio_media::AudioOptions {
            start: Some(clip.source_start),
            duration: Some(clip.duration * speed),
            filters: Vec::new(),
            rate: 8_000,
            channels: 1,
            format: chillstudio_media::SampleFormat::F32,
            stream: clip.audio_stream.map(|s| s as usize),
        };
        if let Ok(mut dec) = chillstudio_media::AudioDecoder::open(&media.path, &opts)
            && let Ok(samples) = dec.collect_f32()
        {
            for (s0, s1) in
                chillstudio_project::smart::find_speech_spans(&samples, 8_000, 1, -35.0, 0.14, 0.45)
            {
                speech_spans.push((clip.start + s0 / speed, clip.start + s1 / speed));
            }
        }
    }

    // Fallback to caption/title spans if no sibling audio stream yielded spans.
    if speech_spans.is_empty() {
        for clip in &timeline.clips {
            if clip.kind == ClipKind::Text {
                speech_spans.push((clip.start, clip.start + clip.duration));
            }
        }
    }

    chillstudio_project::smart::auto_duck_commands(
        &music.id,
        music.start,
        music.duration,
        music.volume,
        &speech_spans,
        0.22,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gemini_command_parser_extracts_and_validates_interactions_json() {
        let project = chillstudio_project::Editor::new().project().clone();
        let mock_response = r#"{
            "id": "inter_123",
            "status": "COMPLETED",
            "steps": [
                {
                    "type": "model_output",
                    "content": [
                        {
                            "type": "text",
                            "text": "```json\n[{\"op\": \"addTrack\", \"bottom\": false}, {\"op\": \"addTextClip\", \"above\": true, \"start\": 0.5, \"duration\": 2.0, \"style\": {\"content\": \"Xin chào NKI\"}}]\n```"
                        }
                    ]
                }
            ]
        }"#;
        let cmds = parse_gemini_commands(mock_response, &project).expect("valid commands");
        assert_eq!(cmds.len(), 2);
    }
}
