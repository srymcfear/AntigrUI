# AntigraUI — Antigravity Custom Theme Engine (FEAR Rust Edition)

Trình tùy biến giao diện nền động, màn hình khởi động **`JOIN FEAR`** và hiệu ứng kính mờ dựng sẵn cho **Antigravity** mà **không can thiệp vào tệp cài đặt gốc (`app.asar`)** của ứng dụng.

Dự án chạy bằng **2 binary Rust native siêu nhẹ** (`agy-theme` & `agy-theme-daemon`), không cần `Node.js` hay `Python` khi vận hành, tiêu thụ **~1 MB RAM**, **0% Idle CPU**, **im lặng 100% (không voice/âm thanh)** và nạp tài nguyên theo nhu cầu (**Lazy HTTP**).

> Mã nguồn kế thừa kiến trúc nền từ [antigravity-custom-theme-skill](https://github.com/giakiet22102006/antigravity-custom-theme-skill) (MIT) và [antigravity-custom-theme-mod](https://github.com/furinamikuvn/antigravity-custom-theme-mod), đã được tối ưu hóa toàn diện về bảo mật, hiệu năng .

---

## Mục lục

- [Tính năng nổi bật](#tính-năng-nổi-bật)
- [Yêu cầu hệ thống & Bảo mật](#yêu-cầu-hệ-thống--bảo-mật)
- [Hướng dẫn cài đặt cho người dùng](#hướng-dẫn-cài-đặt-cho-người-dùng)
  - [Windows (Tự tải binary build sẵn — KHÔNG cần cài Rust)](#windows-tự-tải-binary-build-sẵn--không-cần-cài-rust)
  - [macOS / Linux](#macos--linux)
  - [Thêm video nền mặc định (`jinx-bg.mp4`) hoặc media tùy chỉnh](#thêm-video-nền-mặc-định-jinx-bgmp4-hoặc-media-tùy-chỉnh)
  - [Đóng gói bản Portable `.zip` (tuỳ chọn cho máy không muốn cài Rust)](#đóng-gói-bản-portable-zip-tuỳ-chọn-cho-máy-không-muốn-cài-rust)
- [Bảng lệnh CLI (`agy-theme`)](#bảng-lệnh-cli-agy-theme)
- [Kiến trúc & Bảo mật cục bộ](#kiến-trúc--bảo-mật-cục-bộ)
- [Đối chứng hiệu năng thực tế](#đối-chứng-hiệu-năng-thực-tế)
- [Xử lý sự cố thường gặp](#xử-lý-sự-cố-thường-gặp)
- [Cấu trúc thư mục](#cấu-trúc-thư-mục)
- [Giấy phép](#giấy-phép)

---

## Tính năng nổi bật

- **Preset mặc định `Jinx Live` (Neon Cyan & Magenta):**
  - Bảng màu **Xanh Cyan (`#38bdf8`) + Hồng Magenta (`#f43f8e`)** trên nền kính tối obsidian.
  - Trỏ mặc định tới video nền động cục bộ `themes/assets/jinx-bg.mp4` (tự động hiển thị nền gradient neon `pureBg` mượt mà nếu máy chưa chép file video).
  - Tách biệt chế độ **Ảnh tĩnh** & **Video động**; hỗ trợ tải lên, xem trước, lưu lịch sử và xóa trực tiếp từ **Theme Studio**.
- **Bộ phông chữ Công nghệ + Graffiti ngoại tuyến (hỗ trợ đầy đủ dấu tiếng Việt):**
  - **Chakra Petch (`400 / 500 / 600 / 700`):** Font công nghệ vát cạnh góc 45° áp dụng cho toàn bộ giao diện UI, sidebar, chat, thẻ `Usage`, bảng cài đặt và nhãn HUD *(khối `pre`, `code` và Monaco Editor vẫn giữ nguyên monospace để đọc code sắc nét)*.
  - **Sedgwick Ave Display (`400`):** Font Graffiti đường phố cho tiêu đề Boot HUD **`JOIN FEAR`** và câu chào màn hình trống với ánh sáng neon Cyan/Magenta.
  - Toàn bộ bộ WOFF2 (`vi`, `latin-ext`, `latin`) được nạp lười ngoại tuyến qua Local HTTP Media Server (`/assets/fonts/*.woff2`), không phụ thuộc mạng ngoài.
- **Màn hình khởi động `JOIN FEAR` Boot HUD (Im lặng 100%):**
  - Hiệu ứng Starfield, scanline, vòng xác thực và nhận diện **`JOIN FEAR` / `FEAR-01`** nạp lười qua `engine/boot.js`.
  - Đã gỡ bỏ hoàn toàn mọi voice, file MP3 mặc định và âm thanh WebAudio beep.
- **Widget `Usage` ngay tại sidebar (trên nút `Settings`) & đồng bộ kính trong suốt:**
  - Hiển thị trực tiếp hộp **`Usage`** kính mờ trong suốt ngay phía trên nút **`Settings`** ở thanh bên trái (hỗ trợ thu gọn/mở rộng `▾`/`▴` và nút làm mới `↻`), **0 `:has()`**, **0 live `backdrop-filter`**.
  - Bấm vào hộp `Usage` để mở bảng **Settings → Usage/Models** của Antigravity và tự đồng bộ hạn mức thật (`Gemini Models`, `Claude and GPT models`, `Weekly limit`, `5h limit`, `Resets in ...`) kèm vòng tròn phần trăm màu lên sidebar.
- **Hiệu ứng vẽ nét → loang màu (`Sketch Reveal v2`):**
  - Trích xuất đường nét trực tiếp từ khung hình video hoặc ảnh nền hiện tại rồi loang màu mượt mà (nạp lười qua `engine/reveal.js`).
- **Tùy biến toàn diện qua Theme Studio (`engine/studio.js`):**
  - Mở trực tiếp từ nút **Custom theme** ngay dưới **Plugins** trên thanh bên trái hoặc trong Settings → Appearance.
  - Tùy chỉnh độ tối nền (**Dim**), độ mờ kính pre-baked (**Blur**), khung nhập liệu, bong bóng tin nhắn, ảnh đại diện User/Agent (tự nén WebP), danh sách câu chào riêng (Custom Greeting) và Export/Import JSON cấu hình.
- **Tối ưu GPU & FPS tuyệt đối:**
  - **0 `:has()`** và **0 live `backdrop-filter: blur(...)`** trên toàn bộ CSS runtime.
  - Pre-bake lớp kính mờ trên canvas offscreen (`syncPrebakedGlass`), tách `<style id="antigravity-custom-theme-metrics">` riêng, tự tạm dừng `<video>` khi cửa sổ ẩn (`document.hidden`), và cuộn ngang tự động cho bảng Markdown rộng.

---

## Yêu cầu hệ thống & Bảo mật

- **Ứng dụng:** [Antigravity](https://antigravity.google/) đã cài đặt trên Windows, macOS hoặc Linux.
- **Trên Windows (người dùng cuối):** **Không cần cài Rust, C++ Build Tools, Node.js hay Python.** Script cài đặt (`scripts\install-win.ps1` và `agy-theme.bat`) tự động tải sẵn 2 binary native (`agy-theme.exe` ~545 KB & `agy-theme-daemon.exe` ~427 KB) từ [GitHub Releases](https://github.com/srymcfear/AntigrUI/releases/latest).
- **Nếu muốn tự biên dịch từ mã nguồn (macOS/Linux hoặc nhà phát triển Windows):** Cần [Rust toolchain](https://rustup.rs/) (`cargo` / `rustc`; trên Windows dùng MSVC cần kèm Visual Studio C++ Build Tools).
- **Cơ chế hoạt động & Lưu ý bảo mật:**
  - Mod hoạt động không xâm lấn thông qua cờ `--remote-debugging-port=0` của Chromium/Electron (chỉ lắng nghe trên loopback `127.0.0.1`). Vì mọi tiến trình chạy cùng tài khoản hệ điều hành có thể truy cập cổng gỡ lỗi cục bộ này, chỉ nên sử dụng trên **máy cá nhân tin cậy**.
  - **Local HTTP Media Server (`127.0.0.1:47821`)** được khóa chặt bằng token phiên ngẫu nhiên 128-bit (`X-Agy-Token`), kiểm tra `Origin` nghiêm ngặt (chặn mọi trang web bên ngoài, không dùng `CORS: *`), giới hạn whitelist phần mở rộng khi upload (`415`) và giới hạn tối đa 32 kết nối đồng thời (`503`).

---

## Hướng dẫn cài đặt cho người dùng

### Windows (Tự tải binary build sẵn — KHÔNG cần cài Rust)

**Bước 1 — Tải mã nguồn từ GitHub:**
```powershell
git clone https://github.com/srymcfear/AntigrUI.git
cd AntigrUI
```
*(Hoặc tải trực tiếp ZIP của repo bằng nút **Code → Download ZIP** trên GitHub rồi giải nén.)*

**Bước 2 — *(Tuỳ chọn)* Đặt video nền động mặc định:**
Chép tệp video `.mp4` của bạn vào `themes\assets\jinx-bg.mp4` *(hoặc bỏ qua để dùng nền gradient neon mặc định rồi chọn ảnh/video sau trong Theme Studio)*.

**Bước 3 — Chạy cài đặt tự động (1 lệnh hoặc click đúp):**
- **Cách A — PowerShell (1 lệnh):**
  ```powershell
  powershell -ExecutionPolicy Bypass -File .\scripts\install-win.ps1
  ```
- **Cách B — Menu tương tác:** Click đúp tệp **`agy-theme.bat`** → bấm phím **`1`** (*Cài đặt & chạy ngầm tự động*).

Lệnh `install` sẽ tự động:
1. Dừng mọi tiến trình `agy-theme-daemon` cũ (nếu có) để tránh xung đột cổng/file.
2. **Tự tải sẵn** `agy-theme.exe` + `agy-theme-daemon.exe` từ [GitHub Releases](https://github.com/srymcfear/AntigrUI/releases/latest) vào `target\release\` *(chỉ build cục bộ khi máy có sẵn Rust và truyền `-ForceRebuild`)*.
3. Đóng gói `dist\theme_payload.js` và 3 module lazy (`studio.js`, `boot.js`, `reveal.js`).
4. Gắn cờ `--remote-debugging-port=0` vào shortcut Antigravity (Desktop / Start Menu) nếu thiếu.
5. Đăng ký Windows Scheduled Task **`AntigravityCustomTheme`** chạy ngầm không cửa sổ mỗi khi đăng nhập (fallback Startup `.lnk` nếu thiếu quyền) và bật daemon ngay.

**Bước 4 — Khởi động lại Antigravity & đồng bộ Usage:**
- Đóng hoàn toàn **Antigravity** (kể cả dưới khay hệ thống) rồi mở lại từ Desktop / Start Menu.
- Màn hình **`JOIN FEAR`** xuất hiện; nút **Custom theme** nằm ngay dưới **Plugins** và hộp **Usage** nằm ngay trên **Settings** (bấm vào hộp **Usage** 1 lần để mở bảng Usage của Antigravity và đồng bộ số liệu hạn mức thật lên sidebar).

> **Cập nhật phiên bản mới về sau trên Windows:**
> ```powershell
> git fetch origin
> git reset --hard origin/main
> powershell -ExecutionPolicy Bypass -File .\scripts\install-win.ps1 -ForceDownload
> ```
> *(Nếu bạn muốn tự biên dịch Rust tại máy thay vì tải binary dựng sẵn, cài Rust bằng `winget install --id Rustlang.Rustup -e` + Visual Studio C++ Build Tools, mở lại PowerShell rồi chạy `.\scripts\install-win.ps1 -ForceRebuild`.)*

---

### macOS / Linux

1. **Cài Rust (nếu chưa có):**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
2. **Tải mã nguồn & cài đặt:**
   ```bash
   git clone https://github.com/srymcfear/AntigrUI.git
   cd AntigrUI
   chmod +x scripts/install-unix.sh
   ./scripts/install-unix.sh install
   ```
- Lệnh trên tự biên dịch release, đăng ký **LaunchAgent** (macOS) hoặc **`systemd --user`** (Linux) và khởi chạy daemon nền.
- Khởi chạy Antigravity kèm cờ CDP:
  ```bash
  antigravity --remote-debugging-port=0
  ```
- Hỗ trợ thêm các chế độ: `./scripts/install-unix.sh [install|--foreground|stop|status|uninstall] [--no-startup] [--watch-themes]`.

---

### Thêm video nền mặc định (`jinx-bg.mp4`) hoặc media tùy chỉnh

Vì file video dung lượng lớn được `.gitignore` để giữ kho Git nhẹ:

- **Cách 1 (Video mặc định của preset `Jinx Live`):**
  Chép tệp video `.mp4` của bạn vào đường dẫn:
  ```text
  themes/assets/jinx-bg.mp4
  ```
  *(Tệp `themes/assets/*.mp4`, `*.webm`, `*.mov` đã được loại trừ khỏi Git nên không bao giờ bị xóa hay xung đột khi cập nhật.)*
- **Cách 2 (Thả trực tiếp video hoặc ảnh vào `themes/user_media/`):**
  Thả bất kỳ file `.mp4` / `.webm` / `.mov` (hoặc ảnh `.webp` / `.png` / `.jpg`) vào thư mục `themes/user_media/` rồi chọn trong Theme Studio.
- **Cách 3 (Chọn ngay trong giao diện Antigravity):**
  Mở **Custom theme** ở sidebar → bấm **Chọn Ảnh / Video** → chọn file trên máy; file được lưu chống trùng bằng MD5 vào `themes/user_media/` và ghi nhớ tự động vào `theme_config.json`.

---

### Đóng gói bản Portable `.zip` (tuỳ chọn cho máy không muốn cài Rust)

Nếu bạn muốn gửi bản đã build sẵn cho máy Windows khác không cần cài Rust:

1. Chạy `cargo build --release` trên máy đã cài Rust.
2. Nén thành 1 tệp `.zip` gồm: `agy-theme.bat`, `scripts\install-win.ps1`, `engine\`, `themes\` *(kèm `themes\assets\jinx-bg.mp4` nếu muốn)*, và chỉ **2 file** trong `target\release\`: `agy-theme.exe` + `agy-theme-daemon.exe`.
3. Người nhận chỉ cần giải nén → mở `agy-theme.bat` → bấm phím **`1`** → mở lại Antigravity.

---

## Bảng lệnh CLI (`agy-theme`)

Trên Windows gọi qua `.\agy-theme.bat <lệnh>` hoặc `.\target\release\agy-theme.exe <lệnh>`; trên macOS/Linux gọi `./target/release/agy-theme <lệnh>`:

| Lệnh | Mô tả |
| :--- | :--- |
| `install [--no-startup] [--watch-themes]` | Build payload, gắn cờ CDP vào shortcut (Windows), đăng ký tự khởi động và bật daemon nền. |
| `uninstall` | Dừng daemon nền, gỡ Scheduled Task / LaunchAgent / systemd và khôi phục giao diện mặc định của Antigravity. |
| `build [--themes <p>] [--engine <p>] [--out <p>]` | Biên dịch `themes/themes.json` + `engine/core.js` → `dist/theme_payload.js` và 3 module lazy (`studio.js`, `boot.js`, `reveal.js`). |
| `start [--watch-themes]` | Khởi chạy daemon nền không cửa sổ (`agy-theme-daemon`). |
| `stop` | Dừng daemon nền đang chạy. |
| `daemon [--watch-themes]` | Chạy daemon + HTTP Media Server ở foreground để xem log trực tiếp (`Ctrl+C` để dừng). |
| `status` | Xem PID daemon, RAM thực tế (Working Set / Private), trạng thái payload và cổng CDP đang hoạt động. |
| `verify` | Kiểm tra live CDP trực tiếp trên Antigravity (`themeActive`, `hasSelectorCount: 0`, `hasLiveBlurRule: false`, `settingsTriggerPresent`, `composerPresent`). |
| `themes` | Liệt kê các preset được khai báo trong `themes/themes.json`. |

**Biến môi trường hỗ trợ:**
- `AGY_MEDIA_PORT`: Đổi cổng Local HTTP Media Server (mặc định `47821`).
- `--root <dir>`: Chỉ định thư mục gốc repo thủ công (mặc định tự dò).

---

## Kiến trúc & Bảo mật cục bộ

Hệ thống tách thành hai lớp độc lập:

1. **Rust Daemon & Local HTTP Media Server (`src/daemon.rs`, `src/media.rs`, `agy-theme-daemon`):**
   - Dò `DevToolsActivePort`, chỉ gắn vào cửa sổ giao diện Antigravity hợp lệ (`https://127.0.0.1:*`, `workbench`, `launchpad`) và chặn chặt mọi dev server HTTP cục bộ (`http://127.0.0.1:*`, `http://localhost:*`, `http://[::1]*`).
   - Bật `Page.setBypassCSP({ enabled: true })`, không dùng `Runtime.enable`, dọn script inject cũ trước khi nạp mới và tránh inject kép khi điều hướng trang.
   - HTTP Media Server viết thuần `std::net::TcpListener` (blocking `accept()`, tối đa 32 kết nối đồng thời), streaming 64 KiB hỗ trợ `Range 206` cho video, `ETag` / `If-None-Match` (`304 Not Modified`) và `Cache-Control: public, max-age=86400`.
   - Các API `/user_media_list`, `POST /upload` (MD5 streaming 64 KiB chống trùng + whitelist đuôi tệp), `POST /delete_media` bắt buộc xác thực header `X-Agy-Token` và kiểm tra `Origin` chặt.
   - Ghi cấu hình `theme_config.json` qua `Runtime.addBinding` (`agySaveThemeConfig`) bằng khóa `Mutex` + ghi file tạm duy nhất theo `(pid, seq)` và đổi tên atomic; đồng bộ delta (`skipSave: true`) giữa nhiều cửa sổ.
2. **Runtime JS + Trình biên dịch Lazy HTTP (`engine/*.js`, `src/builder.rs`):**
   - `agy-theme build` nén an toàn (bảo toàn template literal & regex) tạo `dist/theme_payload.js` chỉ **`~116 KB`**, tách riêng 3 module nguội (`studio.js` `56 KB`, `boot.js` `30 KB`, `reveal.js` `21 KB`) nạp lười qua `/engine/*.js?v=<build_ver>`.
   - Bộ phông chữ `Chakra Petch` + `Sedgwick Ave Display` (15 tệp WOFF2, tổng ~180 KB) phục vụ qua HTTP với `ETag`/`304`, tốn `0 KB` trong `theme_payload.js`.

---

## Đối chứng hiệu năng thực tế

| Hạng mục đo | Bản Node/Python ban đầu | AntigraUI (FEAR Rust Edition) | Mức cải thiện |
| :--- | :--- | :--- | :--- |
| **Working Set RAM daemon** | `60.71 – 63.06 MB` | **`0.48 – 1.64 MB`** | Giảm **~38× – 120×** |
| **Private Memory daemon** | `80.68 – 86.42 MB` | **`0.94 – 1.34 MB`** | Giảm **~64× – 90×** |
| **Idle CPU (5s delta)** | Node event loop + `fs.watch` | **`0.0000s`** (blocking `accept()`) | Không wake-up thừa |
| **`dist/theme_payload.js`** | `1,786,039 bytes` (`1,744.2 KB`) | **`~116 KB`** (3 module lazy riêng) | Giảm **~15×** |
| **Thời gian build payload** | Python script + Pillow | **`~4 ms`** (release) | Tức thì |
| **CSS `:has()` toàn cục** | `7` rules | **`0`** (`hasSelectorCount: 0`) | Loại bỏ **100%** |
| **Live `backdrop-filter: blur()`** | `1` (`blur(10px)` ở modal) | **`0`** (`hasLiveBlurRule: false`) | Loại bỏ **100%** |
| **Kiểm thử tự động** | — | **`22/22` `cargo test` + `0` Clippy warning** | Bảo vệ hồi quy |

---

## Xử lý sự cố thường gặp

- **Báo lỗi `Release binaries missing and 'cargo' not found in PATH`:**
  1. Cài Rust bằng `winget install --id Rustlang.Rustup -e` (hoặc từ [rustup.rs](https://rustup.rs/)).
  2. **Đóng hẳn PowerShell rồi mở cửa sổ PowerShell mới**, kiểm tra `cargo --version` hiện số phiên bản rồi chạy lại `powershell -ExecutionPolicy Bypass -File .\scripts\install-win.ps1`.
- **Báo lỗi `linker 'link.exe' not found` khi biên dịch Rust trên Windows:**
  Cài thêm **Visual Studio C++ Build Tools** (chọn workload *Desktop development with C++*), mở lại PowerShell rồi chạy lại `scripts\install-win.ps1`.
- **Đã cài nhưng Antigravity chưa đổi giao diện:**
  1. Đảm bảo đã **đóng hẳn** Antigravity (kể cả icon dưới khay hệ thống) rồi mở lại bằng shortcut Desktop/Start Menu đã được gắn cờ `--remote-debugging-port=0`.
  2. Chạy `.\agy-theme.bat status` và `.\agy-theme.bat verify` để xem daemon có đang nhận cổng CDP hay không.
- **Nâng cấp từ bản cũ vẫn thấy tên/cài đặt theme cũ:**
  Mở **Custom theme** ở sidebar trái → bấm nút **Reset** một lần để xóa cache `localStorage` cũ và áp dụng ngay `Jinx Live` + `jinx-bg.mp4`.
- **Chưa thấy video `jinx-bg.mp4` chạy:**
  Kiểm tra đúng đường dẫn `themes\assets\jinx-bg.mp4` (đúng tên viết thường, định dạng H.264 `.mp4`/`.webm`), sau đó tải lại cửa sổ Antigravity hoặc chọn lại trong tab **Video động** của Theme Studio.
- **Mất giao diện ngay sau khi Antigravity vừa cập nhật phiên bản mới:**
  - Daemon chạy ngầm sẽ tự động vá lại cờ `--remote-debugging-port=0` trên các shortcut (Desktop / Start Menu / Taskbar) trong vòng vài giây mà không can thiệp vào tệp cài đặt gốc của Antigravity và không cần chạy lại `install`.
  - Riêng ở lần tự khởi động lại đầu tiên ngay lúc trình updater gọi thẳng `Antigravity.exe` (không đi qua shortcut), bạn chỉ cần **đóng hẳn Antigravity** (cả dưới khay hệ thống) rồi mở lại 1 lần từ shortcut Desktop/Start Menu là giao diện tự khôi phục.
- **Xung đột cổng `47821`:**
  Đặt biến môi trường `AGY_MEDIA_PORT=47822` trước khi chạy `agy-theme start`.

---

## Cấu trúc thư mục

```text
.
├── src/
│   ├── lib.rs                 # Thư viện agy_theme và UTC timestamp helper
│   ├── main.rs                # CLI agy-theme (build, daemon, start, stop, status, install, uninstall, verify, themes)
│   ├── bin/daemon.rs          # Binary chạy ngầm không cửa sổ agy-theme-daemon
│   ├── builder.rs             # Trình biên dịch Lazy HTTP payload + compactor an toàn template literal/regex
│   ├── media.rs               # HTTP Media Server thuần std::net (Range 206, ETag/304, X-Agy-Token, Origin CORS, MD5 64 KiB)
│   ├── daemon.rs              # Vòng lặp quản lý CDP sessions, watch file (mtime, size), delta sync
│   ├── cdp.rs                 # HTTP /json, filter chặt target Antigravity, evaluate_once, verify_live
│   ├── ws.rs                  # RFC 6455 WebSocket client thuần Rust (SHA-1 + masked frame 8 KiB)
│   ├── config.rs              # Đọc/ghép atomic có Mutex cho theme_config.json và xoay vòng daemon.log
│   ├── installer.rs           # Cài/gỡ Task Scheduler, shortcut CDP flag, LaunchAgent / systemd
│   ├── md5.rs                 # RFC 1321 MD5 thuần Rust đọc luồng 64 KiB
│   ├── paths.rs               # Tự dò root, DevToolsActivePort và sibling binaries
│   └── sys.rs                 # Win32 / Unix PID, setsid detached spawn, memory stats, working-set trim
├── tests/
│   └── integration_tests.rs   # Integration test CLI, Lazy HTTP builder, HTTP bảo mật/Range/ETag/upload/delete, CDP, config/MD5
├── engine/
│   ├── core.js                # Nhân giao diện runtime (0 :has(), 0 live blur, pre-baked glass, Usage card sync, offline fonts)
│   ├── studio.js              # Modal Theme Studio (nạp lười qua /engine/studio.js)
│   ├── boot.js                # Boot HUD Starfield JOIN FEAR — im lặng 100% (nạp lười qua /engine/boot.js)
│   └── reveal.js              # Sketch Bloom Reveal v2 (nạp lười qua /engine/reveal.js)
├── scripts/
│   ├── install-win.ps1        # Script cài đặt 1 lệnh trên Windows PowerShell
│   └── install-unix.sh        # Script cài đặt & quản lý daemon trên macOS / Linux
├── themes/
│   ├── themes.json            # Preset mặc định Jinx Live (trỏ assets/jinx-bg.mp4)
│   ├── assets/
│   │   ├── fonts/             # 15 tệp WOFF2 ngoại tuyến: Chakra Petch (400–700) & Sedgwick Ave Display (400)
│   │   ├── agy-icon-color.png # Biểu tượng Boot HUD
│   │   └── starfield-boot-bg.jpg # Nền sao Boot HUD
│   └── user_media/            # Video nền động & ảnh người dùng tải lên hoặc thả trực tiếp (được .gitignore)
├── docs/
│   └── demo.webp              # Ảnh động minh họa giao diện cho README
├── references/
│   └── theme-schema.md        # Đặc tả cấu trúc dữ liệu themes.json
├── agy-theme.bat              # Trình khởi chạy & menu CLI nhanh trên Windows
├── Cargo.toml                 # Khai báo crate agy-theme & cấu hình release LTO/opt-level="s"
├── DECISIONS.md               # Nhật ký quyết định kiến trúc (D1–D17)
├── PROGRESS.md                # Nhật ký tiến độ các phase (P0–P9)
├── SKILL.md                   # Đặc tả cấu trúc Skill
└── LICENSE                    # Giấy phép MIT
```

---

## Giấy phép

Phát hành theo giấy phép **MIT** — xem chi tiết trong tệp [LICENSE](LICENSE).
