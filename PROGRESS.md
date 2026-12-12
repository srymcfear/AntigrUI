# PROGRESS — Antigravity Custom Theme Engine (Tawa Rust Edition)

## Phase Hiện Tại: **P10 — Auto-Heal Shortcuts After Antigravity Update & Stale CDP Port Resilience (HOÀN TẤT 100%)**

| Phase | Trạng Thái | Commit Hash | Bằng Chứng Nghiệm Thu |
| :--- | :--- | :--- | :--- |
| P0 Scaffold & Media Dedup | 🟢 Hoàn tất | `ba66a86` | `AGENTS.md`, `DECISIONS.md`, `PROGRESS.md`, `.gitignore` (`target/`, `*.exe`, `*.pdb`); xóa 6 MP4 trùng MD5 thu hồi `50,940,452 bytes` (`48.58 MB`), còn `10/10` file tham chiếu nguyên vẹn, `0` bản trùng lặp. |
| P1 `engine/core.js` Perf, FPS & DOM Fixes | 🟢 Hoàn tất | `c026887` | Static audit `engine/core.js` (`4,727` dòng, `221,608 bytes`): `0` `:has()`, `0` `backdrop-filter: blur(...)`, `node --check` PASS. Build `dist/theme_payload.js` (`1744.2 KB`) + hot-reload vào Antigravity thật, `node scripts/verify_cdp.js` PASS `1/1`: `styleBytes` giảm `53,020` → `22,610 bytes`, `hasSelectorCount: 0`, `hasLiveBlurRule: false`, `styleHasLiveBlur: false`, `modalHasLiveBlur: false`, `settingsTriggerPresent: true`, `composerPresent: true`. |
| P2 Rust Core (`builder`, `cdp`, `ws`, `config`, `sys`, `paths`, `md5`) | 🟢 Hoàn tất | `58c9e83` | `cargo test -- --nocapture` biên dịch sạch 0 warning (`2.18s`), **12 passed; 0 failed** (`0.07s`): RFC 1321 + streaming MD5 64 KiB, atomic config merge, Win32 PID/memory/trim, RFC 6455 WS loopback fragment+ping/pong, CDP filter chặn `http://127.0.0.1:8787` & `8789`, Lazy HTTP builder biên dịch **4 theme** thành `285,252 bytes` (`278.6 KB`, giảm 6.26× so với `1,786,039 bytes`) trong **`4 ms`** và `node --check` PASS. |
| P3 Rust Media Server, `daemon`, `installer`, CLI & Launcher | 🟢 Hoàn tất | `071beb6` | Viết `src/media.rs` (streaming `Range 206`, `/assets/*`, `/user_media/*`, `/user_media_list`, `/upload` 64 KiB MD5 dedup, `/delete_media`), `src/daemon.rs`, `src/bin/daemon.rs`, `src/installer.rs`, `src/main.rs`, `agy-theme.bat`, `scripts/install-win.ps1`, `scripts/install-unix.sh`. `cargo test` **0 warning, 14 passed; 0 failed** (`0.11s`); `cargo build` (`0.90s`) PASS; CLI `agy-theme --help`, `themes`, `status` PASS (`CDP port 53262 active`, Node `PID 16072` giữ nguyên). |
| P4 Release Build, Cutover, Live CDP Verify & Cleanup (Cổng G3) | 🟢 Hoàn tất | `92c089c` | `tests/integration_tests.rs` (6 tests), `cargo test` `20/20` PASS, `cargo build --release` 0 warning, cutover Node `PID 16072` → Rust daemon, Task Scheduler `AntigravityCustomTheme`, xóa legacy Node/Python/VBS. |
| P5 Zero-Tradeoff Perf, CPU, RAM & ROM Optimization (D9–D11) | 🟢 Hoàn tất | `4b84665` | Tách 3 lazy JS (`studio.js`, `boot.js`, `reveal.js`), Lazy HTTP font Mali, `compact_js`; `getState()` RAM cache, `<style id="antigravity-custom-theme-metrics">`, `canvas.toBlob()` + `__AGY_BLUR_GEN__`, `scheduleTick` `180ms` throttle; blocking `MediaServer::accept()` (`5s Idle CPU = 0.0000s`). |
| P6 Security, Reliability, Cross-Platform & Lint Hardening (D12–D14) | 🟢 Hoàn tất | `d095494` | Token phiên `X-Agy-Token` + `Origin` allowlist + upload extension whitelist (`415`) + giới hạn 32 request (`503`) ở `MediaServer`; `Mutex` + unique `.tmp` cho `save_config_merge`; `compact_js` bảo toàn template literal/regex; chống inject kép `Page.frameNavigated`; siết filter CDP; hoàn thiện `setsid`/systemd/plist Unix; đồng bộ `README.md`/`AGENTS.md`. |
| P7 Remove Sample MP4s, ETag/304, O(1) Greeting Cache & Poison-Safe Locks (D15) | 🟢 Hoàn tất | `e2c20d3` | Loại bỏ hoàn toàn `wallpapergeminichan.mp4` & `furina-bg.mp4` (20.8 MB) khỏi Git history và `themes.json` (dùng ảnh WebP nhẹ mặc định), fallback poster WebP ở `engine/core.js`, cache `__AGY_GREETING_EL__` trong `syncEmptyGreeting`, `ETag` + `304 Not Modified` ở `serve_file`, bỏ toàn bộ `.lock().unwrap()` runtime. `cargo test` **22/22 PASS**, `cargo clippy --all-targets -- -D warnings` **0 warning**, `node --check` 4/4 PASS. |
| P8 FEAR Boot HUD, Sidebar Usage Glass, Drop-In Default Video & Clean Audio (D16) | 🟢 Hoàn tất | `8475fc9` | Đổi Boot HUD sang **JOIN FEAR** / `FEAR-01`; xóa 5 file Tawa `.mp3` mặc định (giữ `themes/user_media/.gitkeep`, 0 lỗi 404); tự kích hoạt video trong `themes/user_media/` làm nền động mặc định; thêm `syncSidebarUsageCard()` + CSS trong suốt (0 `:has()`, 0 live `backdrop-filter`) chống đè `#agy-custom-theme-sidebar-btn`. |
| P9 Silent Engine, Jinx Live Default (`jinx-bg.mp4`) & Tech/Graffiti Fonts (D17) | 🟢 Hoàn tất | `28dac89` | Xóa sạch 100% voice & WebAudio beep (`core.js`, `studio.js`, `boot.js`); tinh gọn `themes.json` còn 1 preset duy nhất `Jinx Live` (`assets/jinx-bg.mp4` + Neon Cyan/Magenta, xóa ảnh/font cũ); tích hợp ngoại tuyến **Chakra Petch** (UI công nghệ) + **Sedgwick Ave Display** (Graffiti cho Boot HUD & câu chào, hỗ trợ tiếng Việt). |
| P10 Auto-Heal Shortcuts After Antigravity Update & Stale CDP Resilience (D18) | 🟢 Hoàn tất | P10 | Chọn `DevToolsActivePort` mới nhất (`src/paths.rs`); thêm `find_antigravity_pids()` không spawn tiến trình con (`src/sys.rs`), bộ lọc `.lnk` theo `(mtime, len)` + healer ẩn `CREATE_NO_WINDOW` cho thư mục user (`src/installer.rs`), thăm dò live `/json` + quét `+3s/+10s/15s` + chẩn đoán sau `6s` (`src/daemon.rs`), và `status` báo đúng cổng treo. `cargo test` **27/27 PASS** (`20` unit + `7` integration), `cargo clippy --all-targets -- -D warnings` **0 warning**, `cargo clippy --target x86_64-pc-windows-gnu --lib --bins -- -D warnings` **0 warning**. |

## Bảng Đối Chứng Thực Tế Trước – Sau (Baseline P0 → P5)

| Hạng mục đo | Baseline P0 (Node + Python) | Sau P4 (Rust Edition) | Sau P5 (Zero-Tradeoff Optimized) |
| :--- | :--- | :--- | :--- |
| **Working Set RAM daemon** | `60.71 MB` (P0) / `63.06 MB` (Pre-P4) | `1.62 – 1.64 MB` (`PID 21220`) | **`0.48 – 1.07 MB`** (`PID 16880`) |
| **Private Memory daemon** | `80.68 MB` (P0) / `86.42 MB` (Pre-P4) | `0.95 – 1.34 MB` | **`0.94 – 1.15 MB`** |
| **Idle CPU (5s delta)** | Node event loop + `fs.watch` | `0.76s` tổng (50 wakeups/s) | **`0.0000s`** (blocking `accept()`) |
| **`dist/theme_payload.js`** | `1,777,213 bytes` (`1,735.6 KB`) | `285,252 bytes` (`278.6 KB`) | **`98,960 bytes` (`96.6 KB`, giảm 18×)** |
| **Thời gian build payload** | Python (`scripts/build_payload.py`) | `1 ms` | **`2 ms`** (compacting 4 file JS) |
| **`<style>` active (`styleBytes`)** | `53,020 bytes` | `22,610 bytes` | **`17,633 bytes`** (`+204 B` metrics, `0` inline `--agy-*`) |
| **Rule `:has()` / Live Blur** | `7` `:has()`, `1` modal blur | `0` `:has()`, `0` live blur | **`0` `:has()`, `0` live blur** |
| **Ảnh nền & ROM `user_media/`** | `4204×2880` PNG, `16` file (`74.4 MB`) | `4204×2880` PNG, `10` file (`25.84 MB`) | **`2560×1754` WebP, `8` file (`5.65 MB`)** |
| **ROM `target/`** | - | `target/debug` + `target/release` | **`target/release` only (thu hồi `231.36 MB`)** |

## Số Liệu Nền (Baseline 2026-11-25)
- **Toolchain máy thật:** `rustc 1.96.0` (`x86_64-pc-windows-gnu`), `cargo 1.96.0`, `gcc.exe` + `lld.exe` (MSYS2 UCRT64).
- **Node daemon (`PID 16072`):** Working Set `60.71 MB` (P0) / `63.06 MB` (Pre-P4), Private RAM `80.68 MB` (P0) / `86.42 MB` (Pre-P4).
- **Bundle & Runtime gốc:** `dist/theme_payload.js` = `1,777,213 bytes` (P0) / `1,786,039 bytes` (P1); `engine/core.js` = `4,498` dòng (`213,011 bytes`), `7` rule `:has()`, `1` live `backdrop-filter: blur(10px)` ở modal, `9` `getBoundingClientRect()`, `skipSave: 0`; `<style id="antigravity-custom-theme-active">` = `53,020 bytes`.
- **Live DOM Recon:** `.bg-sidebar` khớp phần tử `#0` (`w:1683, h:30, spanCount:0`) trước `#2` (`w:256, h:884, hasCustomizations:true`); nút `Customizations` nằm trong `[data-testid="sidebar-navigation-items"]`.

## Việc Đã Hoàn Thành Ở Tất Cả Các Phase (P0 → P4)
- [x] **P0:** Khóa kiến trúc D1–D8 (`DECISIONS.md`), `.gitignore`, dọn 6 MP4 trùng MD5 (`48.58 MB`), dựng `AGENTS.md` + `PROGRESS.md`.
- [x] **P1:** Tối ưu `engine/core.js` đạt `0 :has()`, `0` live blur, `ResizeObserver`, `blob:` + LRU, debounce save/glass, sửa nút sidebar `[data-testid="sidebar-navigation-items"]`.
- [x] **P2:** Xây dựng crate Rust lõi (`builder`, `cdp`, `ws`, `config`, `sys`, `paths`, `md5`), unit test 12/12 PASS.
- [x] **P3:** Xây dựng `media.rs` (`Range 206`, MD5 64 KiB), `daemon.rs`, `bin/daemon.rs`, `installer.rs`, `main.rs`, `agy-theme.bat`, `scripts/install-win.ps1`, `scripts/install-unix.sh`.
- [x] **P4:** Thêm `tests/integration_tests.rs`, `cargo test` 20/20 PASS (0 warning), `cargo build --release` 0 warning, cutover Node -> Rust daemon (`PID 21220`, `1.62 MB WS`), verify live CDP & HTTP Media Server `47821` PASS 100%, xóa toàn bộ file Node/Python/VBS cũ và cập nhật tài liệu.

## Nhật Ký Handoff Giữa Các Phiên (5 Dòng Tiêu Chuẩn)
- **Phiên gần nhất hoàn tất:** Phase P10 — Auto-Heal Shortcuts After Antigravity Update & Stale CDP Port Resilience (D18) hoàn tất 100%.
- **Đã làm xong:** Cập nhật `resolve_port_file()` chọn `DevToolsActivePort` mới nhất; bổ sung `find_antigravity_pids()` không spawn tiến trình con (`K32EnumProcesses` + `QueryFullProcessImageNameW` / `/proc`), pre-filter `.lnk` theo `(mtime, len)` + healer `CREATE_NO_WINDOW` cho thư mục user (`Antigravity.exe` & Squirrel `Update.exe`), tích hợp thăm dò live `/json` + quét `+3s/+10s/15s` + chẩn đoán sau `6s` grace vào `daemon.rs`, và cập nhật `agy-theme status`.
- **File bị biến đổi:** `src/paths.rs`, `src/sys.rs`, `src/installer.rs`, `src/daemon.rs`, `tests/integration_tests.rs`, `DECISIONS.md`, `PROGRESS.md`, `README.md`.
- **Việc phiên tới cần làm ngay:** Khi Sensei duyệt đẩy `origin/main`, workflow `.github/workflows/release.yml` sẽ tự biên dịch `agy-theme.exe` & `agy-theme-daemon.exe` lên GitHub Releases; trên máy Windows chạy `scripts\install-win.ps1 -ForceDownload` để cập nhật 2 binary mới.
- **Cảnh báo rủi ro:** Đã kiểm chứng chéo toàn bộ Win32 FFI bằng `cargo clippy --target x86_64-pc-windows-gnu --lib --bins -- -D warnings` (0 warning), còn kiểm thử COM `WScript.Shell` trên `.lnk` thật cần chạy thực tế trên Windows sau khi Release CI hoàn tất.
