# Antigravity Custom Theme Mod — Tawa Rust Edition

Trình tùy biến giao diện nền động, màn hình khởi động và hiệu ứng kính mờ dựng sẵn cho **Antigravity** mà không can thiệp vào tệp cài đặt gốc (`app.asar`) của ứng dụng. Phiên bản **Tawa Rust Edition** thay thế hoàn toàn daemon Node.js, trình đóng gói Python và script VBS bằng hai tệp thực thi native (`agy-theme.exe` và `agy-theme-daemon.exe`) dùng bộ nhớ thấp và nạp tài nguyên theo nhu cầu (**Lazy HTTP**).

![Minh họa giao diện Antigravity Custom Theme](docs/demo.webp)

> Mã nguồn này được phát triển và mở rộng dựa trên dự án mã nguồn mở [antigravity-custom-theme-skill](https://github.com/giakiet22102006/antigravity-custom-theme-skill) (giấy phép MIT).

---

## Giới thiệu kiến trúc

Hệ thống vận hành theo mô hình hai lớp tách biệt nhằm giữ ổn định khi Antigravity cập nhật phiên bản mới:

1. **Daemon nền & HTTP Media Server Rust (`src/daemon.rs`, `src/media.rs`, `agy-theme-daemon.exe`):**
   - Biên dịch với `windows_subsystem = "windows"` nên chạy ngầm không cửa sổ console, không cần `Node.js`, `Python` hay `wscript.exe`.
   - Tự động dò tệp `DevToolsActivePort` của Antigravity, chỉ gắn vào các trang giao diện hợp lệ (`https://127.0.0.1:*`, `workbench`, `launchpad`) và chặn chặt mọi dev server HTTP cục bộ (`http://127.0.0.1:*`, `http://localhost:*`, `http://[::1]*` kể cả khi URL chứa `workbench`/`launchpad`).
   - Bật `Page.setBypassCSP({ enabled: true })`, bỏ `Runtime.enable` để giảm giữ tham chiếu heap V8, dọn `Page.removeScriptToEvaluateOnNewDocument` cũ trước khi nạp lại và tránh inject kép trên `Page.frameNavigated`.
   - Mở HTTP Media Server cục bộ bằng `std::net::TcpListener` (blocking `accept()`, giới hạn tối đa 32 kết nối đồng thời) trên `127.0.0.1:47821` (hoặc `AGY_MEDIA_PORT`) phục vụ `/assets/*`, `/user_media/*` và `/engine/*.js` theo luồng 64 KiB, hỗ trợ `Range 206` cho video, `ETag` / `If-None-Match` (`304 Not Modified`) và `Cache-Control: public, max-age=86400`.
   - **Bảo mật API cục bộ:** Các endpoint `/user_media_list`, `POST /upload` (whitelist đuôi ảnh/video/audio, băm MD5 theo luồng 64 KiB chống trùng) và `POST /delete_media` bắt buộc xác thực token theo phiên (`X-Agy-Token` sinh ngẫu nhiên khi khởi động daemon) và kiểm tra `Origin` chặt (chặn mọi origin web bên ngoài thay vì `CORS: *`).
   - Theo dõi `dist/theme_payload.js` theo cặp `(modified, len)` để hot-reload đúng lúc, lưu thiết lập qua `Runtime.addBinding` (`agySaveThemeConfig`) với khóa `Mutex` + ghi file atomic tên tạm duy nhất vào `theme_config.json` và đồng bộ delta (`skipSave: true`) giữa các cửa sổ.

2. **Bộ máy giao diện runtime (`engine/core.js` + 3 module lazy) & Trình đóng gói Lazy HTTP (`src/builder.rs`):**
   - `agy-theme build` trộn `themes/themes.json` + `engine/core.js` thành `dist/theme_payload.js` siêu gọn (**~105 KB**, nén an toàn bảo toàn template literal & regex), đồng thời xuất 3 module nguội (`dist/studio.js`, `dist/boot.js`, `dist/reveal.js`) để tải lười qua `/engine/*.js?v=<build_ver>`.
   - Chỉ nhúng nội tuyến các SVG nhỏ; toàn bộ ảnh nền, video MP4, starfield, icon, voice và 3 subset phông Mali WOFF2 được giữ làm đường dẫn tương đối để tải theo nhu cầu qua HTTP Media Server.
   - `engine/core.js` duy trì **0 `:has()`** toàn cục và **0 live `backdrop-filter: blur(...)`** toàn cục, tách `<style id="antigravity-custom-theme-metrics">` riêng, cache state trong RAM (`__AGY_STATE_CACHE__`), cache phần tử câu chào (`__AGY_GREETING_EL__`), dùng `ResizeObserver` thay cho polling trong `tick()`, dùng `blob:` URL kèm LRU revoke, tạm dừng `<video>` khi `document.hidden`, và pre-bake lớp kính mờ trên canvas offscreen (`syncPrebakedGlass`).

---

## Tính năng chính

- **Chế độ nền Ảnh tĩnh và Video động tách biệt:** Quản lý riêng danh sách ảnh tĩnh và video đã tải lên; tự động lưu lịch sử mỗi khi chọn tệp mới, hỗ trợ xem trước và xóa trực tiếp từng mục khỏi ổ cứng. Khi tải video qua Theme Studio hoặc thả `.mp4`/`.webm`/`.mov` vào `themes/user_media/`, video sẽ tự động đặt làm hình nền động mặc định mỗi lần mở Antigravity.
- **Preset mặc định duy nhất — `Jinx Live`:** Bảng màu Neon Xanh Cyan (`#38bdf8`) & Hồng Magenta (`#f43f8e`) kiểu Jinx/Arcane, trỏ mặc định tới tệp video cục bộ `themes/assets/jinx-bg.mp4` (tự dự phòng nền gradient `pureBg` nếu chưa chép video, và được `.gitignore` để không phình Git).
- **Bộ phông chữ công nghệ + Graffiti ngoại tuyến (hỗ trợ đầy đủ tiếng Việt):** Toàn bộ giao diện UI/sidebar/chat/Studio sử dụng phông công nghệ vát cạnh **Chakra Petch** (`400/500/600/700`, vẫn giữ monospace cho khối code/Monaco Editor), kết hợp phông Graffiti đường phố **Sedgwick Ave Display** cho Boot HUD `JOIN FEAR` và câu chào màn hình trống — tất cả nạp lười ngoại tuyến qua Local HTTP Media Server (`/assets/fonts/*.woff2`).
- **Thẻ `Usage` ở sidebar đồng bộ kính trong suốt:** Tự động nhận diện hộp `Usage` của Antigravity (`syncSidebarUsageCard()`, 0 `:has()`, 0 live `backdrop-filter`), phủ nền trong suốt ăn khớp theme hiện tại và giữ khoảng cách không đè lên nút **Custom theme**.
- **Hiệu ứng vẽ nét và loang màu (Sketch Reveal):** Trích xuất đường nét trực tiếp từ khung hình video hoặc ảnh nền hiện tại qua thuật toán biên cạnh đa kênh màu kết hợp làm mượt đường cong (nạp lười qua `engine/reveal.js`).
- **Màn hình khởi động (`JOIN FEAR` Boot HUD — im lặng 100%):** Giao diện khởi động Starfield mang thương hiệu **FEAR** (`JOIN FEAR` / `FEAR-01`), có thể bật/tắt hoặc phát lại từ bảng cài đặt (nạp lười qua `engine/boot.js`). Đã gỡ bỏ hoàn toàn mọi voice và âm thanh hệ thống.
- **Câu chào tùy chỉnh (Custom Greeting):** Cho phép tự soạn danh sách câu chào ngẫu nhiên hiển thị trên màn hình hội thoại trống bằng phông chữ Graffiti nổi bật.
- **Tùy biến khung chat và ảnh đại diện:** Thay đổi khung nhập liệu, bong bóng tin nhắn, ảnh đại diện User/Agent (tự nén WebP), độ tối nền và độ mờ kính (nạp lười qua `engine/studio.js`).

---

## Yêu cầu hệ thống & Lưu ý bảo mật

- **Antigravity** đang hoạt động với cổng gỡ lỗi CDP (`DevToolsActivePort`; lệnh `install` trên Windows tự động gắn cờ `--remote-debugging-port=0` vào shortcut nếu thiếu; trên macOS/Linux cần khởi chạy Antigravity kèm cờ `--remote-debugging-port=0`).
- **Lưu ý bảo mật:** Cơ chế mod không xâm lấn dựa trên `--remote-debugging-port=0` (chỉ lắng nghe loopback `127.0.0.1`). Vì bất kỳ tiến trình nội bộ nào cùng tài khoản người dùng đều có thể kết nối cổng gỡ lỗi cục bộ của Chromium/Electron, chỉ nên sử dụng trên máy cá nhân tin cậy. Riêng Local HTTP Media Server đã được khóa bằng token phiên ngẫu nhiên (`X-Agy-Token`), giới hạn `Origin` loopback và whitelist phần mở rộng khi upload.
- **Để chạy trực tiếp trên Windows / macOS / Linux:** Chỉ cần binary trong `target/release/` (`agy-theme` + `agy-theme-daemon`) — **không cần Node.js hay Python khi vận hành**.
- **Chỉ cần Rust toolchain (`cargo` / `rustc`) khi tự biên dịch lại từ mã nguồn.**

---

## Hướng dẫn cài đặt và sử dụng

### Cách nhanh nhất trên Windows: Launcher tương tác

Chạy trực tiếp tệp **`agy-theme.bat`** ở thư mục gốc (hoặc gọi từ PowerShell):

```powershell
.\agy-theme.bat install
```

Nếu chưa có binary trong `target/release/`, `agy-theme.bat` sẽ tự chạy `cargo build --release` ở lần đầu rồi mở menu hoặc thực thi lệnh tương ứng.

### Cài đặt qua script / CLI trực tiếp

1. **Biên dịch bản Release (nếu tự build từ mã nguồn):**

```powershell
cargo build --release
```

2. **Đóng gói `dist/theme_payload.js` và các module lazy (Lazy HTTP):**

```powershell
.\target\release\agy-theme.exe build
```

3. **Cài đặt tự khởi động và bật daemon nền:**

- **Trên Windows (PowerShell):**

```powershell
powershell -ExecutionPolicy Bypass -File ".\scripts\install-win.ps1"
```

Lệnh trên gọi `agy-theme.exe install`: gắn cờ `--remote-debugging-port=0` vào shortcut Antigravity nếu thiếu, đăng ký Windows Scheduled Task `AntigravityCustomTheme` (chạy `agy-theme-daemon.exe` khi đăng nhập, có fallback Startup `.lnk` nếu thiếu quyền), đồng thời dọn `silent-start.vbs` cũ.

- **Trên macOS / Linux (Bash):**

```bash
bash scripts/install-unix.sh
```

Hỗ trợ `install` (LaunchAgent trên macOS / `systemd --user` trên Linux), `--foreground`, `stop`, `status` và `uninstall`.

4. **Kiểm tra trạng thái daemon, RAM và live CDP:**

```powershell
.\target\release\agy-theme.exe status
.\target\release\agy-theme.exe verify
.\target\release\agy-theme.exe themes
```

Kết quả đạt yêu cầu của `verify` sẽ báo `PASS` kèm `themeActive: true`, `hasSelectorCount: 0`, `hasLiveBlurRule: false`, `settingsTriggerPresent: true` và `composerPresent: true`. Để mở bảng tùy chỉnh trong Antigravity, bấm mục **Custom theme** ở thanh bên trái.

---

## Gỡ cài đặt

Để dừng daemon nền, gỡ Scheduled Task / LaunchAgent / systemd service và khôi phục giao diện mặc định trên các cửa sổ Antigravity đang mở:

```powershell
.\target\release\agy-theme.exe uninstall
```

---

## Đối chứng hiệu năng thực tế (Node/Python cũ vs Rust Edition đã tối ưu)

| Hạng mục đo | Trước nâng cấp (Node/Python) | Sau tối ưu (Rust Edition + Lazy Split) | Mức cải thiện |
| :--- | :--- | :--- | :--- |
| **Working Set RAM daemon** | `60.71 – 63.06 MB` | **`0.48 – 1.64 MB`** | Giảm **~38× – 120×** |
| **Private Memory daemon** | `80.68 – 86.42 MB` | **`0.94 – 1.34 MB`** | Giảm **~64× – 90×** |
| **Idle CPU (5s delta)** | Node event loop + `fs.watch` | **`0.0000s`** (blocking `accept()`) | Không wake-up thừa |
| **`dist/theme_payload.js`** | `1,786,039 bytes` (`1,744.2 KB`) | **`~105 KB`** (3 module lazy riêng) | Giảm **~16.5×** |
| **Thời gian build payload** | Python script + Pillow | **`~2 ms`** (release) | Tức thì |
| **`<style>` active (`styleBytes`)** | `53,020 bytes` | **`17,633 bytes`** (`+204 B` metrics) | Giảm **66.7%** |
| **CSS `:has()` toàn cục** | `7` rules | **`0`** (`hasSelectorCount: 0`) | Loại bỏ **100%** |
| **Live `backdrop-filter: blur()`** | `1` (`blur(10px)` ở modal) | **`0`** (`hasLiveBlurRule: false`) | Loại bỏ **100%** |
| **Kiểm thử tự động (`cargo test`)** | - | **`22/22` PASS (`0` clippy warning)** | Bảo vệ hồi quy |

---

## Cấu trúc thư mục

```text
.
├── src/
│   ├── lib.rs                 # Thư viện agy_theme và UTC timestamp helper
│   ├── main.rs                # CLI agy-theme (build, daemon, start, stop, status, install, uninstall, verify, themes)
│   ├── bin/daemon.rs          # Binary chạy ngầm không cửa sổ agy-theme-daemon
│   ├── builder.rs             # Trình đóng gói Lazy HTTP payload + compactor an toàn cho template literal/regex
│   ├── media.rs               # HTTP Media Server thuần std::net (Range 206, token phiên, Origin CORS, MD5 64 KiB, giới hạn 32 kết nối)
│   ├── daemon.rs              # Vòng lặp quản lý CDP sessions, watch file theo (mtime, size), delta sync
│   ├── cdp.rs                 # HTTP /json, filter chặt target Antigravity, evaluate_once, verify_live
│   ├── ws.rs                  # RFC 6455 WebSocket client thuần Rust (SHA-1 + masked frame 8 KiB)
│   ├── config.rs              # Đọc/ghép atomic có Mutex cho theme_config.json và xoay vòng daemon.log
│   ├── installer.rs           # Cài/gỡ Task Scheduler, shortcut CDP flag, LaunchAgent / systemd
│   ├── md5.rs                 # RFC 1321 MD5 thuần Rust đọc luồng 64 KiB
│   ├── paths.rs               # Tự dò root, DevToolsActivePort và sibling binaries
│   └── sys.rs                 # Win32 / Unix PID, setsid detached spawn, memory stats, working-set trim
├── tests/
│   └── integration_tests.rs   # Integration test CLI, Lazy HTTP builder, HTTP bảo mật/Range/upload/delete, CDP, config/MD5
├── engine/
│   ├── core.js                # Nhân giao diện runtime (0 :has(), 0 live blur, pre-baked glass, DOM observer)
│   ├── studio.js              # Modal Theme Studio (nạp lười qua /engine/studio.js)
│   ├── boot.js                # Boot HUD Starfield JOIN FEAR (nạp lười qua /engine/boot.js)
│   └── reveal.js              # Sketch Bloom Reveal v2 (nạp lười qua /engine/reveal.js)
├── scripts/
│   ├── install-win.ps1        # Wrapper PowerShell gọi target/release/agy-theme.exe install
│   └── install-unix.sh        # Wrapper Bash cho macOS / Linux
├── themes/
│   ├── themes.json            # Khai báo 4 preset giao diện mặc định
│   ├── assets/                # Poster WebP, icon, starfield và phông chữ Mali WOFF2
│   └── user_media/            # Video nền động, ảnh và âm thanh người dùng tải lên hoặc thả trực tiếp
├── docs/
│   └── demo.webp              # Ảnh động minh họa giao diện cho README
├── references/
│   └── theme-schema.md        # Tài liệu cấu trúc dữ liệu themes.json
├── agy-theme.bat              # Trình khởi chạy & menu CLI nhanh trên Windows
├── Cargo.toml                 # Khai báo crate agy-theme & cấu hình release LTO/opt-level="s"
├── SKILL.md                   # Đặc tả cấu trúc Skill
└── LICENSE                    # Giấy phép MIT
```

---

## Giấy phép

Phát hành theo giấy phép **MIT** — xem chi tiết trong tệp [LICENSE](LICENSE).
