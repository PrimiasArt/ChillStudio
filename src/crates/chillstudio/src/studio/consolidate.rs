// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 PrimiasArt and ChillStudio contributors

//! Selection consolidation: render first, then replace in one undo step.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use chillstudio_host::consolidate::{CompoundPlan, Consolidation};
use chillstudio_project::consolidation_clips;

use super::*;

pub(super) struct MergeJob {
    cancel: Arc<AtomicBool>,
    progress: f32,
}

/// Removes an unadopted render even when its project was closed before
/// the worker's callback arrived. Successful edits keep the generated media
/// through undo/redo and across cache clearing.
struct RenderedFile {
    folder: PathBuf,
    keep: bool,
}

impl Drop for RenderedFile {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_file(self.folder.join("merged.mp4"));
            let _ = std::fs::remove_dir(&self.folder);
        }
    }
}

impl Studio {
    pub fn merge_blocked(&self) -> Option<String> {
        if self.merge_job.is_some() {
            return None; // The same action cancels a running merge.
        }
        if self.selection.iter().any(|id| {
            self.clip(id)
                .is_some_and(|clip| self.locked(&clip.track_id))
        }) {
            return Some(t("studio.mergeTrackLocked"));
        }
        chillstudio_project::why_not_merge(self.timeline(), &self.selection)?;
        if self.host.exporter.is_busy() {
            return Some(t("studio.mergeExportBusy"));
        }
        consolidation_clips(self.timeline(), &self.selection)
            .err()
            .map(|error| error.to_string())
    }

    pub(super) fn merge_label(&self) -> String {
        match &self.merge_job {
            Some(job) => tf(
                "studio.mergeCancelProgress",
                &[&format!("{:.0}", job.progress * 100.0)],
            ),
            None => t("studio.mergeSelected"),
        }
    }

    pub(super) fn cancel_merge(&mut self) {
        if let Some(job) = self.merge_job.take() {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }

    pub fn merge(&mut self) {
        if let Some(job) = &self.merge_job {
            job.cancel.store(true, Ordering::Relaxed);
            return;
        }
        self.flush_commit();
        if let Some(reason) = self.merge_blocked() {
            self.notify(&reason, true);
            return;
        }
        if chillstudio_project::why_not_merge(self.timeline(), &self.selection).is_none() {
            let clip_ids = self.selection.clone();
            if let Some(created) = self.apply(Command::MergeClips { clip_ids }) {
                self.selection = vec![created];
            }
            return;
        }
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let plan = match Consolidation::new(session.project(), &self.selection) {
            Ok(plan) => plan,
            Err(error) => {
                self.notify(&error, true);
                return;
            }
        };
        let job = match self.host.exporter.begin() {
            Ok(job) => job,
            Err(error) => {
                self.notify(&error, true);
                return;
            }
        };
        let root = PathBuf::from(session.path());
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let folder = root.join("media").join(format!("merged-{stamp}"));
        if let Err(error) =
            std::fs::create_dir_all(root.join("media")).and_then(|()| std::fs::create_dir(&folder))
        {
            self.notify(&tf("studio.mergeFailed", &[&error.to_string()]), true);
            return;
        }
        let rendered = RenderedFile {
            folder: folder.clone(),
            keep: false,
        };
        let output = folder.join("merged.mp4");
        let request = plan.request(session.project(), &root, &output);
        let compositor = self.host.monitor.off_thread();
        self.merge_job = Some(MergeJob {
            cancel: job.cancel_handle(),
            progress: 0.0,
        });
        self.pause();
        self.notify(&t("studio.mergeStarted"), false);
        let epoch = crate::host::project_epoch();
        spawn_in_project(
            move || {
                let mut last = -1.0;
                let result = chillstudio_host::export::run_on(
                    &request,
                    compositor,
                    job.cancel_flag(),
                    |progress| {
                        let fraction =
                            (progress.frame as f32 / progress.total.max(1) as f32).clamp(0.0, 1.0);
                        if fraction - last >= 0.02 {
                            last = fraction;
                            on_ui_in_project(epoch, move |studio, _, _| {
                                if let Some(job) = studio.merge_job.as_mut() {
                                    job.progress = fraction;
                                }
                            });
                        }
                    },
                );
                let cancel = job.cancel_handle();
                (plan, rendered, output, cancel, result)
            },
            |studio, _, _, (plan, mut rendered, output, cancel, result)| {
                studio.merge_job = None;
                if cancel.load(Ordering::Relaxed) {
                    studio.notify(&t("studio.mergeCancelled"), false);
                    return;
                }
                let outcome = result.and_then(|_| {
                    let summary = media::probe(&output.to_string_lossy())?;
                    let mut item = summary.to_new_media();
                    item.name = t("studio.mergedClips");
                    item.origin = Some(model::MediaOrigin::Processed);
                    studio.flush_commit();
                    let command = plan.replacement(studio.project(), item)?;
                    // Locking a lane while rendering must also prevent adoption.
                    if studio.locked(plan.track_id()) {
                        return Err(t("studio.mergeTrackLocked"));
                    }
                    studio
                        .apply(command)
                        .ok_or_else(|| t("studio.mergeCouldNotReplace"))
                });
                match outcome {
                    Ok(id) => {
                        rendered.keep = true;
                        studio.selection = vec![id];
                        studio.transition_selected = None;
                        studio.request_media_art();
                        studio.request_preview();
                        studio.notify(&t("studio.mergeFinished"), false);
                    }
                    Err(error) => studio.notify(&tf("studio.mergeFailed", &[&error]), true),
                }
            },
        );
    }

    /// Resolves the companion `[Compound N]` sub-timeline ID for a compound clip
    /// on the active timeline, if one exists.
    pub fn compound_timeline_for(&self, clip: &Clip) -> Option<String> {
        let project = self.project();
        let label = project
            .media_by_id(&clip.media_id)
            .map(|m| m.name.as_str())
            .unwrap_or(clip.name.as_str());
        if !label.starts_with("[Compound ") {
            return None;
        }
        project
            .timelines
            .iter()
            .find(|tl| tl.id != project.active_timeline_id && tl.name == label)
            .map(|tl| tl.id.clone())
    }

    /// Opens the companion sub-timeline of compound clip `id` so individual
    /// layers can be inspected or edited directly.
    pub fn open_compound_timeline(&mut self, id: &str) {
        let Some(sub_tl_id) = self.clip(id).and_then(|c| self.compound_timeline_for(c)) else {
            return;
        };
        self.flush_commit();
        self.selection.clear();
        self.transition_selected = None;
        self.apply(Command::SelectTimeline {
            timeline_id: sub_tl_id,
        });
    }

    /// Creates a CapCut-style Compound Clip (`Alt+G`): composites all selected
    /// clips across any number of lanes into a single clip on the main timeline
    /// while archiving the live multi-lane layers into a `[Compound N]`
    /// sub-timeline for 1-click unpacking (`Alt+Shift+G`), all in one Undo step.
    pub fn create_compound_clip(&mut self) {
        if let Some(job) = &self.merge_job {
            job.cancel.store(true, Ordering::Relaxed);
            return;
        }
        self.flush_commit();
        if self.selection.is_empty() {
            if let Some(id) = self.menu_target.clone() {
                self.selection = vec![id];
            }
        }
        if self.selection.iter().any(|id| {
            self.clip(id)
                .is_some_and(|clip| self.locked(&clip.track_id))
        }) {
            self.notify(&t("studio.mergeTrackLocked"), true);
            return;
        }
        if self.host.exporter.is_busy() {
            self.notify(&t("studio.mergeExportBusy"), true);
            return;
        }
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let plan = match CompoundPlan::new(session.project(), &self.selection) {
            Ok(plan) => plan,
            Err(error) => {
                self.notify(&error, true);
                return;
            }
        };
        let job = match self.host.exporter.begin() {
            Ok(job) => job,
            Err(error) => {
                self.notify(&error, true);
                return;
            }
        };
        let root = PathBuf::from(session.path());
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let folder = root.join("media").join(format!("compound-{stamp}"));
        if let Err(error) =
            std::fs::create_dir_all(root.join("media")).and_then(|()| std::fs::create_dir(&folder))
        {
            self.notify(&tf("studio.mergeFailed", &[&error.to_string()]), true);
            return;
        }
        let rendered = RenderedFile {
            folder: folder.clone(),
            keep: false,
        };
        let output = folder.join("merged.mp4");
        let request = plan.request(session.project(), &root, &output);
        let compositor = self.host.monitor.off_thread();
        self.merge_job = Some(MergeJob {
            cancel: job.cancel_handle(),
            progress: 0.0,
        });
        self.pause();
        self.notify(&t("studio.compoundStarted"), false);
        let epoch = crate::host::project_epoch();
        spawn_in_project(
            move || {
                let mut last = -1.0;
                let result = chillstudio_host::export::run_on(
                    &request,
                    compositor,
                    job.cancel_flag(),
                    |progress| {
                        let fraction =
                            (progress.frame as f32 / progress.total.max(1) as f32).clamp(0.0, 1.0);
                        if fraction - last >= 0.02 {
                            last = fraction;
                            on_ui_in_project(epoch, move |studio, _, _| {
                                if let Some(job) = studio.merge_job.as_mut() {
                                    job.progress = fraction;
                                }
                            });
                        }
                    },
                );
                let cancel = job.cancel_handle();
                (plan, rendered, output, cancel, result)
            },
            |studio, _, _, (plan, mut rendered, output, cancel, result)| {
                studio.merge_job = None;
                if cancel.load(Ordering::Relaxed) {
                    studio.notify(&t("studio.mergeCancelled"), false);
                    return;
                }
                let outcome = result.and_then(|_| {
                    plan.verify_unchanged(studio.project())?;
                    if studio.locked(&plan.dest_track_id) {
                        return Err(t("studio.mergeTrackLocked"));
                    }
                    let summary = media::probe(&output.to_string_lossy())?;
                    let mut item = summary.to_new_media();
                    item.name = plan.compound_name.clone();
                    item.origin = Some(model::MediaOrigin::Processed);

                    studio.flush_commit();
                    let gesture = Some("compound-clip");
                    let parent_tl = plan.timeline_id.clone();

                    // 1. Archive all original layers into a companion `[Compound N]` sub-timeline.
                    let sub_tl_id = studio
                        .apply_in(gesture, Command::AddTimeline)
                        .ok_or_else(|| t("studio.mergeCouldNotReplace"))?;
                    studio.apply_in(
                        gesture,
                        Command::RenameTimeline {
                            timeline_id: sub_tl_id.clone(),
                            name: plan.compound_name.clone(),
                        },
                    );
                    let needed_lanes = plan.max_row.saturating_sub(plan.min_row) + 1;
                    while studio.timeline().tracks.len() < needed_lanes {
                        if studio
                            .apply_in(gesture, Command::AddTrack { bottom: false })
                            .is_none()
                        {
                            break;
                        }
                    }
                    let sub_tracks: Vec<String> = studio
                        .timeline()
                        .tracks
                        .iter()
                        .map(|t| t.id.clone())
                        .collect();
                    for (row, clip) in &plan.clips {
                        let rel_row =
                            (row.saturating_sub(plan.min_row)).min(sub_tracks.len().saturating_sub(1));
                        let rel_start = (clip.start - plan.origin_start).max(0.0);
                        let _ = studio.place_copy(clip, &sub_tracks[rel_row], rel_start, gesture);
                    }

                    // 2. Return to the parent timeline, remove selected clips, and place the compound clip.
                    studio.apply_in(
                        gesture,
                        Command::SelectTimeline {
                            timeline_id: parent_tl,
                        },
                    );
                    let path = item.path.clone();
                    let media_id = studio
                        .apply_in(gesture, Command::AddMedia { item })
                        .or_else(|| {
                            studio
                                .project()
                                .media
                                .iter()
                                .find(|m| m.path == path)
                                .map(|m| m.id.clone())
                        })
                        .ok_or_else(|| t("studio.mergeCouldNotReplace"))?;
                    let clip_ids: Vec<String> =
                        plan.clips.iter().map(|(_, c)| c.id.clone()).collect();
                    studio.apply_in(
                        gesture,
                        Command::RemoveClips {
                            clip_ids,
                            ripple: false,
                        },
                    );
                    let lane_end = studio
                        .timeline()
                        .clips
                        .iter()
                        .filter(|c| c.track_id == plan.dest_track_id)
                        .map(|c| c.start + c.duration)
                        .fold(0.0, f64::max)
                        .max(plan.origin_start);
                    let compound_clip_id = studio
                        .apply_in(
                            gesture,
                            Command::AddClip {
                                media_id,
                                track_id: plan.dest_track_id.clone(),
                                start: lane_end,
                                ripple: false,
                            },
                        )
                        .ok_or_else(|| t("studio.mergeCouldNotReplace"))?;
                    if (lane_end - plan.origin_start).abs() > 1e-6 {
                        studio.apply_in(
                            gesture,
                            Command::MoveClips {
                                moves: vec![ClipMove {
                                    clip_id: compound_clip_id.clone(),
                                    start: plan.origin_start,
                                    track_id: plan.dest_track_id.clone(),
                                }],
                            },
                        );
                    }
                    if let Some(session) = studio.session.as_mut() {
                        session.end_gesture();
                    }
                    Ok(compound_clip_id)
                });
                match outcome {
                    Ok(id) => {
                        rendered.keep = true;
                        studio.selection = vec![id];
                        studio.transition_selected = None;
                        studio.request_media_art();
                        studio.request_preview();
                        studio.notify(&t("studio.compoundCreated"), false);
                    }
                    Err(error) => {
                        if let Some(session) = studio.session.as_mut() {
                            session.end_gesture();
                        }
                        studio.notify(&tf("studio.mergeFailed", &[&error]), true);
                    }
                }
            },
        );
    }

    /// Unpacks a Compound Clip (`Alt+Shift+G`): restores all live layers from
    /// its companion `[Compound N]` sub-timeline back onto the active timeline
    /// at the compound clip's position in one Undo step.
    pub fn unpack_compound_clip(&mut self, target_id: Option<&str>) {
        self.flush_commit();
        let chosen = target_id
            .map(str::to_owned)
            .or_else(|| self.sole_selection())
            .or_else(|| self.menu_target.clone());
        let Some(comp_clip) = chosen.and_then(|id| self.clip(&id).cloned()) else {
            return;
        };
        if self.locked(&comp_clip.track_id) {
            self.notify(&t("studio.mergeTrackLocked"), true);
            return;
        }
        let Some(sub_tl_id) = self.compound_timeline_for(&comp_clip) else {
            self.notify(&t("studio.notCompoundClip"), true);
            return;
        };
        let Some(sub_tl) = self
            .project()
            .timelines
            .iter()
            .find(|tl| tl.id == sub_tl_id)
            .cloned()
        else {
            return;
        };
        let Some(base_row) = self
            .timeline()
            .tracks
            .iter()
            .position(|t| t.id == comp_clip.track_id)
        else {
            return;
        };
        let mut sub_items: Vec<(usize, Clip)> = sub_tl
            .clips
            .iter()
            .filter_map(|c| {
                let row = sub_tl.tracks.iter().position(|t| t.id == c.track_id)?;
                Some((row, (**c).clone()))
            })
            .collect();
        if sub_items.is_empty() {
            return;
        }
        sub_items.sort_by(|a, b| a.1.start.total_cmp(&b.1.start).then_with(|| a.0.cmp(&b.0)));
        let max_sub_row = sub_items.iter().map(|(r, _)| *r).max().unwrap_or(0);

        let gesture = Some("unpack-compound");
        let needed_total = base_row + max_sub_row + 1;
        while self.timeline().tracks.len() < needed_total {
            if self
                .apply_in(gesture, Command::AddTrack { bottom: false })
                .is_none()
            {
                break;
            }
        }
        self.apply_in(
            gesture,
            Command::RemoveClips {
                clip_ids: vec![comp_clip.id.clone()],
                ripple: false,
            },
        );
        let tracks: Vec<String> = self
            .timeline()
            .tracks
            .iter()
            .map(|t| t.id.clone())
            .collect();
        let mut unpacked = Vec::new();
        for (sub_row, sub_clip) in &sub_items {
            let dest_row = (base_row + sub_row).min(tracks.len().saturating_sub(1));
            if self.locked(&tracks[dest_row]) {
                continue;
            }
            let at = (comp_clip.start + sub_clip.start).max(0.0);
            if let Some(id) = self.place_copy(sub_clip, &tracks[dest_row], at, gesture) {
                unpacked.push(id);
            }
        }
        if let Some(session) = self.session.as_mut() {
            session.end_gesture();
        }
        if !unpacked.is_empty() {
            self.selection = unpacked;
        }
        self.notify(&t("studio.compoundUnpacked"), false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unadopted_render_is_removed_but_adopted_media_survives() {
        let folder =
            std::env::temp_dir().join(format!("chillstudio-merge-cleanup-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let output = folder.join("merged.mp4");
        std::fs::write(&output, b"rendered source").unwrap();
        drop(RenderedFile {
            folder: folder.clone(),
            keep: false,
        });
        assert!(
            !folder.exists(),
            "cancel, failure and stale delivery clean up the source"
        );
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(&output, b"adopted source").unwrap();
        drop(RenderedFile {
            folder: folder.clone(),
            keep: true,
        });
        assert!(output.is_file(), "undo/redo still needs adopted media");
        std::fs::remove_file(output).unwrap();
        std::fs::remove_dir(folder).unwrap();
    }
}
