// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 PrimiasArt and ChillStudio contributors

//! Built-in CapCut-style Studio Sound Effects (SFX) library (`96` presets).
//!
//! Synthesises studio-grade 48 kHz 16-bit stereo `.wav` sound effects on
//! demand into `<AppDirs.data>/sfx/<id>.wav` with zero external asset bloat
//! and zero network requirement.

use std::f32::consts::{PI, TAU};
use std::path::{Path, PathBuf};

use crate::dirs::AppDirs;

/// Sample rate of every synthesised studio SFX `.wav` file.
pub const SFX_SAMPLE_RATE: u32 = 48_000;

/// Category shelf index for the built-in SFX browser (`1..=6`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SfxCategory {
    /// Whooshes, swishes, whip pans, and movement transitions (`1`).
    Whoosh = 1,
    /// Pops, dings, bells, clicks, and typing UI sounds (`2`).
    PopUi = 2,
    /// Impacts, Vine booms, sub drops, risers, and tape stops (`3`).
    Impacts = 3,
    /// Glitches, lasers, sci-fi scanners, and cyber transitions (`4`).
    GlitchSciFi = 4,
    /// Retro coins, arcade jumps, slide whistles, and cartoon cues (`5`).
    RetroCartoon = 5,
    /// Camera shutters, censor beeps, heartbeats, clocks, and signals (`6`).
    FoleySignals = 6,
}

impl SfxCategory {
    /// Shelf number (`1..=6`) matching `media-pane.slint`.
    pub const fn index(self) -> i32 {
        self as i32
    }
}

/// Synthesis recipe family driving [`render_sfx_samples`].
#[derive(Clone, Copy, Debug)]
enum Recipe {
    /// Filtered noise sweep `(f_start, f_end, q, pan_start, pan_end, skew, mod_hz, sub_hz)`.
    Whoosh {
        f0: f32,
        f1: f32,
        q: f32,
        pan0: f32,
        pan1: f32,
        skew: f32,
        mod_hz: f32,
        sub_hz: f32,
    },
    /// Pitch-swept sine/triangle chirp `(f0, f1, harm, click)`.
    Pop {
        f0: f32,
        f1: f32,
        harm: f32,
        click: f32,
    },
    /// Metallic FM bell or multi-note chime `(notes_hz, fm_ratio, fm_index)`.
    Chime {
        notes: &'static [f32],
        fm_ratio: f32,
        fm_index: f32,
    },
    /// Crisp mechanical UI transient bursts `(burst_ms_offsets, tone_hz, noise_mix)`.
    Clicks {
        offsets_ms: &'static [u16],
        tone_hz: f32,
        noise_mix: f32,
    },
    /// Sub-bass boom / trailer impact `(f_start, f_end, drive, punch_noise, tail_echo)`.
    Boom {
        f0: f32,
        f1: f32,
        drive: f32,
        punch: f32,
        echo: bool,
    },
    /// Cinematic riser or downlifter `(upward, f0, f1, tone_f0, tone_f1)`.
    Riser {
        upward: bool,
        f0: f32,
        f1: f32,
        tone0: f32,
        tone1: f32,
    },
    /// Digital glitch / stutter / modem burst `(seed, slices, base_hz, bit_steps)`.
    Glitch {
        seed: u32,
        slices: usize,
        base_hz: f32,
        crush: f32,
    },
    /// Sci-fi FM laser / warp / power cue `(f0, f1, mod_hz, mod_depth)`.
    SciFi {
        f0: f32,
        f1: f32,
        mod_hz: f32,
        mod_depth: f32,
    },
    /// Retro square/triangle melody or cartoon bend `(notes_hz, wave_sq, vibrato_hz)`.
    Arcade {
        notes: &'static [f32],
        square: bool,
        vibrato_hz: f32,
    },
    /// Dedicated foley & utility signals.
    Signal(SignalKind),
}

#[derive(Clone, Copy, Debug)]
enum SignalKind {
    Shutter,
    Polaroid,
    Projector,
    Censor1k,
    Countdown,
    GoBeep,
    HeartbeatSlow,
    HeartbeatFast,
    ClockTick,
    Stopwatch,
    PhoneBuzz,
    Doorbell,
    SirenChirp,
    Applause,
}

/// Metadata for one built-in sound effect in the SFX catalogue.
#[derive(Clone, Copy, Debug)]
pub struct SfxSpec {
    /// Stable identifier (e.g. `"vine-boom"`, `"whoosh-fast"`).
    pub id: &'static str,
    /// Display title shown on the SFX card.
    pub name: &'static str,
    /// Shelf category (`1..=6`).
    pub category: SfxCategory,
    /// Duration in seconds.
    pub duration: f32,
    /// Internal DSP recipe.
    recipe: Recipe,
}

/// All 96 built-in CapCut-style Studio Sound Effects in shelf order.
pub const BUILTIN_SFX: [SfxSpec; 96] = [
    // ── 1. Whoosh & Transitions (18) ──
    SfxSpec { id: "whoosh-fast", name: "Fast Whoosh", category: SfxCategory::Whoosh, duration: 0.34, recipe: Recipe::Whoosh { f0: 280.0, f1: 3200.0, q: 2.2, pan0: -0.7, pan1: 0.7, skew: 0.55, mod_hz: 0.0, sub_hz: 70.0 } },
    SfxSpec { id: "whoosh-deep", name: "Deep Cinema Whoosh", category: SfxCategory::Whoosh, duration: 0.68, recipe: Recipe::Whoosh { f0: 110.0, f1: 1100.0, q: 1.8, pan0: -0.8, pan1: 0.8, skew: 0.5, mod_hz: 0.0, sub_hz: 52.0 } },
    SfxSpec { id: "whip-pan", name: "Whip Pan Swish", category: SfxCategory::Whoosh, duration: 0.24, recipe: Recipe::Whoosh { f0: 500.0, f1: 5200.0, q: 2.8, pan0: -0.9, pan1: 0.9, skew: 0.42, mod_hz: 0.0, sub_hz: 95.0 } },
    SfxSpec { id: "airy-swipe", name: "Airy Swipe", category: SfxCategory::Whoosh, duration: 0.42, recipe: Recipe::Whoosh { f0: 700.0, f1: 4400.0, q: 1.5, pan0: 0.6, pan1: -0.6, skew: 0.5, mod_hz: 0.0, sub_hz: 0.0 } },
    SfxSpec { id: "soft-breeze", name: "Soft Breeze Pass", category: SfxCategory::Whoosh, duration: 0.85, recipe: Recipe::Whoosh { f0: 240.0, f1: 1600.0, q: 1.3, pan0: -0.5, pan1: 0.5, skew: 0.5, mod_hz: 0.0, sub_hz: 0.0 } },
    SfxSpec { id: "double-swish", name: "Double Swish", category: SfxCategory::Whoosh, duration: 0.48, recipe: Recipe::Whoosh { f0: 420.0, f1: 3800.0, q: 2.4, pan0: -0.8, pan1: 0.8, skew: 0.5, mod_hz: 4.2, sub_hz: 65.0 } },
    SfxSpec { id: "cinema-swoosh", name: "Trailer Swoosh", category: SfxCategory::Whoosh, duration: 0.76, recipe: Recipe::Whoosh { f0: 140.0, f1: 2200.0, q: 2.1, pan0: 0.85, pan1: -0.85, skew: 0.58, mod_hz: 0.0, sub_hz: 48.0 } },
    SfxSpec { id: "wind-rush", name: "Heavy Wind Rush", category: SfxCategory::Whoosh, duration: 1.10, recipe: Recipe::Whoosh { f0: 160.0, f1: 1400.0, q: 2.6, pan0: -0.6, pan1: 0.6, skew: 0.5, mod_hz: 7.0, sub_hz: 45.0 } },
    SfxSpec { id: "fire-whoosh", name: "Fire Torch Whoosh", category: SfxCategory::Whoosh, duration: 0.72, recipe: Recipe::Whoosh { f0: 130.0, f1: 1850.0, q: 1.6, pan0: -0.4, pan1: 0.4, skew: 0.40, mod_hz: 23.0, sub_hz: 58.0 } },
    SfxSpec { id: "glitch-whoosh", name: "Glitch Stutter Whoosh", category: SfxCategory::Whoosh, duration: 0.46, recipe: Recipe::Whoosh { f0: 360.0, f1: 4800.0, q: 3.2, pan0: -0.9, pan1: 0.9, skew: 0.5, mod_hz: 32.0, sub_hz: 80.0 } },
    SfxSpec { id: "bass-whoosh", name: "Sub Bass Whoosh", category: SfxCategory::Whoosh, duration: 0.58, recipe: Recipe::Whoosh { f0: 85.0, f1: 780.0, q: 1.9, pan0: -0.3, pan1: 0.3, skew: 0.48, mod_hz: 0.0, sub_hz: 40.0 } },
    SfxSpec { id: "high-zip", name: "High Velocity Zip", category: SfxCategory::Whoosh, duration: 0.20, recipe: Recipe::Whoosh { f0: 1100.0, f1: 7200.0, q: 3.5, pan0: -0.85, pan1: 0.85, skew: 0.62, mod_hz: 0.0, sub_hz: 0.0 } },
    SfxSpec { id: "reverse-suck", name: "Reverse Suction", category: SfxCategory::Whoosh, duration: 0.62, recipe: Recipe::Whoosh { f0: 2900.0, f1: 220.0, q: 2.5, pan0: 0.5, pan1: 0.0, skew: 0.82, mod_hz: 0.0, sub_hz: 60.0 } },
    SfxSpec { id: "blade-slash", name: "Katana Blade Slash", category: SfxCategory::Whoosh, duration: 0.28, recipe: Recipe::Whoosh { f0: 1400.0, f1: 6800.0, q: 4.5, pan0: -0.7, pan1: 0.7, skew: 0.32, mod_hz: 0.0, sub_hz: 120.0 } },
    SfxSpec { id: "paper-flip", name: "Paper Page Flip", category: SfxCategory::Whoosh, duration: 0.22, recipe: Recipe::Whoosh { f0: 1200.0, f1: 4800.0, q: 1.4, pan0: 0.3, pan1: -0.3, skew: 0.35, mod_hz: 0.0, sub_hz: 0.0 } },
    SfxSpec { id: "curtain-slide", name: "Smooth Curtain Slide", category: SfxCategory::Whoosh, duration: 0.52, recipe: Recipe::Whoosh { f0: 550.0, f1: 2600.0, q: 1.5, pan0: -0.75, pan1: 0.75, skew: 0.5, mod_hz: 0.0, sub_hz: 0.0 } },
    SfxSpec { id: "micro-swish", name: "Micro Text Swish", category: SfxCategory::Whoosh, duration: 0.16, recipe: Recipe::Whoosh { f0: 900.0, f1: 5400.0, q: 2.3, pan0: -0.4, pan1: 0.4, skew: 0.45, mod_hz: 0.0, sub_hz: 0.0 } },
    SfxSpec { id: "mega-transition", name: "Mega Transition Sweep", category: SfxCategory::Whoosh, duration: 0.92, recipe: Recipe::Whoosh { f0: 95.0, f1: 3400.0, q: 2.2, pan0: -0.95, pan1: 0.95, skew: 0.56, mod_hz: 0.0, sub_hz: 44.0 } },

    // ── 2. Pop, Ding & UI (18) ──
    SfxSpec { id: "bubble-pop", name: "Bubble Pop", category: SfxCategory::PopUi, duration: 0.14, recipe: Recipe::Pop { f0: 290.0, f1: 960.0, harm: 0.15, click: 0.1 } },
    SfxSpec { id: "crisp-pop", name: "Crisp Sticker Pop", category: SfxCategory::PopUi, duration: 0.11, recipe: Recipe::Pop { f0: 420.0, f1: 1280.0, harm: 0.25, click: 0.25 } },
    SfxSpec { id: "pluck-pop", name: "Woody Pluck Pop", category: SfxCategory::PopUi, duration: 0.16, recipe: Recipe::Pop { f0: 540.0, f1: 240.0, harm: 0.45, click: 0.35 } },
    SfxSpec { id: "glass-ding", name: "Crystal Glass Ding", category: SfxCategory::PopUi, duration: 0.85, recipe: Recipe::Chime { notes: &[1567.98], fm_ratio: 2.756, fm_index: 1.4 } },
    SfxSpec { id: "bright-bell", name: "Bright Idea Bell", category: SfxCategory::PopUi, duration: 0.95, recipe: Recipe::Chime { notes: &[2093.0], fm_ratio: 3.0, fm_index: 1.8 } },
    SfxSpec { id: "subscribe-chime", name: "Subscribe Bell", category: SfxCategory::PopUi, duration: 0.78, recipe: Recipe::Chime { notes: &[1046.5, 1567.98], fm_ratio: 2.41, fm_index: 1.6 } },
    SfxSpec { id: "cash-register", name: "Cash Register Cha-Ching", category: SfxCategory::PopUi, duration: 0.82, recipe: Recipe::Chime { notes: &[1318.5, 2637.0], fm_ratio: 3.42, fm_index: 2.5 } },
    SfxSpec { id: "notify-ping", name: "Notification Ping", category: SfxCategory::PopUi, duration: 0.45, recipe: Recipe::Chime { notes: &[880.0, 1318.5], fm_ratio: 2.0, fm_index: 0.8 } },
    SfxSpec { id: "success-chime", name: "Success Sparkle", category: SfxCategory::PopUi, duration: 0.72, recipe: Recipe::Chime { notes: &[523.25, 659.25, 783.99, 1046.5], fm_ratio: 2.0, fm_index: 0.7 } },
    SfxSpec { id: "message-blip", name: "Chat Message Blip", category: SfxCategory::PopUi, duration: 0.22, recipe: Recipe::Chime { notes: &[659.25, 987.77], fm_ratio: 1.5, fm_index: 0.5 } },
    SfxSpec { id: "toggle-switch", name: "UI Toggle Switch", category: SfxCategory::PopUi, duration: 0.12, recipe: Recipe::Clicks { offsets_ms: &[4], tone_hz: 1450.0, noise_mix: 0.35 } },
    SfxSpec { id: "soft-tap", name: "Soft Mobile Tap", category: SfxCategory::PopUi, duration: 0.10, recipe: Recipe::Pop { f0: 360.0, f1: 180.0, harm: 0.1, click: 0.15 } },
    SfxSpec { id: "mouse-click", name: "Mouse Single Click", category: SfxCategory::PopUi, duration: 0.12, recipe: Recipe::Clicks { offsets_ms: &[5, 42], tone_hz: 2400.0, noise_mix: 0.65 } },
    SfxSpec { id: "double-click", name: "Mouse Double Click", category: SfxCategory::PopUi, duration: 0.26, recipe: Recipe::Clicks { offsets_ms: &[5, 38, 125, 158], tone_hz: 2450.0, noise_mix: 0.65 } },
    SfxSpec { id: "mech-key", name: "Mechanical Key Press", category: SfxCategory::PopUi, duration: 0.14, recipe: Recipe::Clicks { offsets_ms: &[4, 28], tone_hz: 1850.0, noise_mix: 0.75 } },
    SfxSpec { id: "typewriter-key", name: "Vintage Typewriter Clack", category: SfxCategory::PopUi, duration: 0.15, recipe: Recipe::Clicks { offsets_ms: &[3, 19], tone_hz: 1320.0, noise_mix: 0.88 } },
    SfxSpec { id: "keyboard-burst", name: "Fast Typing Burst", category: SfxCategory::PopUi, duration: 0.75, recipe: Recipe::Clicks { offsets_ms: &[8, 86, 154, 238, 312, 398, 472, 560, 645], tone_hz: 1920.0, noise_mix: 0.78 } },
    SfxSpec { id: "swipe-tick", name: "Wheel Picker Tick", category: SfxCategory::PopUi, duration: 0.08, recipe: Recipe::Clicks { offsets_ms: &[3], tone_hz: 3100.0, noise_mix: 0.40 } },

    // ── 3. Impacts, Boom & Risers (16) ──
    SfxSpec { id: "vine-boom", name: "Vine Meme Boom", category: SfxCategory::Impacts, duration: 1.15, recipe: Recipe::Boom { f0: 148.0, f1: 38.0, drive: 3.4, punch: 0.45, echo: true } },
    SfxSpec { id: "sub-drop-808", name: "808 Sub Bass Drop", category: SfxCategory::Impacts, duration: 1.35, recipe: Recipe::Boom { f0: 115.0, f1: 31.0, drive: 2.1, punch: 0.18, echo: false } },
    SfxSpec { id: "cinema-braam", name: "Cinema Horn Braam", category: SfxCategory::Impacts, duration: 1.45, recipe: Recipe::Boom { f0: 82.4, f1: 55.0, drive: 4.8, punch: 0.35, echo: true } },
    SfxSpec { id: "trailer-impact", name: "Epic Trailer Impact", category: SfxCategory::Impacts, duration: 1.30, recipe: Recipe::Boom { f0: 190.0, f1: 40.0, drive: 3.8, punch: 0.75, echo: true } },
    SfxSpec { id: "deep-thud", name: "Deep Cinematic Thud", category: SfxCategory::Impacts, duration: 0.65, recipe: Recipe::Boom { f0: 105.0, f1: 36.0, drive: 1.6, punch: 0.25, echo: false } },
    SfxSpec { id: "punch-hit", name: "Action Punch Hit", category: SfxCategory::Impacts, duration: 0.28, recipe: Recipe::Boom { f0: 260.0, f1: 58.0, drive: 2.8, punch: 0.85, echo: false } },
    SfxSpec { id: "slap-hit", name: "Comic Slap Snap", category: SfxCategory::Impacts, duration: 0.22, recipe: Recipe::Boom { f0: 420.0, f1: 95.0, drive: 2.5, punch: 0.95, echo: false } },
    SfxSpec { id: "shatter-crunch", name: "Crispy Impact Crunch", category: SfxCategory::Impacts, duration: 0.55, recipe: Recipe::Glitch { seed: 9911, slices: 18, base_hz: 1800.0, crush: 0.85 } },
    SfxSpec { id: "thunder-rumble", name: "Distant Thunder", category: SfxCategory::Impacts, duration: 1.60, recipe: Recipe::Whoosh { f0: 180.0, f1: 65.0, q: 1.2, pan0: -0.3, pan1: 0.3, skew: 0.22, mod_hz: 14.0, sub_hz: 38.0 } },
    SfxSpec { id: "riser-short", name: "Quick Riser (0.8s)", category: SfxCategory::Impacts, duration: 0.80, recipe: Recipe::Riser { upward: true, f0: 220.0, f1: 4800.0, tone0: 180.0, tone1: 920.0 } },
    SfxSpec { id: "riser-tension", name: "Tension Riser (1.6s)", category: SfxCategory::Impacts, duration: 1.60, recipe: Recipe::Riser { upward: true, f0: 140.0, f1: 5600.0, tone0: 130.0, tone1: 1040.0 } },
    SfxSpec { id: "riser-epic", name: "Epic Beat Riser (2.2s)", category: SfxCategory::Impacts, duration: 2.20, recipe: Recipe::Riser { upward: true, f0: 110.0, f1: 6800.0, tone0: 110.0, tone1: 1320.0 } },
    SfxSpec { id: "noise-sweep-up", name: "White Noise Build", category: SfxCategory::Impacts, duration: 1.20, recipe: Recipe::Riser { upward: true, f0: 300.0, f1: 7500.0, tone0: 0.0, tone1: 0.0 } },
    SfxSpec { id: "downlifter", name: "EDM Downlifter Fall", category: SfxCategory::Impacts, duration: 1.35, recipe: Recipe::Riser { upward: false, f0: 5200.0, f1: 140.0, tone0: 780.0, tone1: 65.0 } },
    SfxSpec { id: "tape-stop", name: "Vinyl Tape Stop", category: SfxCategory::Impacts, duration: 0.58, recipe: Recipe::SciFi { f0: 660.0, f1: 32.0, mod_hz: 12.0, mod_depth: 0.15 } },
    SfxSpec { id: "record-scratch", name: "DJ Record Scratch", category: SfxCategory::Impacts, duration: 0.38, recipe: Recipe::SciFi { f0: 320.0, f1: 1650.0, mod_hz: 28.0, mod_depth: 0.65 } },

    // ── 4. Glitch, Cyber & Sci-Fi (16) ──
    SfxSpec { id: "digital-glitch", name: "Digital Glitch Tear", category: SfxCategory::GlitchSciFi, duration: 0.32, recipe: Recipe::Glitch { seed: 1031, slices: 14, base_hz: 940.0, crush: 0.6 } },
    SfxSpec { id: "data-burst", name: "HUD Data Readout", category: SfxCategory::GlitchSciFi, duration: 0.46, recipe: Recipe::Glitch { seed: 2053, slices: 22, base_hz: 2100.0, crush: 0.3 } },
    SfxSpec { id: "cyber-stutter", name: "Cyber Frame Stutter", category: SfxCategory::GlitchSciFi, duration: 0.36, recipe: Recipe::Glitch { seed: 3307, slices: 12, base_hz: 480.0, crush: 0.75 } },
    SfxSpec { id: "hologram-hum", name: "Hologram Boot", category: SfxCategory::GlitchSciFi, duration: 0.68, recipe: Recipe::SciFi { f0: 240.0, f1: 720.0, mod_hz: 45.0, mod_depth: 0.45 } },
    SfxSpec { id: "laser-zap", name: "Retro Laser Zap", category: SfxCategory::GlitchSciFi, duration: 0.24, recipe: Recipe::SciFi { f0: 2400.0, f1: 160.0, mod_hz: 18.0, mod_depth: 0.12 } },
    SfxSpec { id: "plasma-shot", name: "Heavy Plasma Cannon", category: SfxCategory::GlitchSciFi, duration: 0.42, recipe: Recipe::SciFi { f0: 1450.0, f1: 68.0, mod_hz: 55.0, mod_depth: 0.5 } },
    SfxSpec { id: "scifi-scanner", name: "Biometric Scanner", category: SfxCategory::GlitchSciFi, duration: 0.60, recipe: Recipe::SciFi { f0: 880.0, f1: 1760.0, mod_hz: 24.0, mod_depth: 0.35 } },
    SfxSpec { id: "power-up", name: "Reactor Power Up", category: SfxCategory::GlitchSciFi, duration: 0.75, recipe: Recipe::SciFi { f0: 120.0, f1: 1180.0, mod_hz: 16.0, mod_depth: 0.25 } },
    SfxSpec { id: "power-down", name: "System Shutdown", category: SfxCategory::GlitchSciFi, duration: 0.80, recipe: Recipe::SciFi { f0: 980.0, f1: 55.0, mod_hz: 14.0, mod_depth: 0.22 } },
    SfxSpec { id: "teleport-warp", name: "Teleport Shimmer", category: SfxCategory::GlitchSciFi, duration: 0.65, recipe: Recipe::SciFi { f0: 440.0, f1: 2640.0, mod_hz: 36.0, mod_depth: 0.55 } },
    SfxSpec { id: "static-zap", name: "TV Static Zap", category: SfxCategory::GlitchSciFi, duration: 0.20, recipe: Recipe::Glitch { seed: 7717, slices: 16, base_hz: 3200.0, crush: 0.95 } },
    SfxSpec { id: "modem-bit", name: "Cyber Modem Handshake", category: SfxCategory::GlitchSciFi, duration: 0.54, recipe: Recipe::Glitch { seed: 8821, slices: 26, base_hz: 1650.0, crush: 0.4 } },
    SfxSpec { id: "matrix-blip", name: "Terminal Code Blip", category: SfxCategory::GlitchSciFi, duration: 0.14, recipe: Recipe::Chime { notes: &[1480.0], fm_ratio: 1.5, fm_index: 0.4 } },
    SfxSpec { id: "neon-flicker", name: "Neon Tube Buzz", category: SfxCategory::GlitchSciFi, duration: 0.50, recipe: Recipe::Glitch { seed: 4409, slices: 10, base_hz: 120.0, crush: 0.8 } },
    SfxSpec { id: "time-freeze", name: "Time Freeze Warp", category: SfxCategory::GlitchSciFi, duration: 0.70, recipe: Recipe::SciFi { f0: 1320.0, f1: 90.0, mod_hz: 9.0, mod_depth: 0.35 } },
    SfxSpec { id: "vhs-snap", name: "VHS Tape Insert", category: SfxCategory::GlitchSciFi, duration: 0.30, recipe: Recipe::Clicks { offsets_ms: &[8, 64, 145], tone_hz: 620.0, noise_mix: 0.85 } },

    // ── 5. Retro, Cartoon & Game (14) ──
    SfxSpec { id: "retro-coin", name: "8-Bit Gold Coin", category: SfxCategory::RetroCartoon, duration: 0.42, recipe: Recipe::Arcade { notes: &[987.77, 1318.51], square: true, vibrato_hz: 0.0 } },
    SfxSpec { id: "one-up", name: "1-Up Extra Life", category: SfxCategory::RetroCartoon, duration: 0.66, recipe: Recipe::Arcade { notes: &[659.25, 783.99, 1318.51, 1046.50, 1174.66, 1567.98], square: true, vibrato_hz: 0.0 } },
    SfxSpec { id: "jump-boing", name: "Cartoon Jump Boing", category: SfxCategory::RetroCartoon, duration: 0.38, recipe: Recipe::SciFi { f0: 185.0, f1: 680.0, mod_hz: 22.0, mod_depth: 0.30 } },
    SfxSpec { id: "spring-bounce", name: "Wobbly Spring Bounce", category: SfxCategory::RetroCartoon, duration: 0.52, recipe: Recipe::SciFi { f0: 210.0, f1: 420.0, mod_hz: 30.0, mod_depth: 0.55 } },
    SfxSpec { id: "whistle-up", name: "Slide Whistle Up", category: SfxCategory::RetroCartoon, duration: 0.55, recipe: Recipe::Pop { f0: 440.0, f1: 1760.0, harm: 0.08, click: 0.0 } },
    SfxSpec { id: "whistle-down", name: "Slide Whistle Fall", category: SfxCategory::RetroCartoon, duration: 0.65, recipe: Recipe::Pop { f0: 1720.0, f1: 380.0, harm: 0.08, click: 0.0 } },
    SfxSpec { id: "sad-trombone", name: "Sad Fail Wah-Wah", category: SfxCategory::RetroCartoon, duration: 1.35, recipe: Recipe::Arcade { notes: &[293.66, 277.18, 261.63, 246.94], square: false, vibrato_hz: 6.5 } },
    SfxSpec { id: "victory-fanfare", name: "Victory Fanfare", category: SfxCategory::RetroCartoon, duration: 0.90, recipe: Recipe::Arcade { notes: &[523.25, 523.25, 523.25, 659.25, 783.99, 1046.50], square: true, vibrato_hz: 0.0 } },
    SfxSpec { id: "game-over", name: "Retro Game Over", category: SfxCategory::RetroCartoon, duration: 0.95, recipe: Recipe::Arcade { notes: &[523.25, 392.00, 329.63, 261.63], square: true, vibrato_hz: 4.5 } },
    SfxSpec { id: "error-buzz", name: "UI Error Double Buzz", category: SfxCategory::RetroCartoon, duration: 0.34, recipe: Recipe::Arcade { notes: &[164.81, 146.83], square: true, vibrato_hz: 0.0 } },
    SfxSpec { id: "wrong-buzzer", name: "Quiz Wrong Buzzer", category: SfxCategory::RetroCartoon, duration: 0.58, recipe: Recipe::Arcade { notes: &[130.81], square: true, vibrato_hz: 28.0 } },
    SfxSpec { id: "correct-ding", name: "Quiz Correct Ding", category: SfxCategory::RetroCartoon, duration: 0.62, recipe: Recipe::Chime { notes: &[1046.50, 1318.51], fm_ratio: 2.0, fm_index: 1.1 } },
    SfxSpec { id: "magic-wand", name: "Magic Fairy Sparkle", category: SfxCategory::RetroCartoon, duration: 0.85, recipe: Recipe::Chime { notes: &[1174.66, 1396.91, 1760.0, 2093.0, 2637.0, 3135.96], fm_ratio: 2.5, fm_index: 1.2 } },
    SfxSpec { id: "level-complete", name: "Level Up Badge", category: SfxCategory::RetroCartoon, duration: 0.72, recipe: Recipe::Arcade { notes: &[440.0, 554.37, 659.25, 880.0], square: false, vibrato_hz: 0.0 } },

    // ── 6. Foley, Camera & Signals (14) ──
    SfxSpec { id: "dslr-shutter", name: "DSLR Camera Shutter", category: SfxCategory::FoleySignals, duration: 0.22, recipe: Recipe::Signal(SignalKind::Shutter) },
    SfxSpec { id: "polaroid-snap", name: "Polaroid Flash Snap", category: SfxCategory::FoleySignals, duration: 0.38, recipe: Recipe::Signal(SignalKind::Polaroid) },
    SfxSpec { id: "film-projector", name: "8mm Film Projector", category: SfxCategory::FoleySignals, duration: 1.00, recipe: Recipe::Signal(SignalKind::Projector) },
    SfxSpec { id: "censor-beep", name: "Broadcast Censor 1kHz", category: SfxCategory::FoleySignals, duration: 0.45, recipe: Recipe::Signal(SignalKind::Censor1k) },
    SfxSpec { id: "countdown-beep", name: "Countdown Beep", category: SfxCategory::FoleySignals, duration: 0.25, recipe: Recipe::Signal(SignalKind::Countdown) },
    SfxSpec { id: "go-beep", name: "Start Race High Beep", category: SfxCategory::FoleySignals, duration: 0.50, recipe: Recipe::Signal(SignalKind::GoBeep) },
    SfxSpec { id: "heartbeat-slow", name: "Suspense Heartbeat", category: SfxCategory::FoleySignals, duration: 0.90, recipe: Recipe::Signal(SignalKind::HeartbeatSlow) },
    SfxSpec { id: "heartbeat-fast", name: "Panic Double Heartbeat", category: SfxCategory::FoleySignals, duration: 0.95, recipe: Recipe::Signal(SignalKind::HeartbeatFast) },
    SfxSpec { id: "clock-tick", name: "Clock Tick-Tock", category: SfxCategory::FoleySignals, duration: 1.00, recipe: Recipe::Signal(SignalKind::ClockTick) },
    SfxSpec { id: "stopwatch-fast", name: "Countdown Stopwatch", category: SfxCategory::FoleySignals, duration: 1.00, recipe: Recipe::Signal(SignalKind::Stopwatch) },
    SfxSpec { id: "phone-vibrate", name: "Phone Vibrate Table", category: SfxCategory::FoleySignals, duration: 0.72, recipe: Recipe::Signal(SignalKind::PhoneBuzz) },
    SfxSpec { id: "doorbell", name: "Classic Ding-Dong", category: SfxCategory::FoleySignals, duration: 0.95, recipe: Recipe::Signal(SignalKind::Doorbell) },
    SfxSpec { id: "siren-chirp", name: "Police Cruiser Chirp", category: SfxCategory::FoleySignals, duration: 0.48, recipe: Recipe::Signal(SignalKind::SirenChirp) },
    SfxSpec { id: "applause-burst", name: "Studio Applause Burst", category: SfxCategory::FoleySignals, duration: 1.40, recipe: Recipe::Signal(SignalKind::Applause) },
];

/// Looks up a built-in [`SfxSpec`] by its stable ID.
pub fn find_sfx(id: &str) -> Option<&'static SfxSpec> {
    BUILTIN_SFX.iter().find(|spec| spec.id == id)
}

/// Ensures the 48 kHz stereo `.wav` file for `id` exists inside `<AppDirs.data>/sfx/`
/// and returns its path on disk together with the [`SfxSpec`].
pub fn ensure_sfx_wav(dirs: &AppDirs, id: &str) -> Result<(PathBuf, &'static SfxSpec), String> {
    let spec = find_sfx(id).ok_or_else(|| format!("unknown built-in SFX `{id}`"))?;
    let dir = dirs.data.join("sfx");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let wav_path = dir.join(format!("chillstudio-sfx-{}.wav", spec.id));
    if !wav_path.is_file() {
        let samples = render_sfx_samples(spec);
        write_wav_i16_stereo(&wav_path, SFX_SAMPLE_RATE, &samples)?;
    }
    Ok((wav_path, spec))
}

struct Rng(u32);
impl Rng {
    fn new(seed: u32) -> Self {
        Self(if seed == 0 { 0x9E37_79B9 } else { seed })
    }
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }
}

/// Synthesises interleaved `(L, R)` `f32` PCM samples at [`SFX_SAMPLE_RATE`] for `spec`.
pub fn render_sfx_samples(spec: &SfxSpec) -> Vec<f32> {
    let sr = SFX_SAMPLE_RATE as f32;
    let frames = ((spec.duration.max(0.05) * sr).round() as usize).max(64);
    let mut out = vec![0.0_f32; frames * 2];
    let mut rng = Rng::new(
        spec.id
            .bytes()
            .fold(0x811C_9DC5_u32, |acc, b| (acc ^ u32::from(b)).wrapping_mul(16_777_619)),
    );

    match spec.recipe {
        Recipe::Whoosh {
            f0,
            f1,
            q,
            pan0,
            pan1,
            skew,
            mod_hz,
            sub_hz,
        } => {
            let mut low = 0.0_f32;
            let mut band = 0.0_f32;
            let mut sub_phase = 0.0_f32;
            let damp = (1.0 / q.max(0.6)).clamp(0.08, 1.4);
            for i in 0..frames {
                let u = i as f32 / (frames.saturating_sub(1).max(1) as f32);
                let shaped = u.powf(skew.clamp(0.15, 2.5));
                let env = (PI * shaped).sin().powi(2);
                let cutoff = (f0 * (f1 / f0.max(20.0)).powf(shaped)).clamp(40.0, 16_000.0);
                let f_svf = (2.0 * (PI * cutoff / sr).sin()).clamp(0.002, 0.82);
                let white = rng.next_f32();
                low += f_svf * band;
                let high = white - low - damp * band;
                band += f_svf * high;
                let mut sig = band * 1.4;
                if mod_hz > 0.1 {
                    let t = i as f32 / sr;
                    let gate = 0.55 + 0.45 * (TAU * mod_hz * t).sin();
                    sig *= gate;
                }
                if sub_hz > 10.0 {
                    sub_phase += TAU * (sub_hz * (0.8 + 0.5 * env)) / sr;
                    sig += sub_phase.sin() * 0.42 * env;
                }
                let pan = pan0 + (pan1 - pan0) * u;
                let (lg, rg) = stereo_gains(pan);
                out[i * 2] = sig * env * lg;
                out[i * 2 + 1] = sig * env * rg;
            }
        }
        Recipe::Pop {
            f0,
            f1,
            harm,
            click,
        } => {
            let mut phase = 0.0_f32;
            for i in 0..frames {
                let u = i as f32 / (frames.saturating_sub(1).max(1) as f32);
                let freq = f0 + (f1 - f0) * u.powf(0.65);
                phase += TAU * freq / sr;
                let env = (1.0 - u).powf(2.2) * (u * 28.0).min(1.0);
                let transient = if i < 96 {
                    rng.next_f32() * click * (1.0 - i as f32 / 96.0)
                } else {
                    0.0
                };
                let s = (phase.sin() + (phase * 2.0).sin() * harm) * env + transient;
                out[i * 2] = s;
                out[i * 2 + 1] = s;
            }
        }
        Recipe::Chime {
            notes,
            fm_ratio,
            fm_index,
        } => {
            let n = notes.len().max(1);
            let step_frames = (frames / (n + 2).max(2)).max(1);
            for (idx, &note_hz) in notes.iter().enumerate() {
                let start = idx * step_frames;
                let mut c_phase = 0.0_f32;
                let mut m_phase = 0.0_f32;
                for i in start..frames {
                    let local_u = (i - start) as f32 / ((frames - start).max(1) as f32);
                    let env = (-local_u * 5.2).exp() * ((i - start) as f32 / 32.0).min(1.0);
                    let mod_env = (-local_u * 11.0).exp();
                    m_phase += TAU * (note_hz * fm_ratio) / sr;
                    c_phase += TAU * note_hz / sr;
                    let sig = (c_phase + m_phase.sin() * fm_index * mod_env).sin() * env;
                    let pan = if n > 1 {
                        (idx as f32 / (n - 1) as f32) * 0.5 - 0.25
                    } else {
                        0.0
                    };
                    let (lg, rg) = stereo_gains(pan);
                    out[i * 2] += sig * lg;
                    out[i * 2 + 1] += sig * rg;
                }
            }
        }
        Recipe::Clicks {
            offsets_ms,
            tone_hz,
            noise_mix,
        } => {
            for (k, &ms) in offsets_ms.iter().enumerate() {
                let start = ((f32::from(ms) * 0.001) * sr) as usize;
                let burst_len = (0.018 * sr) as usize;
                let mut phase = 0.0_f32;
                let pitch = tone_hz * (1.0 + ((k % 3) as f32 - 1.0) * 0.06);
                for j in 0..burst_len {
                    let idx = start + j;
                    if idx >= frames {
                        break;
                    }
                    let u = j as f32 / burst_len as f32;
                    let env = (-u * 14.0).exp();
                    phase += TAU * pitch / sr;
                    let sig = (phase.sin() * (1.0 - noise_mix) + rng.next_f32() * noise_mix) * env;
                    out[idx * 2] += sig;
                    out[idx * 2 + 1] += sig;
                }
            }
        }
        Recipe::Boom {
            f0,
            f1,
            drive,
            punch,
            echo,
        } => {
            let mut phase = 0.0_f32;
            let mut lp_noise = 0.0_f32;
            for i in 0..frames {
                let u = i as f32 / (frames.saturating_sub(1).max(1) as f32);
                let freq = f1 + (f0 - f1) * (-u * 7.5).exp();
                phase += TAU * freq / sr;
                let env = (-u * 3.1).exp() * (i as f32 / 48.0).min(1.0);
                let raw_noise = rng.next_f32();
                lp_noise += 0.14 * (raw_noise - lp_noise);
                let hit = lp_noise * punch * (-u * 22.0).exp();
                let body = phase.sin() + 0.35 * (phase * 2.0).sin() + 0.15 * (phase * 3.0).sin();
                let s = ((body * env + hit) * drive).tanh();
                out[i * 2] = s;
                out[i * 2 + 1] = s;
            }
            if echo {
                let delay = (0.095 * sr) as usize;
                for i in delay..frames {
                    out[i * 2] += out[(i - delay) * 2] * 0.28;
                    out[i * 2 + 1] += out[(i - delay) * 2 + 1] * 0.24;
                }
            }
        }
        Recipe::Riser {
            upward,
            f0,
            f1,
            tone0,
            tone1,
        } => {
            let mut low = 0.0_f32;
            let mut band = 0.0_f32;
            let mut t_phase = 0.0_f32;
            for i in 0..frames {
                let u = i as f32 / (frames.saturating_sub(1).max(1) as f32);
                let curve = if upward { u.powf(2.1) } else { 1.0 - (1.0 - u).powf(2.1) };
                let env = if upward {
                    u.powf(1.6) * ((1.0 - u) * 28.0).min(1.0)
                } else {
                    (1.0 - u).powf(1.5) * (u * 40.0).min(1.0)
                };
                let cutoff = (f0 * (f1 / f0.max(20.0)).powf(curve)).clamp(50.0, 15_000.0);
                let f_svf = (2.0 * (PI * cutoff / sr).sin()).clamp(0.002, 0.80);
                let white = rng.next_f32();
                low += f_svf * band;
                let high = white - low - 0.35 * band;
                band += f_svf * high;
                let mut sig = band * 0.9;
                if tone0 > 10.0 && tone1 > 10.0 {
                    let tf = tone0 * (tone1 / tone0).powf(curve);
                    t_phase += TAU * tf / sr;
                    sig += (t_phase.sin() + 0.4 * (t_phase * 2.0).sin()) * 0.45;
                }
                let pan = ((TAU * 2.5 * u).sin()) * 0.45;
                let (lg, rg) = stereo_gains(pan);
                out[i * 2] = sig * env * lg;
                out[i * 2 + 1] = sig * env * rg;
            }
        }
        Recipe::Glitch {
            seed,
            slices,
            base_hz,
            crush,
        } => {
            let mut grng = Rng::new(seed);
            let slice_len = (frames / slices.max(1)).max(1);
            let mut phase = 0.0_f32;
            let mut cur_freq = base_hz;
            let mut cur_gate = 1.0_f32;
            let mut cur_pan = 0.0_f32;
            for i in 0..frames {
                if i.is_multiple_of(slice_len) {
                    let r = (grng.next_f32() + 1.0) * 0.5;
                    cur_freq = base_hz * (0.35 + r * 2.4);
                    cur_gate = if grng.next_f32() > -0.45 { 1.0 } else { 0.08 };
                    cur_pan = grng.next_f32() * 0.75;
                }
                phase += TAU * cur_freq / sr;
                let tone = if phase.sin() >= 0.0 { 0.7 } else { -0.7 };
                let raw = tone * (1.0 - crush * 0.65) + grng.next_f32() * (crush * 0.85);
                let steps = (16.0 - crush * 12.0).max(2.0);
                let quant = (raw * steps).round() / steps;
                let (lg, rg) = stereo_gains(cur_pan);
                out[i * 2] = quant * cur_gate * lg;
                out[i * 2 + 1] = quant * cur_gate * rg;
            }
        }
        Recipe::SciFi {
            f0,
            f1,
            mod_hz,
            mod_depth,
        } => {
            let mut phase = 0.0_f32;
            let mut m_phase = 0.0_f32;
            for i in 0..frames {
                let u = i as f32 / (frames.saturating_sub(1).max(1) as f32);
                let base = f0 * (f1 / f0.max(20.0)).powf(u);
                m_phase += TAU * mod_hz / sr;
                let freq = base * (1.0 + m_phase.sin() * mod_depth);
                phase += TAU * freq.clamp(20.0, 18_000.0) / sr;
                let env = (1.0 - u * 0.65) * (u * 30.0).min(1.0) * ((1.0 - u) * 20.0).min(1.0);
                let s = (phase.sin() + 0.3 * (phase * 2.0).sin()) * env;
                let (lg, rg) = stereo_gains((m_phase * 0.5).sin() * 0.45);
                out[i * 2] = s * lg;
                out[i * 2 + 1] = s * rg;
            }
        }
        Recipe::Arcade {
            notes,
            square,
            vibrato_hz,
        } => {
            let n = notes.len().max(1);
            let seg = (frames / n).max(1);
            let mut phase = 0.0_f32;
            let mut v_phase = 0.0_f32;
            for i in 0..frames {
                let idx = (i / seg).min(n - 1);
                let local_u = (i % seg) as f32 / seg as f32;
                v_phase += TAU * vibrato_hz / sr;
                let vib = if vibrato_hz > 0.1 {
                    1.0 + 0.035 * v_phase.sin()
                } else {
                    1.0
                };
                phase += TAU * (notes[idx] * vib) / sr;
                let osc = if square {
                    if phase.sin() >= 0.0 { 0.65 } else { -0.65 }
                } else {
                    phase.sin() * 0.65 + (phase * 2.0).sin() * 0.25 + (phase * 3.0).sin() * 0.12
                };
                let env = if idx + 1 == n {
                    (1.0 - local_u).powf(1.4)
                } else {
                    (1.0 - local_u * 0.25) * ((1.0 - local_u) * 18.0).min(1.0)
                };
                out[i * 2] = osc * env;
                out[i * 2 + 1] = osc * env;
            }
        }
        Recipe::Signal(kind) => render_signal(kind, &mut out, frames, sr, &mut rng),
    }

    // 4 ms anti-click micro-fade at both ends + peak normalisation to 0.84 (-1.5 dBFS).
    let fade = ((0.004 * sr) as usize).min(frames / 4).max(1);
    for i in 0..fade {
        let g = i as f32 / fade as f32;
        out[i * 2] *= g;
        out[i * 2 + 1] *= g;
        let tail = frames - 1 - i;
        out[tail * 2] *= g;
        out[tail * 2 + 1] *= g;
    }
    let peak = out
        .iter()
        .fold(0.0_f32, |acc, &s| acc.max(s.abs()));
    if peak > 1e-5 {
        let gain = 0.84 / peak;
        for sample in &mut out {
            *sample = (*sample * gain).clamp(-0.98, 0.98);
        }
    }
    out
}

fn render_signal(kind: SignalKind, out: &mut [f32], frames: usize, sr: f32, rng: &mut Rng) {
    match kind {
        SignalKind::Shutter => {
            for &ms in &[4_u32, 58_u32] {
                let s0 = ((ms as f32 * 0.001) * sr) as usize;
                let len = (0.024 * sr) as usize;
                for j in 0..len {
                    if s0 + j < frames {
                        let env = (-(j as f32 / len as f32) * 11.0).exp();
                        let v = (rng.next_f32() * 0.75 + ((j as f32 * 0.35).sin()) * 0.25) * env;
                        out[(s0 + j) * 2] += v;
                        out[(s0 + j) * 2 + 1] += v;
                    }
                }
            }
        }
        SignalKind::Polaroid => {
            render_signal(SignalKind::Shutter, out, frames, sr, rng);
            let s0 = (0.095 * sr) as usize;
            let mut ph = 0.0_f32;
            for i in s0..frames {
                let u = (i - s0) as f32 / (frames - s0).max(1) as f32;
                ph += TAU * (380.0 + 90.0 * u) / sr;
                let v = (ph.sin() * 0.4 + rng.next_f32() * 0.18) * (1.0 - u).powf(0.8) * 0.55;
                out[i * 2] += v;
                out[i * 2 + 1] += v;
            }
        }
        SignalKind::Projector => {
            let period = (sr / 24.0) as usize;
            for i in 0..frames {
                let pos = i % period.max(1);
                let tick = if pos < 160 {
                    rng.next_f32() * (-(pos as f32 / 40.0)).exp()
                } else {
                    0.0
                };
                let hum = (TAU * 115.0 * (i as f32 / sr)).sin() * 0.08;
                out[i * 2] = tick + hum;
                out[i * 2 + 1] = tick + hum;
            }
        }
        SignalKind::Censor1k => {
            for i in 0..frames {
                let v = (TAU * 1000.0 * (i as f32 / sr)).sin();
                out[i * 2] = v;
                out[i * 2 + 1] = v;
            }
        }
        SignalKind::Countdown => {
            for i in 0..frames {
                let u = i as f32 / frames as f32;
                let v = (TAU * 880.0 * (i as f32 / sr)).sin() * (1.0 - u * 0.4);
                out[i * 2] = v;
                out[i * 2 + 1] = v;
            }
        }
        SignalKind::GoBeep => {
            for i in 0..frames {
                let u = i as f32 / frames as f32;
                let v = ((TAU * 1760.0 * (i as f32 / sr)).sin()
                    + 0.25 * (TAU * 3520.0 * (i as f32 / sr)).sin())
                    * (1.0 - u * 0.5);
                out[i * 2] = v;
                out[i * 2 + 1] = v;
            }
        }
        SignalKind::HeartbeatSlow | SignalKind::HeartbeatFast => {
            let pulses: &[(f32, f32)] = if matches!(kind, SignalKind::HeartbeatSlow) {
                &[(0.06, 1.0), (0.28, 0.72)]
            } else {
                &[(0.04, 1.0), (0.19, 0.75), (0.50, 1.0), (0.65, 0.75)]
            };
            for &(t0, amp) in pulses {
                let s0 = (t0 * sr) as usize;
                let len = (0.16 * sr) as usize;
                let mut ph = 0.0_f32;
                for j in 0..len {
                    if s0 + j < frames {
                        let u = j as f32 / len as f32;
                        let f = 45.0 + 55.0 * (-u * 8.0).exp();
                        ph += TAU * f / sr;
                        let v = (ph.sin() * (-u * 6.5).exp() * amp * 1.8).tanh();
                        out[(s0 + j) * 2] += v;
                        out[(s0 + j) * 2 + 1] += v;
                    }
                }
            }
        }
        SignalKind::ClockTick | SignalKind::Stopwatch => {
            let rate = if matches!(kind, SignalKind::ClockTick) { 2 } else { 8 };
            let step = (frames / rate).max(1);
            for k in 0..rate {
                let s0 = k * step;
                let f = if k.is_multiple_of(2) { 2200.0 } else { 1650.0 };
                let len = (0.015 * sr) as usize;
                for j in 0..len {
                    if s0 + j < frames {
                        let u = j as f32 / len as f32;
                        let v = ((TAU * f * (j as f32 / sr)).sin() * 0.65 + rng.next_f32() * 0.35)
                            * (-u * 14.0).exp();
                        out[(s0 + j) * 2] += v;
                        out[(s0 + j) * 2 + 1] += v;
                    }
                }
            }
        }
        SignalKind::PhoneBuzz => {
            for i in 0..frames {
                let t = i as f32 / sr;
                let on = t < 0.28 || (0.40..0.68).contains(&t);
                if on {
                    let v = ((TAU * 152.0 * t).sin() + 0.45 * (TAU * 304.0 * t).sin() + rng.next_f32() * 0.06)
                        .tanh();
                    out[i * 2] = v;
                    out[i * 2 + 1] = v;
                }
            }
        }
        SignalKind::Doorbell => {
            for &(t0, hz) in &[(0.02_f32, 659.25_f32), (0.38_f32, 523.25_f32)] {
                let s0 = (t0 * sr) as usize;
                for i in s0..frames {
                    let u = (i - s0) as f32 / sr;
                    let env = (-u * 3.8).exp();
                    let v = ((TAU * hz * u).sin() + 0.3 * (TAU * hz * 2.0 * u).sin()) * env;
                    out[i * 2] += v;
                    out[i * 2 + 1] += v;
                }
            }
        }
        SignalKind::SirenChirp => {
            let mut ph = 0.0_f32;
            for i in 0..frames {
                let u = i as f32 / frames as f32;
                let f = if u < 0.45 {
                    650.0 + 1100.0 * (u / 0.45)
                } else {
                    700.0 + 1050.0 * ((u - 0.45) / 0.55)
                };
                ph += TAU * f / sr;
                let v = (ph.sin() * 1.4).tanh() * (1.0 - u * 0.35);
                out[i * 2] = v;
                out[i * 2 + 1] = v;
            }
        }
        SignalKind::Applause => {
            let mut bp_l = 0.0_f32;
            let mut bp_r = 0.0_f32;
            for i in 0..frames {
                let u = i as f32 / frames as f32;
                let env = (u * 8.0).min(1.0) * (1.0 - u).powf(0.65);
                let grain_l = ((TAU * 19.0 * (i as f32 / sr)).sin().abs()).powi(3) * 0.6 + 0.4;
                let grain_r = ((TAU * 23.0 * (i as f32 / sr) + 1.1).sin().abs()).powi(3) * 0.6 + 0.4;
                bp_l += 0.28 * (rng.next_f32() - bp_l);
                bp_r += 0.28 * (rng.next_f32() - bp_r);
                out[i * 2] = (rng.next_f32() - bp_l) * grain_l * env;
                out[i * 2 + 1] = (rng.next_f32() - bp_r) * grain_r * env;
            }
        }
    }
}

fn stereo_gains(pan: f32) -> (f32, f32) {
    let p = pan.clamp(-1.0, 1.0);
    let angle = (p + 1.0) * (PI * 0.25);
    (angle.cos(), angle.sin())
}

fn write_wav_i16_stereo(path: &Path, sample_rate: u32, interleaved: &[f32]) -> Result<(), String> {
    let data_bytes = (interleaved.len() * 2) as u32;
    let riff_size = 36_u32.saturating_add(data_bytes);
    let byte_rate = sample_rate * 4;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&riff_size.to_le_bytes());
    buf.extend_from_slice(b"WAVEfmt ");
    buf.extend_from_slice(&16_u32.to_le_bytes());
    buf.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&2_u16.to_le_bytes()); // 2 channels
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&4_u16.to_le_bytes()); // block align
    buf.extend_from_slice(&16_u16.to_le_bytes()); // bits per sample
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in interleaved {
        let q = (s.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
        buf.extend_from_slice(&q.to_le_bytes());
    }
    std::fs::write(path, buf).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_96_builtin_sfx_synthesise_valid_non_silent_stereo_audio() {
        assert_eq!(BUILTIN_SFX.len(), 96);
        let mut ids = std::collections::HashSet::new();
        for spec in &BUILTIN_SFX {
            assert!(ids.insert(spec.id), "duplicate SFX id {}", spec.id);
            let samples = render_sfx_samples(spec);
            assert!(samples.len() >= 128 && samples.len().is_multiple_of(2));
            let peak = samples.iter().fold(0.0_f32, |a, &s| a.max(s.abs()));
            assert!(
                peak > 0.5 && peak <= 0.99,
                "SFX {} peak {} out of normalised range",
                spec.id,
                peak
            );
        }
    }
}
