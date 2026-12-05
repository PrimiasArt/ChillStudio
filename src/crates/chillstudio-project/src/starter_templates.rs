// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 PrimiasArt and ChillStudio contributors

//! Built-in one-click starter templates for the Templates shelf.
//!
//! Each starter template composes a multi-track editorial rig at the playhead
//! in a single atomic [`Command::Batch`]: timeline aspect framing (when the
//! timeline has no footage yet), a colour-grading filter layer, vector sticker
//! / HUD accents, and multi-track styled titles ready for user edits.

use crate::commands::Command;
use crate::model::{ShapeKind, ShapeStyle, TextAlign, TextStyle, VideoSettings};

/// Metadata for one built-in starter template card in the Templates gallery.
#[derive(Clone, Debug, PartialEq)]
pub struct StarterTemplate {
    /// Stable identifier, e.g. `"tiktok-hormozi-hook"`.
    pub id: &'static str,
    /// Card title.
    pub name: &'static str,
    /// Short subtitle / aspect tag shown on the card.
    pub subtitle: &'static str,
    /// Shelf category (`1` = 9:16 Short-Form, `2` = 16:9 YouTube, `3` = Cinema & Vlog, `4` = Promo & Gaming).
    pub category: i32,
    /// Output width in pixels.
    pub width: u32,
    /// Output height in pixels.
    pub height: u32,
    /// Card accent hex (`#rrggbb`).
    pub accent: &'static str,
    /// Span duration in seconds.
    pub duration: f64,
}

struct TitleSpec {
    content: &'static str,
    size: f64,
    weight: f64,
    italic: bool,
    color: &'static str,
    stroke_color: &'static str,
    stroke_width: f64,
    bg: &'static str,
    bg_radius: f64,
    pad_x: f64,
    pad_y: f64,
    tracking: f64,
    align: TextAlign,
    offset_y: f64,
}

impl TitleSpec {
    fn into_style(self) -> (TextStyle, f64) {
        (
            TextStyle {
                content: self.content.to_owned(),
                font_family: "Hanken Grotesk".to_owned(),
                font_size: self.size,
                font_weight: self.weight,
                italic: self.italic,
                color: self.color.to_owned(),
                align: self.align,
                opacity: 1.0,
                stroke_width: self.stroke_width,
                stroke_color: self.stroke_color.to_owned(),
                shadow: true,
                background: self.bg.to_owned(),
                background_radius: self.bg_radius,
                background_padding_x: self.pad_x,
                background_padding_y: self.pad_y,
                line_height: 1.2,
                tracking: self.tracking,
                max_width: 0.0,
                max_height: 0.0,
            },
            self.offset_y,
        )
    }
}

/// Returns all 24 built-in starter templates in gallery order.
pub fn starter_templates() -> &'static [StarterTemplate] {
    &TEMPLATES
}

const TEMPLATES: [StarterTemplate; 24] = [
    // ── Shelf 1: TikTok, Reels & Shorts 9:16 (8) ──
    StarterTemplate {
        id: "tiktok-hormozi-hook",
        name: "Viral Hook 9:16",
        subtitle: "9:16 • Hook + Caption",
        category: 1,
        width: 1080,
        height: 1920,
        accent: "#ffd60a",
        duration: 5.0,
    },
    StarterTemplate {
        id: "podcast-clip-916",
        name: "Podcast Split 9:16",
        subtitle: "9:16 • Speaker + Quote",
        category: 1,
        width: 1080,
        height: 1920,
        accent: "#38bdf8",
        duration: 6.0,
    },
    StarterTemplate {
        id: "storytime-diary-916",
        name: "Storytime Vlog 9:16",
        subtitle: "9:16 • Part Badge + Sub",
        category: 1,
        width: 1080,
        height: 1920,
        accent: "#f9a8d4",
        duration: 5.0,
    },
    StarterTemplate {
        id: "kbeauty-grwm-916",
        name: "GRWM Aesthetic 9:16",
        subtitle: "9:16 • Sparkle + Pastel",
        category: 1,
        width: 1080,
        height: 1920,
        accent: "#fda4af",
        duration: 5.0,
    },
    StarterTemplate {
        id: "food-review-916",
        name: "Review Ẩm Thực 9:16",
        subtitle: "9:16 • 10/10 Food Rating",
        category: 1,
        width: 1080,
        height: 1920,
        accent: "#fb923c",
        duration: 5.0,
    },
    StarterTemplate {
        id: "travel-reel-916",
        name: "Travel Check-in 9:16",
        subtitle: "9:16 • Pin + Destination",
        category: 1,
        width: 1080,
        height: 1920,
        accent: "#34d399",
        duration: 5.0,
    },
    StarterTemplate {
        id: "fitness-workout-916",
        name: "Gym & Workout 9:16",
        subtitle: "9:16 • Set Counter + Bolt",
        category: 1,
        width: 1080,
        height: 1920,
        accent: "#a3e635",
        duration: 5.0,
    },
    StarterTemplate {
        id: "music-lyrics-916",
        name: "Chill Lyrics 9:16",
        subtitle: "9:16 • Note + Soft Lyric",
        category: 1,
        width: 1080,
        height: 1920,
        accent: "#c084fc",
        duration: 6.0,
    },
    // ── Shelf 2: YouTube & Creators 16:9 (6) ──
    StarterTemplate {
        id: "youtube-opener-169",
        name: "YouTube Intro 16:9",
        subtitle: "16:9 • Title + Subscribe",
        category: 2,
        width: 1920,
        height: 1080,
        accent: "#ef4444",
        duration: 5.0,
    },
    StarterTemplate {
        id: "tech-review-169",
        name: "Tech Review HUD",
        subtitle: "16:9 • Viewfinder + Specs",
        category: 2,
        width: 1920,
        height: 1080,
        accent: "#22d3ee",
        duration: 5.0,
    },
    StarterTemplate {
        id: "tutorial-steps-169",
        name: "Step-by-Step Guide",
        subtitle: "16:9 • Step #01 + Pro Tip",
        category: 2,
        width: 1920,
        height: 1080,
        accent: "#3b82f6",
        duration: 6.0,
    },
    StarterTemplate {
        id: "interview-docu-169",
        name: "Documentary Bio",
        subtitle: "16:9 • Nameplate + Quote",
        category: 2,
        width: 1920,
        height: 1080,
        accent: "#f8fafc",
        duration: 6.0,
    },
    StarterTemplate {
        id: "top-countdown-169",
        name: "Top 5 Countdown",
        subtitle: "16:9 • Rank Badge + Bar",
        category: 2,
        width: 1920,
        height: 1080,
        accent: "#facc15",
        duration: 5.0,
    },
    StarterTemplate {
        id: "channel-outro-169",
        name: "End Screen Outro",
        subtitle: "16:9 • Next Video + CTA",
        category: 2,
        width: 1920,
        height: 1080,
        accent: "#f43f5e",
        duration: 6.0,
    },
    // ── Shelf 3: Cinema, Vlog & Aesthetic (5) ──
    StarterTemplate {
        id: "cinema-anamorphic",
        name: "Cinema 2.39:1 Title",
        subtitle: "16:9 • Wide Title + Sub",
        category: 3,
        width: 1920,
        height: 1080,
        accent: "#fde68a",
        duration: 6.0,
    },
    StarterTemplate {
        id: "cafe-vlog-169",
        name: "Seoul Cafe Vlog",
        subtitle: "16:9 • Timestamp + Diary",
        category: 3,
        width: 1920,
        height: 1080,
        accent: "#fcd34d",
        duration: 6.0,
    },
    StarterTemplate {
        id: "retro-camcorder",
        name: "1998 Camcorder REC",
        subtitle: "16:9 • VHS Frame + Date",
        category: 3,
        width: 1920,
        height: 1080,
        accent: "#ef4444",
        duration: 6.0,
    },
    StarterTemplate {
        id: "film-noir-chapter",
        name: "Film Noir Chapter",
        subtitle: "16:9 • Tri-X B&W + Act I",
        category: 3,
        width: 1920,
        height: 1080,
        accent: "#e4e4e7",
        duration: 6.0,
    },
    StarterTemplate {
        id: "wedding-highlight",
        name: "Wedding Save Date",
        subtitle: "16:9 • Ivory Silk + Heart",
        category: 3,
        width: 1920,
        height: 1080,
        accent: "#fef3c7",
        duration: 6.0,
    },
    // ── Shelf 4: Gaming, Promo & E-Commerce (5) ──
    StarterTemplate {
        id: "flash-sale-916",
        name: "Flash Sale -50% 9:16",
        subtitle: "9:16 • Burst Seal + CTA",
        category: 4,
        width: 1080,
        height: 1920,
        accent: "#ff3b5c",
        duration: 5.0,
    },
    StarterTemplate {
        id: "product-launch-11",
        name: "Product Drop 1:1",
        subtitle: "1:1 • New Arrival + Price",
        category: 4,
        width: 1080,
        height: 1080,
        accent: "#10b981",
        duration: 5.0,
    },
    StarterTemplate {
        id: "esports-mvp-169",
        name: "Gaming MVP Highlight",
        subtitle: "16:9 • Crown + MVP Gold",
        category: 4,
        width: 1920,
        height: 1080,
        accent: "#facc15",
        duration: 5.0,
    },
    StarterTemplate {
        id: "cyberpunk-promo",
        name: "Cyberpunk Teaser",
        subtitle: "16:9 • Neon Club + Code",
        category: 4,
        width: 1920,
        height: 1080,
        accent: "#ec4899",
        duration: 5.0,
    },
    StarterTemplate {
        id: "breaking-news-169",
        name: "Breaking News Live",
        subtitle: "16:9 • LIVE Tag + Ticker",
        category: 4,
        width: 1920,
        height: 1080,
        accent: "#dc2626",
        duration: 6.0,
    },
];

/// Builds an atomic [`Command::Batch`] instantiating `template_id` at `start`
/// seconds on `timeline_id`. When `timeline_empty` is true, also switches the
/// timeline resolution to match the template's aspect ratio (`9:16`, `16:9`, `1:1`).
pub fn build_starter_template(
    template_id: &str,
    timeline_id: &str,
    current_video: VideoSettings,
    timeline_empty: bool,
    start: f64,
) -> Option<Command> {
    let meta = TEMPLATES.iter().find(|t| t.id == template_id)?;
    let start = start.max(0.0);
    let dur = meta.duration;
    let mut cmds = Vec::new();

    if timeline_empty && (current_video.width != meta.width || current_video.height != meta.height) {
        cmds.push(Command::SetTimelineVideo {
            timeline_id: timeline_id.to_owned(),
            video: VideoSettings {
                width: meta.width,
                height: meta.height,
                ..current_video
            },
        });
    }

    let (filter_id, filter_name, shape_opt, titles): (
        &str,
        &str,
        Option<(ShapeKind, &str, f64)>,
        Vec<TitleSpec>,
    ) = match template_id {
        "tiktok-hormozi-hook" => (
            "chillstudio.kodak-portra-400",
            "Portra 400",
            None,
            vec![
                TitleSpec {
                    content: "99% NGƯỜI DÙNG BỎ LỠ ĐIỀU NÀY",
                    size: 0.056, weight: 900.0, italic: false,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#ef4444f2", bg_radius: 0.020, pad_x: 0.028, pad_y: 0.012,
                    tracking: 0.004, align: TextAlign::Center, offset_y: -0.30,
                },
                TitleSpec {
                    content: "BÍ QUYẾT DỰNG VIDEO TRIỆU VIEW",
                    size: 0.078, weight: 900.0, italic: true,
                    color: "#ffd60a", stroke_color: "#000000", stroke_width: 0.018,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.004, align: TextAlign::Center, offset_y: 0.26,
                },
            ],
        ),
        "podcast-clip-916" => (
            "chillstudio.studio-keylight",
            "Studio Portrait",
            None,
            vec![
                TitleSpec {
                    content: "🎙 TẬP 12 • GÓC NHÌN SÁNG TẠO",
                    size: 0.044, weight: 800.0, italic: false,
                    color: "#38bdf8", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#0f172aeb", bg_radius: 0.022, pad_x: 0.026, pad_y: 0.010,
                    tracking: 0.008, align: TextAlign::Center, offset_y: -0.34,
                },
                TitleSpec {
                    content: "“Ý tưởng lớn bắt đầu từ những thử nghiệm nhỏ.”",
                    size: 0.058, weight: 700.0, italic: false,
                    color: "#111827", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#facc15f5", bg_radius: 0.024, pad_x: 0.030, pad_y: 0.014,
                    tracking: 0.0, align: TextAlign::Center, offset_y: 0.28,
                },
            ],
        ),
        "storytime-diary-916" => (
            "chillstudio.seoul-milk-tea",
            "Seoul Milk Tea",
            None,
            vec![
                TitleSpec {
                    content: "PHẦN 1 • NHẬT KÝ HÀNH TRÌNH",
                    size: 0.046, weight: 700.0, italic: false,
                    color: "#7c2d12", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#ffedd5f2", bg_radius: 0.026, pad_x: 0.028, pad_y: 0.012,
                    tracking: 0.006, align: TextAlign::Center, offset_y: -0.32,
                },
                TitleSpec {
                    content: "Một ngày bình yên giữa lòng phố thị...",
                    size: 0.054, weight: 600.0, italic: true,
                    color: "#ffffff", stroke_color: "#0f172a", stroke_width: 0.010,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.003, align: TextAlign::Center, offset_y: 0.30,
                },
            ],
        ),
        "kbeauty-grwm-916" => (
            "chillstudio.porcelain-glow",
            "Porcelain Glow",
            Some((ShapeKind::StarFour, "Sparkle", 0.16)),
            vec![
                TitleSpec {
                    content: "✨ GRWM • MORNING GLOW",
                    size: 0.058, weight: 800.0, italic: false,
                    color: "#831843", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#fce7f3f2", bg_radius: 0.028, pad_x: 0.030, pad_y: 0.012,
                    tracking: 0.008, align: TextAlign::Center, offset_y: -0.30,
                },
                TitleSpec {
                    content: "Bước 1: Dưỡng ẩm nhẹ nhàng",
                    size: 0.052, weight: 600.0, italic: false,
                    color: "#ffffff", stroke_color: "#831843", stroke_width: 0.010,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.002, align: TextAlign::Center, offset_y: 0.30,
                },
            ],
        ),
        "food-review-916" => (
            "chillstudio.croissant-butter",
            "Bakery Warmth",
            Some((ShapeKind::StarFive, "Rating Star", 0.16)),
            vec![
                TitleSpec {
                    content: "★ REVIEW QUÁN NGON NỔI TIẾNG",
                    size: 0.050, weight: 800.0, italic: false,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#ea580cf2", bg_radius: 0.024, pad_x: 0.028, pad_y: 0.012,
                    tracking: 0.004, align: TextAlign::Center, offset_y: -0.32,
                },
                TitleSpec {
                    content: "ĐÁNH GIÁ: 10/10 XUẤT SẮC!",
                    size: 0.072, weight: 900.0, italic: false,
                    color: "#fde047", stroke_color: "#18181b", stroke_width: 0.016,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.004, align: TextAlign::Center, offset_y: 0.28,
                },
            ],
        ),
        "travel-reel-916" => (
            "chillstudio.amalfi-coast",
            "Amalfi Summer",
            Some((ShapeKind::LocationPin, "Check-in Pin", 0.16)),
            vec![
                TitleSpec {
                    content: "📍 PHÚ QUỐC • MÙA HÈ RỰC RỠ",
                    size: 0.048, weight: 800.0, italic: false,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#0f172ad9", bg_radius: 0.024, pad_x: 0.028, pad_y: 0.012,
                    tracking: 0.008, align: TextAlign::Center, offset_y: -0.32,
                },
                TitleSpec {
                    content: "Xách ba lô lên và đi thôi!",
                    size: 0.060, weight: 700.0, italic: true,
                    color: "#ffffff", stroke_color: "#0c4a6e", stroke_width: 0.012,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.004, align: TextAlign::Center, offset_y: 0.30,
                },
            ],
        ),
        "fitness-workout-916" => (
            "chillstudio.oppenheimer-imax",
            "Atomic IMAX",
            Some((ShapeKind::Lightning, "Power Bolt", 0.18)),
            vec![
                TitleSpec {
                    content: "⚡ HIIT 45 GIÂY • SET 01/04",
                    size: 0.052, weight: 900.0, italic: false,
                    color: "#09090b", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#bef264f5", bg_radius: 0.016, pad_x: 0.028, pad_y: 0.012,
                    tracking: 0.008, align: TextAlign::Center, offset_y: -0.32,
                },
                TitleSpec {
                    content: "KHÔNG BỎ CUỘC!",
                    size: 0.084, weight: 900.0, italic: true,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.018,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.006, align: TextAlign::Center, offset_y: 0.28,
                },
            ],
        ),
        "music-lyrics-916" => (
            "chillstudio.dalat-mist",
            "Dalat Mist",
            Some((ShapeKind::MusicNote, "Music Note", 0.16)),
            vec![
                TitleSpec {
                    content: "♪ Lofi Chill • Đêm Mưa",
                    size: 0.044, weight: 600.0, italic: false,
                    color: "#e9d5ff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#2e1065cc", bg_radius: 0.024, pad_x: 0.026, pad_y: 0.010,
                    tracking: 0.006, align: TextAlign::Center, offset_y: -0.32,
                },
                TitleSpec {
                    content: "“Gửi chút bình yên vào gió chiều...”",
                    size: 0.054, weight: 500.0, italic: true,
                    color: "#fef3c7", stroke_color: "#09090b", stroke_width: 0.008,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.005, align: TextAlign::Center, offset_y: 0.30,
                },
            ],
        ),
        "youtube-opener-169" => (
            "chillstudio.teal-orange",
            "Teal & Orange",
            Some((ShapeKind::PlayBadge, "Play Badge", 0.18)),
            vec![
                TitleSpec {
                    content: "HƯỚNG DẪN DỰNG PHIM CHUYÊN NGHIỆP",
                    size: 0.084, weight: 900.0, italic: false,
                    color: "#ffffff", stroke_color: "#09090b", stroke_width: 0.016,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.006, align: TextAlign::Center, offset_y: -0.06,
                },
                TitleSpec {
                    content: "▶ ĐĂNG KÝ KÊNH & BẬT THÔNG BÁO",
                    size: 0.048, weight: 800.0, italic: false,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#ef4444f2", bg_radius: 0.026, pad_x: 0.030, pad_y: 0.012,
                    tracking: 0.006, align: TextAlign::Center, offset_y: 0.34,
                },
            ],
        ),
        "tech-review-169" => (
            "chillstudio.fuji-provia-100f",
            "Provia 100F",
            Some((ShapeKind::CornerFrame, "HUD Frame", 0.72)),
            vec![
                TitleSpec {
                    content: "ĐÁNH GIÁ CHI TIẾT • 4K HDR",
                    size: 0.046, weight: 800.0, italic: false,
                    color: "#22d3ee", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#09090be6", bg_radius: 0.014, pad_x: 0.026, pad_y: 0.010,
                    tracking: 0.012, align: TextAlign::Center, offset_y: -0.34,
                },
                TitleSpec {
                    content: "HIỆU NĂNG VƯỢT TRỘI TRONG TẦM GIÁ",
                    size: 0.066, weight: 800.0, italic: false,
                    color: "#ffffff", stroke_color: "#0f172a", stroke_width: 0.014,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.004, align: TextAlign::Center, offset_y: 0.32,
                },
            ],
        ),
        "tutorial-steps-169" => (
            "chillstudio.clean",
            "Clean",
            None,
            vec![
                TitleSpec {
                    content: "BƯỚC 01 • THIẾT LẬP BỐ CỤC ÁNH SÁNG",
                    size: 0.052, weight: 800.0, italic: false,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#2563ebf2", bg_radius: 0.020, pad_x: 0.028, pad_y: 0.012,
                    tracking: 0.006, align: TextAlign::Center, offset_y: -0.34,
                },
                TitleSpec {
                    content: "💡 MẸO: Đặt nguồn sáng chính lệch góc 45° để tạo chiều sâu",
                    size: 0.046, weight: 700.0, italic: false,
                    color: "#18181b", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#fde047f5", bg_radius: 0.018, pad_x: 0.028, pad_y: 0.012,
                    tracking: 0.0, align: TextAlign::Center, offset_y: 0.34,
                },
            ],
        ),
        "interview-docu-169" => (
            "chillstudio.fuji-eterna",
            "Eterna Cinema",
            None,
            vec![
                TitleSpec {
                    content: "NGUYỄN MINH KHÔI • ĐẠO DIỄN HÌNH ẢNH",
                    size: 0.050, weight: 800.0, italic: false,
                    color: "#f8fafc", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#0f172aeb", bg_radius: 0.010, pad_x: 0.028, pad_y: 0.014,
                    tracking: 0.008, align: TextAlign::Left, offset_y: 0.28,
                },
                TitleSpec {
                    content: "PHIM TÀI LIỆU ĐẶC BIỆT",
                    size: 0.038, weight: 700.0, italic: false,
                    color: "#fde047", stroke_color: "#000000", stroke_width: 0.008,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.016, align: TextAlign::Left, offset_y: 0.38,
                },
            ],
        ),
        "top-countdown-169" => (
            "chillstudio.kodachrome-64",
            "Kodachrome 64",
            Some((ShapeKind::ShieldBadge, "Rank Badge", 0.22)),
            vec![
                TitleSpec {
                    content: "#01 • LỰA CHỌN HÀNG ĐẦU NĂM NAY",
                    size: 0.068, weight: 900.0, italic: false,
                    color: "#18181b", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#facc15f5", bg_radius: 0.018, pad_x: 0.032, pad_y: 0.014,
                    tracking: 0.006, align: TextAlign::Center, offset_y: 0.32,
                },
            ],
        ),
        "channel-outro-169" => (
            "chillstudio.la-la-twilight",
            "Magic Hour Violet",
            Some((ShapeKind::RoundedSquare, "Next Video Frame", 0.38)),
            vec![
                TitleSpec {
                    content: "CẢM ƠN BẠN ĐÃ XEM HẾT VIDEO!",
                    size: 0.072, weight: 900.0, italic: false,
                    color: "#ffffff", stroke_color: "#1e1b4b", stroke_width: 0.014,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.008, align: TextAlign::Center, offset_y: -0.32,
                },
                TitleSpec {
                    content: "XEM TIẾP VIDEO BÊN DƯỚI • ĐĂNG KÝ NGAY",
                    size: 0.046, weight: 800.0, italic: false,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#f43f5ef0", bg_radius: 0.024, pad_x: 0.028, pad_y: 0.012,
                    tracking: 0.008, align: TextAlign::Center, offset_y: 0.34,
                },
            ],
        ),
        "cinema-anamorphic" => (
            "chillstudio.dune-amber",
            "Dune Desert",
            None,
            vec![
                TitleSpec {
                    content: "CHILL STUDIO PICTURES",
                    size: 0.070, weight: 600.0, italic: false,
                    color: "#fef3c7", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.034, align: TextAlign::Center, offset_y: 0.0,
                },
                TitleSpec {
                    content: "“Mỗi thước phim là một ký ức sống động.”",
                    size: 0.048, weight: 600.0, italic: true,
                    color: "#fde047", stroke_color: "#000000", stroke_width: 0.010,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.004, align: TextAlign::Center, offset_y: 0.36,
                },
            ],
        ),
        "cafe-vlog-169" => (
            "chillstudio.hanoi-autumn",
            "Hanoi Autumn",
            None,
            vec![
                TitleSpec {
                    content: "09:30 AM • GÓC QUÁN QUEN",
                    size: 0.046, weight: 700.0, italic: false,
                    color: "#fffbeb", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#78350fe0", bg_radius: 0.022, pad_x: 0.026, pad_y: 0.010,
                    tracking: 0.012, align: TextAlign::Center, offset_y: -0.34,
                },
                TitleSpec {
                    content: "Hương cà phê ấm áp ngày thu",
                    size: 0.056, weight: 600.0, italic: true,
                    color: "#fef3c7", stroke_color: "#451a03", stroke_width: 0.010,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.004, align: TextAlign::Center, offset_y: 0.34,
                },
            ],
        ),
        "retro-camcorder" => (
            "chillstudio.vhs-1994",
            "90s Camcorder",
            Some((ShapeKind::CornerFrame, "Camcorder HUD", 0.78)),
            vec![
                TitleSpec {
                    content: "● REC   SP 00:14:28",
                    size: 0.048, weight: 800.0, italic: false,
                    color: "#ef4444", stroke_color: "#000000", stroke_width: 0.010,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.014, align: TextAlign::Center, offset_y: -0.34,
                },
                TitleSpec {
                    content: "AUG 24 1998",
                    size: 0.050, weight: 700.0, italic: false,
                    color: "#fde047", stroke_color: "#000000", stroke_width: 0.010,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.018, align: TextAlign::Center, offset_y: 0.34,
                },
            ],
        ),
        "film-noir-chapter" => (
            "chillstudio.tri-x-grit",
            "Kodak Tri-X",
            None,
            vec![
                TitleSpec {
                    content: "HỒI I • BÓNG TỐI LÊN TIẾNG",
                    size: 0.080, weight: 800.0, italic: true,
                    color: "#f4f4f5", stroke_color: "#09090b", stroke_width: 0.016,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.016, align: TextAlign::Center, offset_y: 0.0,
                },
            ],
        ),
        "wedding-highlight" => (
            "chillstudio.soft-ivory-skin",
            "Ivory Silk",
            Some((ShapeKind::Heart, "Love Heart", 0.16)),
            vec![
                TitleSpec {
                    content: "SAVE THE DATE • TRỌN ĐỜI BÊN NHAU",
                    size: 0.064, weight: 500.0, italic: true,
                    color: "#fffbeb", stroke_color: "#78350f", stroke_width: 0.008,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.022, align: TextAlign::Center, offset_y: 0.28,
                },
            ],
        ),
        "flash-sale-916" => (
            "chillstudio.kodak-ektar-100",
            "Ektar 100",
            Some((ShapeKind::BurstTwelve, "Sale Burst", 0.30)),
            vec![
                TitleSpec {
                    content: "⚡ FLASH SALE DUY NHẤT HÔM NAY",
                    size: 0.056, weight: 900.0, italic: false,
                    color: "#fde047", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#dc2626f5", bg_radius: 0.020, pad_x: 0.030, pad_y: 0.014,
                    tracking: 0.004, align: TextAlign::Center, offset_y: -0.32,
                },
                TitleSpec {
                    content: "GIẢM ĐẾN 50% • MUA NGAY",
                    size: 0.072, weight: 900.0, italic: false,
                    color: "#ffffff", stroke_color: "#e11d48", stroke_width: 0.018,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.004, align: TextAlign::Center, offset_y: 0.30,
                },
            ],
        ),
        "product-launch-11" => (
            "chillstudio.studio-keylight",
            "Studio Portrait",
            Some((ShapeKind::TagLabel, "Price Tag", 0.18)),
            vec![
                TitleSpec {
                    content: "NEW COLLECTION 2026",
                    size: 0.054, weight: 800.0, italic: false,
                    color: "#064e3b", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#6ee7b7f5", bg_radius: 0.026, pad_x: 0.030, pad_y: 0.012,
                    tracking: 0.010, align: TextAlign::Center, offset_y: -0.32,
                },
                TitleSpec {
                    content: "PHIÊN BẢN GIỚI HẠN • ĐẶT TRƯỚC NGAY",
                    size: 0.056, weight: 900.0, italic: false,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#09090bf0", bg_radius: 0.012, pad_x: 0.030, pad_y: 0.014,
                    tracking: 0.008, align: TextAlign::Center, offset_y: 0.32,
                },
            ],
        ),
        "esports-mvp-169" => (
            "chillstudio.shibuya-rain",
            "Shibuya Neon",
            Some((ShapeKind::Crown, "MVP Crown", 0.20)),
            vec![
                TitleSpec {
                    content: "HIGHLIGHT MVP • PHA XỬ LÝ ĐỈNH CAO",
                    size: 0.082, weight: 900.0, italic: true,
                    color: "#facc15", stroke_color: "#18181b", stroke_width: 0.020,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.006, align: TextAlign::Center, offset_y: 0.28,
                },
            ],
        ),
        "cyberpunk-promo" => (
            "chillstudio.miami-vice",
            "Miami Sunset",
            None,
            vec![
                TitleSpec {
                    content: "CYBER STUDIO 2077",
                    size: 0.096, weight: 900.0, italic: true,
                    color: "#22d3ee", stroke_color: "#be185d", stroke_width: 0.016,
                    bg: "", bg_radius: 0.0, pad_x: 0.0, pad_y: 0.0,
                    tracking: 0.014, align: TextAlign::Center, offset_y: -0.04,
                },
                TitleSpec {
                    content: "> SYSTEM_ONLINE // KHỞI ĐỘNG TƯƠNG LAI",
                    size: 0.046, weight: 700.0, italic: false,
                    color: "#4ade80", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#052e16e6", bg_radius: 0.012, pad_x: 0.026, pad_y: 0.010,
                    tracking: 0.010, align: TextAlign::Center, offset_y: 0.34,
                },
            ],
        ),
        "breaking-news-169" => (
            "chillstudio.studio-keylight",
            "Studio Portrait",
            Some((ShapeKind::RecBadge, "LIVE Dot", 0.14)),
            vec![
                TitleSpec {
                    content: "● TRỰC TIẾP • BẢN TIN ĐẶC BIỆT",
                    size: 0.046, weight: 800.0, italic: false,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#dc2626f5", bg_radius: 0.018, pad_x: 0.026, pad_y: 0.010,
                    tracking: 0.008, align: TextAlign::Center, offset_y: -0.34,
                },
                TitleSpec {
                    content: "TIN NÓNG • CẬP NHẬT DIỄN BIẾN MỚI NHẤT HÔM NAY",
                    size: 0.056, weight: 900.0, italic: false,
                    color: "#ffffff", stroke_color: "#000000", stroke_width: 0.0,
                    bg: "#991b1bf5", bg_radius: 0.008, pad_x: 0.036, pad_y: 0.014,
                    tracking: 0.008, align: TextAlign::Center, offset_y: 0.34,
                },
            ],
        ),
        _ => return None,
    };

    cmds.push(Command::AddLayerClip {
        track_id: None,
        start,
        duration: Some(dur),
        effect_id: filter_id.to_owned(),
        name: filter_name.to_owned(),
    });

    if let Some((kind, label, sz)) = shape_opt {
        let mut style = ShapeStyle::of(kind);
        style.size = sz;
        cmds.push(Command::AddShapeClip {
            track_id: None,
            above: true,
            start,
            style: Some(style),
            duration: Some(dur),
            name: label.to_owned(),
        });
    }

    for spec in titles {
        let (style, offset_y) = spec.into_style();
        cmds.push(Command::AddTextClip {
            track_id: None,
            above: true,
            start,
            style: Some(style),
            duration: Some(dur),
            offset_y: Some(offset_y),
        });
    }

    Some(Command::Batch { commands: cmds })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;

    #[test]
    fn all_24_starter_templates_apply_cleanly_and_roundtrip_undo() {
        assert_eq!(starter_templates().len(), 24);
        for tmpl in starter_templates() {
            let mut editor = Editor::new();
            let tl_id = editor.project().active_timeline_id.clone();
            let vid = editor.project().active().video;
            let cmd = build_starter_template(tmpl.id, &tl_id, vid, true, 0.0)
                .unwrap_or_else(|| panic!("missing starter template {}", tmpl.id));
            editor
                .apply(cmd)
                .unwrap_or_else(|e| panic!("{} failed: {e:?}", tmpl.id));
            assert!(
                editor.project().active().clips.len() >= 2,
                "{} created too few clips",
                tmpl.id
            );
            assert_eq!(editor.project().active().video.width, tmpl.width);
            assert_eq!(editor.project().active().video.height, tmpl.height);
            assert!(editor.undo());
            assert!(editor.project().active().clips.is_empty());
        }
    }
}
