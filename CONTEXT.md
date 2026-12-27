# CONTEXT — Chill Studio (NKI Edition)

Tóm tắt nhanh để bắt đầu phiên làm việc mới. Chi tiết đầy đủ: [`overview.md`](overview.md).

_Cập nhật: 2026-12-27_

## Trạng thái hiện tại

- **Phiên bản:** `0.2.9` (`src/Cargo.toml`)
- **Bản chuẩn:** `origin/main` trên GitHub — `https://github.com/PrimiasArt/ChillStudio.git`
  - Commit đầu nhánh: `18ab1f4 fix(v0.2.9): align default 4-track max_row test assertion and ClipKey copy` (2026-12-06)
- **Thư mục trên máy này:** `D:\PJ\Project\Chill Studio`
  (`overview.md` vẫn ghi `F:\Project\Chill Studio` — đó là đường dẫn của máy khác.)
- **Bản nháp cũ trên máy (16–18/11/2026)** đã được cất vào `git stash` và **không dùng nữa**:
  `stash@{0}: backup local truoc khi dong bo v0.2.9 (2026-12-27)`.
  Khi chắc chắn không cần nữa thì xóa bằng `git stash drop stash@{0}`.

## Công nghệ

Rust 1.93 (Edition 2024) · Slint 1.18.1 + Skia · wgpu 30 · FFmpeg 8.1.3 · ONNX Runtime 1.28 · whisper-rs · sherpa-onnx.
Cargo workspace nằm ở **`src/`**, không phải thư mục gốc của repo.

## Bản đồ crate (`src/crates/`)

| Crate | Vai trò |
| :--- | :--- |
| `chillstudio-core` | Kiểu cơ sở: `Frame`, `Rational`, `FrameRate` |
| `chillstudio-media` | Đọc/ghi qua FFmpeg (`Decoder`, `Encoder`, `Prefetcher`) |
| `chillstudio-effects` | 325 gói hiệu ứng WGSL/âm thanh trong `packages/chillstudio.*` |
| `chillstudio-text` | Dàn trang và vẽ chữ (curved text, glow) |
| `chillstudio-vision` | ONNX: tách người, matting, cutout, SAM |
| `chillstudio-render` | Ghép khung hình CPU/GPU (`WgpuCompositor`) |
| `chillstudio-export` | `flatten` timeline → H.264/HEVC/AV1 |
| `chillstudio-project` | Mô hình dữ liệu, `Command`, `Editor` (undo/redo), `smart.rs` |
| `chillstudio-speech` | Whisper offline, TTS Kokoro/Chatterbox |
| `chillstudio-host` | `Session`, lưu/mở dự án, copilot, reframe, sfx, tracker |
| `chillstudio-api` / `-server` / `-cli` | JSON-RPC 2.0, TCP `127.0.0.1:7420` / gRPC, CLI |
| `chillstudio` / `-android` | App Slint (`src/studio.rs`, `src/panes/`, `ui/*.slint`, 25 locale) / APK |

## Quy tắc bắt buộc

1. Mọi thay đổi `Project` đều phải đi qua `Command` (`Editor::apply`, `Command::Batch`, `Session::apply_within` + `end_gesture`).
2. CI chạy `cargo clippy --workspace --all-targets -- -D warnings` với `missing_docs`, nên mọi item `pub` trong crate thư viện phải có `///`.
3. Khóa dịch mới phải thêm vào đủ 25 file `src/crates/chillstudio/locales/*.json`, sau đó chạy `scripts/locales.py --check`.
4. Không đụng vào `src/Cargo.lock` nếu không cần.

## Kiểm tra trên máy này

Máy chưa cài `cargo`/`rustc`, nên việc build và chạy test diễn ra trên GitHub Actions (`.github/workflows/ci.yml`). Trên máy chỉ chạy được:

```powershell
& "C:\Users\nguye\.local\bin\python3.14.exe" scripts/locales.py --check
& "C:\Users\nguye\.local\bin\python3.14.exe" scripts/models.py --check
```

Muốn build trên máy thì cần cài rustup (MSVC) và đặt `FFMPEG_DIR` + `ORT_LIB_LOCATION` theo `ci.yml`. Sau đó dùng skill `run-chillstudio`.

## Quy trình đồng bộ

- Trước khi làm việc: `git fetch origin` rồi so sánh `main` với `origin/main` (`git rev-list --left-right --count main...origin/main`).
- Không push đè lên `main` khi máy đang chậm hơn GitHub.
- Release: đẩy tag `v*` (`release.yml` sẽ tự gọi `ci.yml` + `mobile.yml`). Tránh chạy song song nhiều lượt vì giới hạn máy ảo macOS.

## Hướng tiếp theo (từ `overview.md` §5)

1. Thanh lệnh AI Copilot `Ctrl+K` trên header.
2. Transcript tương tác hai chiều (phần word-chip studio đã có trong v0.2.9).
3. Nút "Mở trong Chill Studio" từ dự án Chill Automation (`chillstudio-cli from-manifest`).
