# Chill Studio (NKI Edition) — Project Overview & Handover Guide

Tài liệu này tổng hợp đầy đủ kiến trúc, trạng thái mã nguồn, các tính năng đột phá vừa hoàn thiện, quy trình CI/CD đóng gói `.exe`, và các lưu ý kỹ thuật để bất kỳ cuộc trò chuyện AI hoặc lập trình viên nào cũng có thể tiếp tục phát triển dự án ngay lập tức.

---

## 1. Thông tin định danh & Vị trí thư mục

- **Tên dự án:** Chill Studio (NKI Edition)
- **Phiên bản hiện tại:** `0.2.9` (khai báo tại `src/Cargo.toml`)
- **Ngôn ngữ & Công nghệ cốt lõi:**
  - **Rust 1.93** (Edition 2024, Workspace Resolver v3)
  - **Giao diện gốc (Native GPU UI):** Slint `1.18.1` + Skia renderer + `wgpu 30` (chia sẻ chung 1 GPU device giữa giao diện và bộ ghép hình video, không dùng Electron/WebView)
  - **Đa phương tiện & AI nội bộ:** FFmpeg `8.1.3` (decode/encode/filter), ONNX Runtime `1.28.0` (`ort = 2.0.0-rc.13` cho tách nền/bám người), `whisper-rs` (`whisper.cpp` cho nhận diện giọng nói offline), `sherpa-onnx 1.13.7` (Kokoro/Chatterbox TTS)
- **Thư mục chuẩn trên máy:** `F:\Project\Chill Studio`
  - *(Lưu ý: `F:\Project\Chill Cut` là thư mục tên cũ được giữ đồng bộ khi cửa sổ IDE cũ đang khóa thư mục; từ phiên làm việc mới hãy mở trực tiếp **`F:\Project\Chill Studio`**).*
- **GitHub Repository:** `https://github.com/PrimiasArt/ChillStudio.git` (nhánh chính: `main`)
- **Thư mục chứa bộ cài `.exe` tải về:** `F:\Project\Chill Studio\dist\` (đã khai báo `/dist/` trong `.gitignore` để không đẩy file cài đặt nặng lên Git).

---

## 2. Kiến trúc Workspace (`src/crates/`)

Toàn bộ mã nguồn Rust nằm trong `src/` với 14 crate tách biệt rõ trách nhiệm:

| Crate | Vai trò chính |
| :--- | :--- |
| `chillstudio-core` | Kiểu cơ sở không phụ thuộc ngoài: khung hình RGBA8/RGBA64 (`Frame`), thời gian phân số chính xác (`Rational`, `FrameRate`), cấu trúc timeline mức render. |
| `chillstudio-media` | Đọc/ghi video & âm thanh qua FFmpeg (`Decoder`, `Encoder`, `AudioDecoder`, `ReaderPool`, `Prefetcher`). |
| `chillstudio-effects` | Kho gói hiệu ứng hình ảnh (shader WGSL) & bộ lọc âm thanh (`packages/chillstudio.*`, ví dụ `chillstudio.denoise`, `chillstudio.enhance-voice`, `chillstudio.loudness`, `chillstudio.halation`, `chillstudio.corona`). |
| `chillstudio-text` | Dàn trang và vẽ phụ đề/tiêu đề chất lượng cao (`fontique` + dựng bitmap trực tiếp). |
| `chillstudio-vision` | Thị giác máy tính với ONNX Runtime: model tách người tích hợp sẵn trong binary (`Segmenter::selfie()`, `256×256`, không cần tải ngoài), RVM person matting, IS-Net object cutout, Segment Anything brush. |
| `chillstudio-render` | Bộ ghép khung hình (CPU & GPU `WgpuCompositor`), quy hoạch tọa độ đặt hình (`plan.rs`). |
| `chillstudio-export` | Trải phẳng timeline (`flatten`) và kết xuất ra file video hoàn chỉnh (H.264, HEVC, AV1, HDR/SDR). |
| `chillstudio-project` | **Trái tim mô hình dữ liệu:** `Project`, `Timeline`, `Track`, `Clip`, mọi thao tác chỉnh sửa dưới dạng enum tuần tự hóa `Command` (`src/commands/mod.rs`), lịch sử `Undo`/`Redo` qua `Editor`, và các thuật toán thông minh NKI (`src/smart.rs`). |
| `chillstudio-speech` | Nhận diện giọng nói Whisper offline có timestamp từng từ (`src/transcribe.rs`) và tổng hợp giọng đọc TTS (`Kokoro` / `Chatterbox`). |
| `chillstudio-host` | Tầng dịch vụ không phụ thuộc cửa sổ: quản lý phiên mở dự án (`Session`), lưu/mở `.chillstudio`, phát tiếng (`cpal`), theo dõi người nói (`src/reframe.rs`), AI Copilot & nhập kịch bản tự động (`src/copilot.rs`). |
| `chillstudio-api` | Bộ điều phối JSON-RPC 2.0 chuẩn hóa (`Request` / `Response` / `Event`) dùng chung cho CLI, socket server và tác nhân AI bên ngoài. |
| `chillstudio-server` | Mở cổng TCP (`127.0.0.1:7420`), Unix socket và gRPC (`proto::chill_studio_server`) bọc quanh `chillstudio-api`. |
| `chillstudio-cli` | Công cụ dòng lệnh (`probe`, `render`, `api`, `serve`, `preview`, `check`, `from-manifest`). |
| `chillstudio` | Ứng dụng cửa sổ chính bằng Slint (`src/studio.rs`, `src/panes/*.rs`, `ui/*.slint`, 25 tệp ngôn ngữ `locales/*.json`). (`chillstudio-android` bọc crate này thành APK cho Android). |

### Quy tắc bất biến của codebase (Bắt buộc tuân thủ khi sửa code)
1. **Không sửa trạng thái `Project` trực tiếp ngoài `Command`:** Mọi chỉnh sửa phải đi qua `Command` (`Editor::apply` hoặc gom nhóm nhiều lệnh vào 1 bước hoàn tác bằng `Command::Batch { commands }` / `Session::apply_within(Some("gesture"), cmd)` + `Session::end_gesture()`).
2. **Lint tài liệu nghiêm ngặt (`missing_docs = "warn"` + `-D warnings`):** Trên CI chạy `cargo clippy --workspace --all-targets -- -D warnings`. Mọi `pub struct`, `pub enum`, `pub fn`, `pub const`, `pub type`, trường `pub` của struct và các biến thể/trường của `pub enum` trong các crate thư viện **phải có doc comment `///`**.
3. **Đồng bộ đa ngôn ngữ (25 ngôn ngữ):** Nếu thêm khóa dịch mới dùng `t("...")` hoặc `tf("...", ...)`, phải cập nhật đủ cả 25 file trong `src/crates/chillstudio/locales/*.json` và chạy kiểm tra bằng `scripts/locales.py --check`.
4. **Hạn chế đụng vào `src/Cargo.lock` khi không cần thiết:** Giữ nguyên `Cargo.lock` giúp cache biên dịch trên GitHub Actions nóng sẵn và tránh xung đột linker giữa Windows/macOS/Linux/Android/iOS.

---

## 3. Các nâng cấp đột phá NKI Edition đã triển khai (v0.2.7 – v0.2.9)

### 3.1. Dựng video bằng cách sửa chữ (Transcript-based Editing) & Xóa từ đệm 1-Click
- **File chính:**
  - `src/crates/chillstudio-speech/src/transcribe.rs` (`WordTiming`, `Segment::words`, `extract_segment_words`, `merge_bpe_word_bytes`)
  - `src/crates/chillstudio-project/src/smart.rs` (`TranscriptWord`, `find_filler_word_spans`, `transcript_edit_spans`, `transcript_edit_commands`, `remove_filler_commands`)
  - `src/crates/chillstudio/src/panes/captions.rs`
- **Cơ chế:**
  - Bật `params.set_token_timestamps(true)` trong Whisper và gom các mảnh byte BPE thô trước khi giải mã UTF-8 để tiếng Việt có dấu đa byte không bao giờ bị lỗi ký tự.
  - Khi người dùng chạy nhận diện giọng nói trên bảng **Captions**, bản chép lời từng từ được lưu đệm (`last_transcript`). Khi tắt công tắc *"Use voice from timeline"* (hoặc gõ `/soạn chữ`), ô kịch bản tự điền `[edit] <toàn bộ lời thoại>`. Xóa bất kỳ từ/cụm từ/câu nào rồi bấm chạy sẽ đối sánh LCS và cắt nối ripple toàn bộ đoạn video tương ứng trong **1 bước Undo**.
  - Gõ `/xóa từ đệm` (hoặc `/xóa từ đệm mạnh`) tự động cắt bỏ `"ừm"`, `"ờ"`, `"à"`, `"um"`, `"uh"`, `"kiểu như"`, `"thì là"`.
  - **API:** `transcript.edit`.

### 3.2. AI Auto-Reframe `9:16` / `1:1` bám theo người nói (Offline 100%)
- **File chính:**
  - `src/crates/chillstudio-host/src/reframe.rs` (`track_project_speakers`, `track_clip_speaker`)
  - `src/crates/chillstudio-project/src/smart.rs` (`mask_horizontal_center`, `smooth_speaker_track`, `speaker_offset_x_for_center`, `tracked_reframe_commands`)
- **Cơ chế:**
  - Giải mã clip hình ở tốc độ 2 khung/giây (`256×256`), chạy model `Segmenter::selfie()` nhúng sẵn trong binary (kèm fallback độ tương phản vùng sáng khi khung hình không có người).
  - Làm mượt quỹ đạo bằng trung bình động EMA hai chiều + ngưỡng khóa chống rung (tripod deadzone hysteresis) để khung hình đứng yên khi người nói chỉ nghiêng đầu nhẹ.
  - Nội suy chính xác hệ tọa độ của `chillstudio-render`: `offset_x = ((0.5 - u) * fill_scale).clamp(-max_pan, max_pan)` với `max_pan = 0.5 * (fill_scale - 1.0)`, sinh keyframe `KeyProperty::OffsetX` (`KeyEase::IN_OUT`) đảm bảo **không bao giờ hở viền đen**.
  - **Lệnh Copilot / API:** `/chuyển sang khung dọc 9:16`, `/khung vuông 1:1`, API `reframe.smart`.

### 3.3. Tự động biến 1 video dài thành N video Shorts viral (`Auto Viral Shorts Finder`)
- **File chính:** `src/crates/chillstudio-project/src/smart.rs` (`ShortHighlight`, `find_viral_highlights`, `execute_auto_shorts`) & `src/crates/chillstudio-host/src/reframe.rs` (`generate_shorts`).
- **Cơ chế:**
  - Phân tích âm thanh 8 kHz kết hợp điểm năng lượng giọng nói RMS, độ biến thiên năng lượng, mật độ từ và từ khóa mở đầu hấp dẫn tiếng Việt/Anh (`"bí quyết"`, `"đột phá"`, `"sai lầm"`, `"tại sao"`, `?`, `!`).
  - Tự động căn điểm đầu/cuối khớp ranh giới câu hoặc nhịp nghỉ, dựng `N` timeline dọc `1080×1920` (`Short #1..#N`) có sẵn phóng kín khung + keyframe bám mặt người nói + phụ đề nhảy chữ kiểu TikTok, gói gọn trong **1 bước Undo duy nhất**.
  - **Lệnh Copilot / API:** `/tạo 3 shorts`, `/tạo 5 shorts`, API `shorts.generate`.

### 3.4. AI Copilot thực thụ (Gemini Interactions API) & Lệnh ghép đa bước
- **File chính:** `src/crates/chillstudio-host/src/copilot.rs` (`plan_with_gemini`, `parse_gemini_commands`) & `src/crates/chillstudio-project/src/smart.rs` (`parse_copilot_actions`).
- **Cơ chế:**
  - **Offline đa vế:** Hiểu câu lệnh nối nhiều thao tác tiếng Việt/Anh qua `";"` / `" rồi "` / `" sau đó "` / `" và "` / `" then "` (ví dụ: `/chuyển sang khung dọc 9:16 rồi lọc ồn và xóa khoảng trống`).
  - **Online LLM:** Khi đặt biến môi trường `GEMINI_API_KEY` (hoặc `CHILLSTUDIO_AI_KEY`), mọi yêu cầu tự do chưa khớp mẫu offline sẽ được gửi kèm bản tóm tắt trạng thái timeline lên `https://generativelanguage.googleapis.com/v1beta/interactions` (model mặc định `gemini-4-hydrogen`, đổi được qua `CHILLSTUDIO_AI_MODEL`). Kết quả JSON `Vec<Command>` được chạy thử (dry-run) trên bản sao `Editor` cô lập trước khi áp dụng thật.

### 3.5. Bộ 3 Quick Wins & Cầu nối hệ sinh thái `Chill Automation`
1. **1-Click Studio Voice Cleanup (`/lọc ồn`, `/studio voice`, API `voice.clean`):**
   - Gắn chuỗi 3 hiệu ứng âm thanh chuẩn phòng thu lên clip thoại: `chillstudio.denoise` (`strength: 55`) -> `chillstudio.enhance-voice` (`amount: 65`) -> `chillstudio.loudness` (`target: -16.0` LUFS).
2. **Beat-Synced Auto-Montage (`/dựng theo nhạc`, `/montage`, API `montage.beat`):**
   - Phát hiện phách nhạc (`find_beat_times`) trên file nhạc trong bin, tự động tạo track hình và rải/cắt toàn bộ clip B-roll (video/ảnh) khớp chính xác theo từng nhịp trống, tắt tiếng tạp âm gốc của B-roll.
3. **Cầu nối `Chill Automation` -> `.chillstudio` (`chillstudio-cli from-manifest` & API `project.fromManifest`):**
   - Cho phép dự án `F:\Project\Chill Automation` (hoặc bất kỳ script Python/Node nào) xuất ra 1 file JSON mô tả các phân cảnh rồi dựng thành thư mục dự án `.chillstudio` hoàn chỉnh để mở chỉnh sửa tiếp trên giao diện Chill Studio:
   ```json
   {
     "location": "F:/Project/Exports",
     "name": "Tap 01 - Review AI",
     "width": 1080,
     "height": 1920,
     "bgm": "F:/Assets/bgm.mp3",
     "bgmVolume": 0.18,
     "tiktokCaptions": true,
     "scenes": [
       {
         "visual": "F:/Assets/scene1.mp4",
         "voiceover": "F:/Assets/vo1.wav",
         "caption": "Bí quyết dựng video nhanh gấp mười lần với Chill Studio!",
         "cleanVoice": true
       }
     ]
   }
   ```
   Chạy bằng lệnh: `chillstudio-cli from-manifest scenes.json`.

### 3.6. Đại nâng cấp Kho Sáng Tạo 495+ Assets & Custom Image Sticker Studio (`v0.2.8`)
- **Custom Image Sticker Studio (`src/crates/chillstudio-host/src/stickers.rs`, `chillstudio.sticker-outline`):**
  - Nhập bất kỳ ảnh nào (`+ Ảnh làm Sticker`), tự động tách nền 3 tầng offline (`IS-Net` Object 1024×1024 -> `RVM`/Selfie ONNX -> thuật toán flood-fill biên thông minh kèm làm mềm cạnh cho logo/thú cưng/đồ vật), tự chèn viền đệm trong suốt an toàn 14% và lưu bền vững tại `<AppDirs.data>/stickers/`.
  - Shader GPU `chillstudio.sticker-outline` (Euclidean Distance Transform 2-pass) bọc **viền trắng die-cut sắc nét tùy chỉnh độ dày 0–50 px** theo thời gian thực ngay trên thanh trượt của tab Stickers, kèm 4 tông màu viền (`Trắng`, `Kem`, `Vàng Pop`, `Đen Ink`) và bóng đổ mềm.
- **Mở rộng gấp hàng chục lần toàn bộ 6 ngăn thư viện sáng tạo:**
  - **Text Presets (`99` mẫu):** Hormozi, MrBeast, Podcast Pill, Karaoke, Breaking News, Neon Cyberpunk, Esports MVP, Seoul Cafe, Cinema Anamorphic, Flash Sale và kệ tiếng Việt/đa ngôn ngữ (`src/crates/chillstudio/text-presets/`).
  - **Stickers (`56` vector + không giới hạn ảnh cá nhân):** Hình khối, khung viền, ngôi sao, huy hiệu sale, vương miện, mũi tên chỉ dẫn, bóng thoại truyện tranh, biểu cảm (tim, lửa, tia sét, mặt cười) và HUD quay phim (`ShapeKind` / `Figure`).
  - **Transitions (`62` chuyển cảnh GPU Format-2):** Whip Up/Down/Right, Crash Zoom, Split Doors, Vortex Spin, Paparazzi/Golden/Neon Flash, Luma Melt, 35mm Film Roll, VHS Tape Snap, Water Ripple, Fisheye Pop, Venetian Blinds, Diamond/Heart Iris.
  - **Effects (`84` hiệu ứng hình GPU + `25` hiệu ứng âm thanh):** Neon Rim Glow, Sticker Drop Shadow, Handheld/Impact Quake, Bass Pump, Heartbeat, Triple Stack, Quad/Nine Grid, Mirror, Kaleidoscope, VHS 1998, CRT Curved TV, LED Matrix, Sunbeams, Snowfall, Rising Embers, Tilt-Shift, Spin Blur, Manga Ink, Neon Edges, Thermal/Night Vision, 2.39:1 Letterbox.
  - **Filters (`129` bộ lọc màu `space = "display"`):** Dune Desert, Atomic IMAX, Matrix Code, Portra 400, Gold 200, Ektar 100, CineStill 800T, Velvia 50, Seoul Milk Tea, Đà Lạt Sương Mù, Hà Nội Mùa Thu, Sài Gòn 1990s, Porcelain Glow, Espresso Bar, Amalfi Summer, Ilford HP5, Kodak Tri-X.
  - **Templates (`24` mẫu dựng khởi đầu 1-Click):** Viral Hook 9:16, Podcast Split, Storytime, GRWM, Review Ẩm Thực, Travel Check-in, Gym, Chill Lyrics, YouTube Intro 16:9, Tech HUD, Documentary Bio, Cinema 2.39:1, Camcorder 1998, Flash Sale -50%, Gaming MVP (`src/crates/chillstudio-project/src/starter_templates.rs`).

### 3.7. Đại nâng cấp Tiệm cận CapCut Desktop 12/2026 (`v0.2.9` — 5 Trụ cột Đột phá)
1. **Dynamic Karaoke Captions, Curved Text, Neon Glow & Clip Animations (`In` / `Out` / `Loop`):**
   - Shader GPU `chillstudio.karaoke-highlight` (Hormozi Gold, Viral Green, Electric Cyan, Hot Pink) & `chillstudio.word-reveal` kết hợp timestamp từng từ của Whisper (`timed_caption_commands` & `CaptionStyleMode`).
   - Dựng chữ uốn cong theo cung tròn (`curve: -1.0..=1.0`, `warp_path_arc`) và hào quang Neon đa lớp (`glow_strength`, `glow_color`) trong `chillstudio-text`.
   - Hệ thống **32 Preset Animation `In` (12) / `Out` (10) / `Loop` (10)** (`ClipAnimation` + `synthesize_clip_anim_keys`) áp dụng cho cả Text, Sticker, Ảnh và Video.
2. **Kho 96 Studio SFX Tích hợp sẵn, 45 Hiệu ứng Giọng/Âm thanh & 1-Click Auto Ducking:**
   - Tab **SFX** riêng trên thanh công cụ với **96 hiệu ứng âm thanh stereo 48 kHz** tổng hợp tức thì (Whoosh, Pop & UI, Impacts, Glitch & Sci-Fi, Retro & Cartoon, Foley & Signals) — nghe thử 1 chạm và chèn thẳng vào timeline (`chillstudio_host::sfx`).
   - Nâng tổng số gói âm thanh & biến đổi giọng nói lên **45 gói** (thêm Movie Trailer, Anime Voice, Giant Monster, Helium, Walkie-Talkie, Cyber Droid, Alien Hive, Demon Lord, ASMR Whisper, Podcast Pro, Vocal Isolation, Karaoke Backing, Old Gramophone, Cassette Tape, Arcade 8-Bit, Sub Boom, Crisp Air, Cave Reverb, Slapback, Dream Chorus).
   - **1-Click Auto Ducking** (`Auto Duck Under Voice` trong Audio Inspector & lệnh `/dìm nhạc`): tự quét các đoạn thoại ở các kênh khác và sinh đường cong keyframe dìm nhạc nền mượt mà.
3. **Geometric Shape Masks, 1-Click *"Place Text Behind Subject"* & Social Safe Zones:**
   - Gói GPU `chillstudio.shape-mask` và ngăn **Mask** trực tiếp trong `VideoPanel` (6 hình dạng SDF: Linear Split, Mirror Band, Circle, Rounded Rectangle, Heart, 5-Point Star + Feather, Rotation, Corner Radius, Invert).
   - Nút 1-Click **Đặt chữ sau lưng người (`Place Behind Subject`)** trên `TextPanel` & menu chuột phải: tự động nhân bản đoạn video nền lên track phía trên chữ (tắt tiếng bản sao) và kích hoạt AI Subject Cutout chỉ trong 1 bước Undo.
   - Khung căn chuẩn **Social Safe Zones** ngay trên màn hình Preview (`TikTok UI`, `Reels / Shorts`, `Lưới 3×3`, `2.39:1 Scope`).
4. **Compound Clips đa tầng (`Alt+G` / `Alt+Shift+G`), Interactive Word-Chip Transcript Studio & Phụ đề `.SRT` / `.VTT`:**
   - **Compound Clips (`Alt+G`):** Gộp bất kỳ tổ hợp Video, Ảnh, Sticker, Text, Layer, Audio trên nhiều track thành 1 clip duy nhất, đồng thời lưu toàn bộ các lớp gốc vào Sub-Timeline `[Compound N]` để mở sửa lẻ (`Open Compound Timeline`) hoặc rã nhóm không mất dữ liệu (`Alt+Shift+G` / `Unpack Compound Clip`) trong 1 bước Undo.
   - **Nhập & Xuất `.SRT` / `.VTT`** (hỗ trợ đầy đủ phụ đề song ngữ 2 dòng) ngay trong hộp thoại Captions (`import_subtitles`, `export_srt`, `export_vtt`).
   - **Interactive Word-Chip Transcript Studio:** Tách lời thoại thành lưới thẻ từng từ; click vào từ để tua Playhead tới đúng thời điểm phát âm và đánh dấu xóa, chọn nhanh từ thừa (`ừm`, `ờ`, `um`, `uh`) và cắt tự động kèm tùy chọn **Jump-Cut Punch-In Zoom 1.12×**.
5. **AI Motion Tracking & Bộ đôi GPU Portrait Beauty Retouch + 3D Studio Relight:**
   - **1-Click Motion Track (`chillstudio_host::tracker`):** Ghim Sticker, Text hoặc lớp phủ bám chặt theo khuôn mặt/bàn tay/vật thể chuyển động trên video nền (theo dõi tiến & lùi từ đúng khung hình Playhead bằng ZNCC đa tầng + nội suy dưới mức pixel + ước lượng tỷ lệ phóng to/thu nhỏ qua mask người) và sinh keyframe `OffsetX`/`OffsetY`/`Scale` mượt mà.
   - **GPU `chillstudio.beauty-retouch` & `chillstudio.studio-relight`:** Làm mịn da bảo toàn chi tiết mắt/môi/tóc (bilateral skin frequency separation), hồng hào da, làm sáng răng/mắt và đánh sáng khối 3D / viền sáng Rim Light theo pháp tuyến bề mặt.

---

## 4. Quy trình Kiểm tra, Build & Các lưu ý hạ tầng CI

### Kiểm tra nhanh trên máy Windows hiện tại
Máy hiện có sẵn Python tại `C:\Users\nguye\.local\bin\python3.14.exe` (chưa cài `rustc`/`cargo` local):
```powershell
& "C:\Users\nguye\.local\bin\python3.14.exe" scripts/locales.py --check
& "C:\Users\nguye\.local\bin\python3.14.exe" scripts/models.py --check
```
*(Nếu về sau muốn biên dịch thử trực tiếp trên máy local chỉ mất ~20 giây mỗi lần sửa giao diện bằng `cargo dev`, chỉ cần cài `rustup` MSVC toolchain và trỏ biến môi trường `FFMPEG_DIR` + `ORT_LIB_LOCATION` theo hướng dẫn trong `.github/workflows/ci.yml`).*

### Lưu ý quan trọng về GitHub Actions
1. **ONNX Runtime NuGet (`scripts/ci/deps.lock`):** Repo `microsoft/onnxruntime` trên GitHub từng bị ẩn trả về 404, nên dự án đã chuyển sang tải gói `.nupkg` chính thức có chữ ký của Microsoft từ `api.nuget.org` (`onnxruntime-1.28.0` và `onnxruntime-1.23.2`), giải nén bằng `[System.IO.Compression.ZipFile]::ExtractToDirectory` trên Windows để không vướng ký tự `[]` của `[Content_Types].xml`.
2. **Hạn mức máy ảo macOS khi đẩy Release:** Workflow `Release` (`release.yml`) tự gọi lại cả `ci.yml` và `mobile.yml` bên trong nó. Khi đẩy tag `v*`, tránh chạy song song thêm nhiều lượt `main` dư thừa để không chạm trần 5 máy ảo macOS miễn phí của GitHub.
3. **Android Smoke Vulkan (`mobile.yml`):** Ở dòng 294 của `.github/workflows/mobile.yml`, matrix đã được cấu hình thành `api: [35]` để tương thích hoàn toàn với Vulkan của Slint 1.18 trên trình giả lập Android 15, giúp bước `Publish release` tự động xuất bản Release trọn vẹn.

---

## 5. Gợi ý hướng phát triển tiếp theo (Roadmap gợi mở)

1. **Thanh công cụ AI Copilot nổi trực tiếp trên cửa sổ chính (`ui/*.slint`):** Tách riêng một thanh lệnh nhanh `Ctrl+K` / nút **NKI Copilot** trên thanh header (thay vì dùng chung ô nhập văn bản của bảng Captions) để gõ lệnh AI ở bất kỳ đâu.
2. **Giao diện Transcript tương tác hai chiều:** Hiển thị danh sách các từ `TranscriptWord` thành từng thẻ chữ có highlight theo vị trí kim phát (`playhead`); bấm vào từ nào tua ngay video tới mili-giây đó và bôi đen xóa trực tiếp trên mặt chữ.
3. **Kết nối trực tiếp với `F:\Project\Chill Automation`:** Thêm nút *"Mở trong Chill Studio"* bên phía `Chill Automation` gọi thẳng `chillstudio-cli from-manifest` rồi mở dự án vừa tạo trong cửa sổ `chillstudio.exe`.
