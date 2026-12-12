use crate::builder::{build_payload, BuildOptions};
use crate::cdp::{cleanup_open_pages, fetch_targets, filter_antigravity_pages};
use crate::paths::{read_port_info, resolve_daemon_exe, resolve_port_file, AppPaths};
use crate::sys::{
    find_antigravity_pids, is_pid_alive, process_memory_stats, spawn_detached, terminate_pid,
};
use crate::Result;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

#[cfg(target_os = "macos")]
const SERVICE_LABEL: &str = "io.antigravity.custom-theme";
#[cfg(all(unix, not(target_os = "macos")))]
const SYSTEMD_UNIT: &str = "antigravity-custom-theme.service";
#[cfg(windows)]
const WIN_TASK_NAME: &str = "AntigravityCustomTheme";

pub fn read_running_pid(paths: &AppPaths) -> Option<u32> {
    let raw = fs::read_to_string(&paths.pid_file).ok()?;
    let pid: u32 = raw.trim().parse().ok()?;
    if pid > 0 && is_pid_alive(pid) {
        Some(pid)
    } else {
        None
    }
}

pub fn stop_daemon(paths: &AppPaths) -> Result<Option<u32>> {
    if !paths.pid_file.is_file() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&paths.pid_file).unwrap_or_default();
    let pid: u32 = raw.trim().parse().unwrap_or(0);
    let stopped = if pid > 0 && is_pid_alive(pid) {
        terminate_pid(pid);
        for _ in 0..10 {
            thread::sleep(Duration::from_millis(80));
            if !is_pid_alive(pid) {
                break;
            }
        }
        Some(pid)
    } else {
        None
    };
    let _ = fs::remove_file(&paths.pid_file);
    Ok(stopped)
}

#[cfg(windows)]
fn decode_schtasks_xml(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| u16::from_le_bytes(c))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else if bytes.len() >= 4 && bytes[1] == 0 && bytes[3] == 0 {
        let u16s: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| u16::from_le_bytes(c))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

#[cfg(windows)]
fn try_start_via_windows_task(paths: &AppPaths, daemon_exe: &std::path::Path) -> Option<u32> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    if std::env::var_os("AGY_NO_SCHTASKS").is_some() {
        return None;
    }

    let query = Command::new("schtasks.exe")
        .args(["/query", "/tn", WIN_TASK_NAME, "/xml"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !query.status.success() {
        return None;
    }

    let xml_lower = decode_schtasks_xml(&query.stdout).to_lowercase();
    let daemon_lower = daemon_exe.to_string_lossy().to_lowercase();
    let root_lower = paths.root.to_string_lossy().to_lowercase();
    if !xml_lower.contains(&daemon_lower) || !xml_lower.contains(&root_lower) {
        return None;
    }

    let run = Command::new("schtasks.exe")
        .args(["/run", "/tn", WIN_TASK_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !run.status.success() {
        return None;
    }

    for _ in 0..20 {
        thread::sleep(Duration::from_millis(150));
        if let Some(pid) = read_running_pid(paths) {
            return Some(pid);
        }
    }
    None
}

pub fn start_daemon(paths: &AppPaths, watch_themes: bool) -> Result<u32> {
    if !paths.payload_js.is_file() {
        println!("[agy-theme] dist/theme_payload.js missing; building payload...");
        let rep = build_payload(&BuildOptions {
            themes_path: paths.themes_json.clone(),
            engine_path: paths.engine_js.clone(),
            out_path: paths.payload_js.clone(),
        })?;
        println!(
            "[agy-theme] Built {} ({:.1} KB in {} ms).",
            rep.out_path.display(),
            rep.size_bytes as f64 / 1024.0,
            rep.elapsed_ms
        );
    }

    if let Some(old_pid) = stop_daemon(paths)? {
        println!("[agy-theme] Stopped previous daemon (PID {old_pid}).");
    }

    let daemon_exe = resolve_daemon_exe();
    #[cfg(windows)]
    if !watch_themes {
        if let Some(pid) = try_start_via_windows_task(paths, &daemon_exe) {
            return Ok(pid);
        }
    }

    let root_str = paths.root.to_string_lossy().to_string();
    let is_dedicated_daemon = daemon_exe
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("agy-theme-daemon"))
        .unwrap_or(false);

    let mut args: Vec<&str> = Vec::new();
    if !is_dedicated_daemon {
        args.push("daemon");
    }
    args.push("--root");
    args.push(&root_str);
    if watch_themes {
        args.push("--watch-themes");
    }

    let _spawned_pid = spawn_detached(&daemon_exe, &args, &paths.root)?;

    for _ in 0..20 {
        thread::sleep(Duration::from_millis(150));
        if let Some(pid) = read_running_pid(paths) {
            return Ok(pid);
        }
    }

    Err(format!(
        "Daemon did not write daemon.pid in time. Check {}",
        paths.log_file.display()
    )
    .into())
}

pub fn print_status(paths: &AppPaths) {
    println!("Root:        {}", paths.root.display());
    println!(
        "Payload:     {} ({})",
        paths.payload_js.display(),
        if let Ok(m) = fs::metadata(&paths.payload_js) {
            format!("{:.1} KB", m.len() as f64 / 1024.0)
        } else {
            "not built".to_string()
        }
    );

    if let Some(pid) = read_running_pid(paths) {
        let mem_str = match process_memory_stats(pid) {
            Some(ms) => match ms.private_kb {
                Some(priv_kb) => format!(
                    "WorkingSet {:.2} MB | Private {:.2} MB",
                    ms.working_set_kb as f64 / 1024.0,
                    priv_kb as f64 / 1024.0
                ),
                None => format!("RSS {:.2} MB", ms.working_set_kb as f64 / 1024.0),
            },
            None => "RAM unavailable".to_string(),
        };
        println!("Daemon:      RUNNING (PID {pid} | {mem_str})");
    } else {
        println!("Daemon:      STOPPED");
    }

    match read_port_info() {
        Some(info) => match fetch_targets(info.port, Duration::from_millis(1200)) {
            Ok(targets) => {
                let pages = filter_antigravity_pages(targets).len();
                println!(
                    "Antigravity: CDP port {} active ({} matching page(s)) [{}]",
                    info.port,
                    pages,
                    info.port_file.display()
                );
            }
            Err(_) => {
                if !find_antigravity_pids().is_empty() {
                    println!(
                        "Antigravity: RUNNING without active CDP (stale port {} unreachable — quit Antigravity completely and reopen from shortcut) [{}]",
                        info.port,
                        info.port_file.display()
                    );
                } else {
                    println!(
                        "Antigravity: stopped (last CDP port {} inactive) [{}]",
                        info.port,
                        info.port_file.display()
                    );
                }
            }
        },
        None => {
            if !find_antigravity_pids().is_empty() {
                println!(
                    "Antigravity: RUNNING without CDP port (quit Antigravity completely and reopen from shortcut) [expected {}]",
                    resolve_port_file().display()
                );
            } else {
                println!(
                    "Antigravity: CDP port NOT found (expected at {})",
                    resolve_port_file().display()
                );
            }
        }
    }
}

pub fn install(paths: &AppPaths, no_startup: bool, watch_themes: bool) -> Result<()> {
    println!("[install] Building dist/theme_payload.js...");
    let rep = build_payload(&BuildOptions {
        themes_path: paths.themes_json.clone(),
        engine_path: paths.engine_js.clone(),
        out_path: paths.payload_js.clone(),
    })?;
    println!(
        "[install] Built {} ({:.1} KB in {} ms).",
        rep.out_path.display(),
        rep.size_bytes as f64 / 1024.0,
        rep.elapsed_ms
    );

    if let Some(old_pid) = stop_daemon(paths)? {
        println!("[install] Stopped previous daemon (PID {old_pid}).");
    }

    #[cfg(windows)]
    {
        install_windows(paths, no_startup, watch_themes)?;
    }
    #[cfg(target_os = "macos")]
    {
        install_macos(paths, no_startup, watch_themes)?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        install_linux(paths, no_startup, watch_themes)?;
    }
    Ok(())
}

pub fn uninstall(paths: &AppPaths) -> Result<()> {
    remove_autostart(paths);

    if let Some(pid) = stop_daemon(paths)? {
        println!("[uninstall] Stopped daemon (PID {pid}).");
    } else {
        println!("[uninstall] No running daemon found.");
    }

    for stale in ["theme_payload.js", "studio.js", "boot.js", "reveal.js"] {
        let fp = paths.dist_dir.join(stale);
        if fp.is_file() {
            let _ = fs::remove_file(&fp);
        }
    }

    match cleanup_open_pages() {
        Ok(n) if n > 0 => println!("[uninstall] Restored default UI on {n} open page(s)."),
        Ok(_) => println!("[uninstall] No active Antigravity pages needed UI cleanup."),
        Err(e) => println!("[uninstall] Skipped live page cleanup ({e})."),
    }

    println!("[uninstall] Custom theme engine cleanly removed.");
    Ok(())
}

#[cfg(windows)]
fn ps_single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

#[cfg(windows)]
fn install_windows(paths: &AppPaths, no_startup: bool, watch_themes: bool) -> Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    if paths.legacy_vbs.is_file() {
        let _ = fs::remove_file(&paths.legacy_vbs);
        println!("[install] Removed legacy silent-start.vbs.");
    }

    let daemon_exe = resolve_daemon_exe();
    let root_str = paths.root.to_string_lossy().to_string();
    let daemon_str = daemon_exe.to_string_lossy().to_string();
    let is_dedicated = daemon_exe
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("agy-theme-daemon"))
        .unwrap_or(false);

    let mut daemon_args = if is_dedicated {
        format!(r#"--root "{}""#, root_str)
    } else {
        format!(r#"daemon --root "{}""#, root_str)
    };
    if watch_themes {
        daemon_args.push_str(" --watch-themes");
    }

    let setup_persistence_block = if no_startup {
        String::new()
    } else {
        format!(
            r#"
$StartupDir = [Environment]::GetFolderPath('Startup')
$StartupLnk = Join-Path $StartupDir 'AntigravityCustomTheme.lnk'
$TaskName = {task_q}
$TaskRegistered = $false
try {{
    Get-Process -Name 'agy-theme-daemon' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    $Action = New-ScheduledTaskAction -Execute {daemon_q} -Argument {args_q} -WorkingDirectory {root_q}
    $Trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
    $Settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew
    Register-ScheduledTask -TaskName $TaskName -Action $Action -Trigger $Trigger -Settings $Settings -Description 'Antigravity Custom Theme Rust Daemon' -Force -ErrorAction Stop | Out-Null
    Start-ScheduledTask -TaskName $TaskName -ErrorAction Stop
    $TaskRegistered = $true
    Write-Host "[install] Windows Scheduled Task registered & started: $TaskName"
}} catch {{
    Write-Host "[install] Task Scheduler unavailable ($($_.Exception.Message)); falling back to Startup shortcut."
}}

if ($TaskRegistered) {{
    if (Test-Path $StartupLnk) {{
        Remove-Item $StartupLnk -Force -ErrorAction SilentlyContinue
        Write-Host "[install] Cleaned legacy Startup shortcut: $StartupLnk"
    }}
}} else {{
    $Sc = $WshShell.CreateShortcut($StartupLnk)
    $Sc.TargetPath = {daemon_q}
    $Sc.Arguments = {args_q}
    $Sc.WorkingDirectory = {root_q}
    $Sc.WindowStyle = 7
    $Sc.Description = 'Antigravity Custom Theme Rust Daemon'
    $Sc.Save()
    Write-Host "[install] Startup shortcut created: $StartupLnk"
}}
"#,
            task_q = ps_single_quote(WIN_TASK_NAME),
            daemon_q = ps_single_quote(&daemon_str),
            args_q = ps_single_quote(&daemon_args),
            root_q = ps_single_quote(&root_str),
        )
    };

    let ps_script = format!(
        r#"
$ErrorActionPreference = 'Stop'
$WshShell = New-Object -ComObject WScript.Shell
$RawSearchDirs = @(
    [Environment]::GetFolderPath('DesktopDirectory'),
    $(if ($env:USERPROFILE) {{ Join-Path $env:USERPROFILE 'Desktop' }}),
    $(if ($env:OneDrive) {{ Join-Path $env:OneDrive 'Desktop' }}),
    $(if ($env:OneDriveConsumer) {{ Join-Path $env:OneDriveConsumer 'Desktop' }}),
    $(if ($env:OneDriveCommercial) {{ Join-Path $env:OneDriveCommercial 'Desktop' }}),
    [Environment]::GetFolderPath('Programs'),
    [Environment]::GetFolderPath('Startup'),
    (Join-Path $env:APPDATA 'Microsoft\Internet Explorer\Quick Launch')
)
$SeenDirs = @{{}}
$SearchDirs = @()
foreach ($D in $RawSearchDirs) {{
    if ($D -and (Test-Path $D)) {{
        $Key = $D.ToLowerInvariant()
        if (-not $SeenDirs.ContainsKey($Key)) {{
            $SeenDirs[$Key] = $true
            $SearchDirs += $D
        }}
    }}
}}

$SeenLnk = @{{}}
foreach ($Dir in $SearchDirs) {{
    Get-ChildItem -Path $Dir -Recurse -Filter '*.lnk' -ErrorAction SilentlyContinue | ForEach-Object {{
        $LnkKey = $_.FullName.ToLowerInvariant()
        if ($SeenLnk.ContainsKey($LnkKey)) {{ return }}
        $SeenLnk[$LnkKey] = $true
        try {{
            $Sc = $WshShell.CreateShortcut($_.FullName)
            $ScTarget = [string]$Sc.TargetPath
            $CurArgs = [string]$Sc.Arguments
            if ($ScTarget -imatch '\\Antigravity\.exe$') {{
                if ($CurArgs -notmatch '--remote-debugging-port') {{
                    $Sc.Arguments = ("$CurArgs --remote-debugging-port=0").Trim()
                    $Sc.Save()
                    Write-Host "[install] Patched CDP flag on shortcut: $($_.FullName)"
                }}
            }} elseif ($ScTarget -imatch '\\Update\.exe$' -and $CurArgs -imatch 'Antigravity\.exe') {{
                if ($CurArgs -notmatch '--remote-debugging-port') {{
                    $Sc.Arguments = ("$CurArgs " + '--process-start-args="--remote-debugging-port=0"').Trim()
                    $Sc.Save()
                    Write-Host "[install] Patched CDP flag on shortcut: $($_.FullName)"
                }}
            }}
        }} catch {{}}
    }}
}}
{setup_persistence_block}
"#
    );

    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps_script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    if !stdout.trim().is_empty() {
        print!("{stdout}");
    }
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Windows shortcut/service setup failed: {stderr}").into());
    }

    let mut running_pid = None;
    if !no_startup {
        for _ in 0..12 {
            if let Some(pid) = read_running_pid(paths) {
                running_pid = Some(pid);
                break;
            }
            thread::sleep(Duration::from_millis(150));
        }
    }
    let pid = match running_pid {
        Some(p) => p,
        None => start_daemon(paths, watch_themes)?,
    };

    let mem_note = process_memory_stats(pid)
        .map(|m| format!(" (~{:.2} MB RAM)", m.working_set_kb as f64 / 1024.0))
        .unwrap_or_default();
    println!("[install] Rust daemon running silently (PID {pid}){mem_note}.");

    let cdp_live = read_port_info()
        .and_then(|info| fetch_targets(info.port, Duration::from_millis(800)).ok())
        .is_some();
    if !cdp_live {
        println!(
            "[install] Note: Active Antigravity CDP port not found yet. Quit Antigravity completely (System Tray -> Quit) and reopen from Start Menu or Desktop shortcut."
        );
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn systemd_quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(unix)]
fn is_dedicated_daemon_bin(path: &Path) -> bool {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("agy-theme-daemon"))
        .unwrap_or(false)
}

#[cfg(target_os = "macos")]
fn install_macos(paths: &AppPaths, no_startup: bool, watch_themes: bool) -> Result<()> {
    use std::process::Command;
    if no_startup {
        let pid = start_daemon(paths, watch_themes)?;
        println!("[install] Rust daemon running (PID {pid}).");
        return Ok(());
    }
    let daemon_exe = resolve_daemon_exe();
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let plist_dir = Path::new(&home).join("Library").join("LaunchAgents");
    fs::create_dir_all(&plist_dir)?;
    let plist_path = plist_dir.join(format!("{SERVICE_LABEL}.plist"));

    let subcmd_arg = if is_dedicated_daemon_bin(&daemon_exe) {
        ""
    } else {
        "        <string>daemon</string>\n"
    };
    let extra_arg = if watch_themes {
        "        <string>--watch-themes</string>\n"
    } else {
        ""
    };
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{SERVICE_LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
{subcmd_arg}        <string>--root</string>
        <string>{}</string>
{extra_arg}    </array>
    <key>WorkingDirectory</key>
    <string>{}</string>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>{}</string>
    <key>StandardErrorPath</key>
    <string>{}</string>
</dict>
</plist>
"#,
        xml_escape(&daemon_exe.to_string_lossy()),
        xml_escape(&paths.root.to_string_lossy()),
        xml_escape(&paths.root.to_string_lossy()),
        xml_escape(&paths.log_file.to_string_lossy()),
        xml_escape(&paths.log_file.to_string_lossy()),
    );
    fs::write(&plist_path, plist)?;

    let _ = Command::new("launchctl")
        .args(["unload", &plist_path.to_string_lossy()])
        .output();
    let _ = Command::new("launchctl")
        .args(["load", "-w", &plist_path.to_string_lossy()])
        .output();
    println!("[install] LaunchAgent installed: {}", plist_path.display());
    if read_port_info().is_none() {
        println!(
            "[install] Note: DevToolsActivePort not found yet. Launch Antigravity with `--remote-debugging-port=0`."
        );
    }
    Ok(())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn install_linux(paths: &AppPaths, no_startup: bool, watch_themes: bool) -> Result<()> {
    use std::process::Command;
    if no_startup {
        let pid = start_daemon(paths, watch_themes)?;
        println!("[install] Rust daemon running (PID {pid}).");
        return Ok(());
    }
    let daemon_exe = resolve_daemon_exe();
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let unit_dir = Path::new(&home).join(".config/systemd/user");
    fs::create_dir_all(&unit_dir)?;
    let unit_path = unit_dir.join(SYSTEMD_UNIT);

    let subcmd = if is_dedicated_daemon_bin(&daemon_exe) {
        ""
    } else {
        " daemon"
    };
    let extra = if watch_themes { " --watch-themes" } else { "" };
    let root_q = systemd_quote(&paths.root.to_string_lossy());
    let exe_q = systemd_quote(&daemon_exe.to_string_lossy());
    let unit = format!(
        "[Unit]\nDescription=Antigravity Custom Theme Rust Daemon\nAfter=default.target\n\n[Service]\nType=simple\nWorkingDirectory={root_q}\nExecStart={exe_q}{subcmd} --root {root_q}{extra}\nRestart=always\nRestartSec=3\n\n[Install]\nWantedBy=default.target\n"
    );
    fs::write(&unit_path, unit)?;

    let _ = Command::new("systemctl")
        .args(["--user", "daemon-reload"])
        .output();
    let status = Command::new("systemctl")
        .args(["--user", "enable", "--now", SYSTEMD_UNIT])
        .output();
    if status.map(|o| o.status.success()).unwrap_or(false) {
        println!("[install] systemd user service enabled & started: {SYSTEMD_UNIT}");
    } else {
        let pid = start_daemon(paths, watch_themes)?;
        println!("[install] systemd --user unavailable; started detached daemon (PID {pid}).");
    }
    if read_port_info().is_none() {
        println!(
            "[install] Note: DevToolsActivePort not found yet. Launch Antigravity with `--remote-debugging-port=0`."
        );
    }
    Ok(())
}

fn remove_autostart(paths: &AppPaths) {
    #[cfg(windows)]
    {
        use std::process::Command;
        let ps = format!(
            "$ErrorActionPreference = 'SilentlyContinue'; \
             if (Get-ScheduledTask -TaskName {t} -ErrorAction SilentlyContinue) {{ Stop-ScheduledTask -TaskName {t} -ErrorAction SilentlyContinue; Unregister-ScheduledTask -TaskName {t} -Confirm:$false -ErrorAction SilentlyContinue; Write-Host '[uninstall] Removed Windows Scheduled Task: {name}' }}; \
             Get-Process -Name 'agy-theme-daemon' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; \
             $p = Join-Path ([Environment]::GetFolderPath('Startup')) 'AntigravityCustomTheme.lnk'; \
             if (Test-Path $p) {{ Remove-Item $p -Force; Write-Host \"[uninstall] Removed Startup shortcut: $p\" }}",
            t = ps_single_quote(WIN_TASK_NAME),
            name = WIN_TASK_NAME,
        );
        if let Ok(out) = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &ps])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            if !text.trim().is_empty() {
                print!("{text}");
            }
        }
        if paths.legacy_vbs.is_file() {
            let _ = fs::remove_file(&paths.legacy_vbs);
            println!("[uninstall] Removed legacy silent-start.vbs.");
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = paths;
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let plist = Path::new(&home)
            .join("Library/LaunchAgents")
            .join(format!("{SERVICE_LABEL}.plist"));
        if plist.is_file() {
            let _ = std::process::Command::new("launchctl")
                .args(["unload", &plist.to_string_lossy()])
                .output();
            let _ = fs::remove_file(&plist);
            println!("[uninstall] Removed LaunchAgent: {}", plist.display());
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = paths;
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let unit = Path::new(&home)
            .join(".config/systemd/user")
            .join(SYSTEMD_UNIT);
        if unit.is_file() {
            let _ = std::process::Command::new("systemctl")
                .args(["--user", "disable", "--now", SYSTEMD_UNIT])
                .output();
            let _ = fs::remove_file(&unit);
            let _ = std::process::Command::new("systemctl")
                .args(["--user", "daemon-reload"])
                .output();
            println!("[uninstall] Removed systemd user service: {}", unit.display());
        }
    }
}

pub fn bytes_contains_ascii_or_utf16le_ci(haystack: &[u8], needle_lower_ascii: &[u8]) -> bool {
    if needle_lower_ascii.is_empty() {
        return true;
    }
    let n = needle_lower_ascii.len();
    if haystack.windows(n).any(|w| {
        w.iter()
            .zip(needle_lower_ascii.iter())
            .all(|(&b, &t)| b.to_ascii_lowercase() == t)
    }) {
        return true;
    }
    haystack.windows(n * 2).any(|w| {
        needle_lower_ascii
            .iter()
            .enumerate()
            .all(|(i, &t)| w[2 * i + 1] == 0 && w[2 * i].to_ascii_lowercase() == t)
    })
}

pub fn lnk_bytes_need_cdp_patch(file_name: &str, bytes: &[u8]) -> bool {
    if file_name.eq_ignore_ascii_case("antigravitycustomtheme.lnk")
        || bytes_contains_ascii_or_utf16le_ci(bytes, b"agy-theme")
    {
        return false;
    }
    if bytes_contains_ascii_or_utf16le_ci(bytes, b"--remote-debugging-port") {
        return false;
    }
    bytes_contains_ascii_or_utf16le_ci(bytes, b"antigravity.exe")
        || file_name.eq_ignore_ascii_case("antigravity.lnk")
}

struct LnkWalkCtx<'a> {
    stamp_cache: &'a mut HashMap<PathBuf, (SystemTime, u64)>,
    force_rescan: bool,
    seen_paths: HashSet<PathBuf>,
    out: Vec<PathBuf>,
}

fn walk_lnk_dir(dir: &Path, depth: usize, max_depth: usize, ctx: &mut LnkWalkCtx<'_>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            if depth < max_depth {
                walk_lnk_dir(&path, depth + 1, max_depth, ctx);
            }
            continue;
        }
        if !ft.is_file() {
            continue;
        }
        let is_lnk = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false);
        if !is_lnk {
            continue;
        }
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let len = meta.len();
        if len == 0 || len > 256 * 1024 {
            continue;
        }
        let Ok(modified) = meta.modified() else {
            continue;
        };
        if !ctx.force_rescan && ctx.stamp_cache.get(&path) == Some(&(modified, len)) {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        ctx.stamp_cache.insert(path.clone(), (modified, len));
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if lnk_bytes_need_cdp_patch(file_name, &bytes) && ctx.seen_paths.insert(path.clone()) {
            ctx.out.push(path);
        }
    }
}

pub fn collect_unpatched_lnk_files(
    dirs_with_depth: &[(PathBuf, usize)],
    stamp_cache: &mut HashMap<PathBuf, (SystemTime, u64)>,
    force_rescan: bool,
) -> Vec<PathBuf> {
    if !force_rescan && stamp_cache.len() > 512 {
        stamp_cache.retain(|p, _| p.is_file());
    }

    let mut ctx = LnkWalkCtx {
        stamp_cache,
        force_rescan,
        seen_paths: HashSet::new(),
        out: Vec::new(),
    };

    for (dir, max_depth) in dirs_with_depth {
        if dir.is_dir() {
            walk_lnk_dir(dir, 0, *max_depth, &mut ctx);
        }
    }

    ctx.out
}

#[cfg(windows)]
fn windows_user_shortcut_dirs() -> Vec<(PathBuf, usize)> {
    let mut raw: Vec<(PathBuf, usize)> = Vec::new();
    if let Some(profile) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
        raw.push((PathBuf::from(profile).join("Desktop"), 1));
    }
    for var in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Some(od) = std::env::var_os(var).filter(|v| !v.is_empty()) {
            raw.push((PathBuf::from(od).join("Desktop"), 1));
        }
    }
    if let Some(appdata) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
        let ms = PathBuf::from(appdata).join("Microsoft");
        let programs = ms.join("Windows").join("Start Menu").join("Programs");
        raw.push((programs.join("Startup"), 2));
        raw.push((programs, 3));
        raw.push((ms.join("Internet Explorer").join("Quick Launch"), 3));
    }

    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (dir, depth) in raw {
        if dir.is_dir() {
            let key = dir.to_string_lossy().to_ascii_lowercase();
            if seen.insert(key) {
                out.push((dir, depth));
            }
        }
    }
    out
}

#[cfg(windows)]
fn patch_windows_shortcut_files(targets: &[PathBuf]) -> Result<Vec<String>> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    if targets.is_empty() {
        return Ok(Vec::new());
    }

    let array_literal = targets
        .iter()
        .map(|p| ps_single_quote(&p.to_string_lossy()))
        .collect::<Vec<_>>()
        .join(", ");

    let ps_script = format!(
        r#"
$ErrorActionPreference = 'SilentlyContinue'
$WshShell = New-Object -ComObject WScript.Shell
$TargetPaths = @({array_literal})
foreach ($P in $TargetPaths) {{
    if (-not (Test-Path -LiteralPath $P)) {{ continue }}
    try {{
        $Sc = $WshShell.CreateShortcut($P)
        $ScTarget = [string]$Sc.TargetPath
        $CurArgs = [string]$Sc.Arguments
        if ($ScTarget -imatch '\\Antigravity\.exe$') {{
            if ($CurArgs -notmatch '--remote-debugging-port') {{
                $Sc.Arguments = ("$CurArgs --remote-debugging-port=0").Trim()
                $Sc.Save()
                Write-Output $P
            }}
        }} elseif ($ScTarget -imatch '\\Update\.exe$' -and $CurArgs -imatch 'Antigravity\.exe') {{
            if ($CurArgs -notmatch '--remote-debugging-port') {{
                $Sc.Arguments = ("$CurArgs " + '--process-start-args="--remote-debugging-port=0"').Trim()
                $Sc.Save()
                Write-Output $P
            }}
        }}
    }} catch {{}}
}}
"#
    );

    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps_script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Shortcut healer failed: {}", stderr.trim()).into());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToString::to_string)
        .collect())
}

#[cfg(windows)]
pub fn heal_shortcuts_if_needed(
    stamp_cache: &mut HashMap<PathBuf, (SystemTime, u64)>,
    force_rescan: bool,
) -> Vec<String> {
    let dirs = windows_user_shortcut_dirs();
    let candidates = collect_unpatched_lnk_files(&dirs, stamp_cache, force_rescan);
    if candidates.is_empty() {
        return Vec::new();
    }
    let patched = patch_windows_shortcut_files(&candidates).unwrap_or_default();
    for path in &candidates {
        if let Ok(meta) = fs::metadata(path) {
            if let Ok(modified) = meta.modified() {
                stamp_cache.insert(path.clone(), (modified, meta.len()));
            }
        }
    }
    patched
}

#[cfg(not(windows))]
pub fn heal_shortcuts_if_needed(
    stamp_cache: &mut HashMap<PathBuf, (SystemTime, u64)>,
    force_rescan: bool,
) -> Vec<String> {
    let _ = (stamp_cache, force_rescan);
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::UNIX_EPOCH;

    static TEST_SEQ: AtomicU64 = AtomicU64::new(1);

    struct TempDirGuard {
        path: PathBuf,
    }

    impl TempDirGuard {
        fn new(prefix: &str) -> Self {
            let ns = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("{prefix}_{ns}_{seq}"));
            fs::create_dir_all(&path).expect("create temp test dir");
            Self { path }
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn utf16le_bytes(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()
    }

    #[test]
    fn matches_ascii_and_utf16le_case_insensitively() {
        assert!(bytes_contains_ascii_or_utf16le_ci(
            br"C:\Users\Demo\Programs\Antigravity\Antigravity.exe",
            b"antigravity.exe"
        ));

        let even_u16 = utf16le_bytes(r"C:\Apps\ANTIGRAVITY.EXE");
        assert!(bytes_contains_ascii_or_utf16le_ci(
            &even_u16,
            b"antigravity.exe"
        ));

        let mut odd_u16 = vec![0x4Cu8];
        odd_u16.extend_from_slice(&utf16le_bytes("--Remote-Debugging-Port=0"));
        assert!(bytes_contains_ascii_or_utf16le_ci(
            &odd_u16,
            b"--remote-debugging-port"
        ));

        assert!(!bytes_contains_ascii_or_utf16le_ci(
            &utf16le_bytes(r"C:\Windows\notepad.exe"),
            b"antigravity.exe"
        ));
    }

    #[test]
    fn filters_lnk_bytes_requiring_cdp_patch() {
        let direct_unpatched = utf16le_bytes(r"C:\Users\u\AppData\Local\Programs\Antigravity\Antigravity.exe");
        assert!(lnk_bytes_need_cdp_patch("Antigravity.lnk", &direct_unpatched));

        let mut direct_patched = direct_unpatched.clone();
        direct_patched.extend_from_slice(&utf16le_bytes(" --remote-debugging-port=0"));
        assert!(!lnk_bytes_need_cdp_patch("Antigravity.lnk", &direct_patched));

        let squirrel_unpatched = [
            br"C:\Users\u\AppData\Local\antigravity\Update.exe".as_slice(),
            br#" --processStart "Antigravity.exe""#.as_slice(),
        ]
        .concat();
        assert!(lnk_bytes_need_cdp_patch("MyApp.lnk", &squirrel_unpatched));

        let squirrel_patched = [
            squirrel_unpatched.as_slice(),
            br#" --process-start-args="--remote-debugging-port=0""#.as_slice(),
        ]
        .concat();
        assert!(!lnk_bytes_need_cdp_patch("MyApp.lnk", &squirrel_patched));

        assert!(!lnk_bytes_need_cdp_patch(
            "AntigravityCustomTheme.lnk",
            &direct_unpatched
        ));
        assert!(!lnk_bytes_need_cdp_patch(
            "Daemon.lnk",
            br"C:\AntigrUI\target\release\agy-theme-daemon.exe"
        ));
        assert!(!lnk_bytes_need_cdp_patch(
            "Notepad.lnk",
            br"C:\Windows\System32\notepad.exe"
        ));
    }

    #[test]
    fn collects_unpatched_lnk_files_with_depth_limit_and_cache() {
        let tmp = TempDirGuard::new("agy_lnk_scan");
        let desktop = tmp.path.join("Desktop");
        let nested = desktop.join("Sub");
        let too_deep = nested.join("Deep");
        fs::create_dir_all(&too_deep).unwrap();

        let unpatched_bytes = utf16le_bytes(r"C:\Apps\Antigravity\Antigravity.exe");
        let mut patched_bytes = unpatched_bytes.clone();
        patched_bytes.extend_from_slice(&utf16le_bytes(" --remote-debugging-port=0"));

        let lnk_top = desktop.join("Antigravity.lnk");
        let lnk_sub = nested.join("AGY.lnk");
        let lnk_deep = too_deep.join("IgnoredDeep.lnk");
        let lnk_daemon = desktop.join("AntigravityCustomTheme.lnk");
        let lnk_other = desktop.join("Browser.lnk");

        fs::write(&lnk_top, &unpatched_bytes).unwrap();
        fs::write(&lnk_sub, &patched_bytes).unwrap();
        fs::write(&lnk_deep, &unpatched_bytes).unwrap();
        fs::write(&lnk_daemon, &unpatched_bytes).unwrap();
        fs::write(&lnk_other, br"C:\Program Files\Other\app.exe").unwrap();

        let dirs = vec![(desktop.clone(), 1usize)];
        let mut cache = HashMap::new();

        // Pass 1: finds unpatched lnk_top, skips patched lnk_sub, deep lnk_deep, daemon, and unrelated lnk_other.
        let found1 = collect_unpatched_lnk_files(&dirs, &mut cache, false);
        assert_eq!(found1, vec![lnk_top.clone()]);

        // Pass 2 (cache hit): returns empty even without modifying file, preventing retry loops.
        let found2 = collect_unpatched_lnk_files(&dirs, &mut cache, false);
        assert!(found2.is_empty());

        // Simulated updater overwrites patched lnk_sub with an unpatched shortcut.
        fs::write(&lnk_sub, &unpatched_bytes).unwrap();
        let found3 = collect_unpatched_lnk_files(&dirs, &mut cache, false);
        assert_eq!(found3, vec![lnk_sub.clone()]);

        // Force rescan detects both unpatched lnk_top and lnk_sub despite cache.
        let found4 = collect_unpatched_lnk_files(&dirs, &mut cache, true);
        let found4_set: HashSet<PathBuf> = found4.into_iter().collect();
        assert_eq!(found4_set, HashSet::from([lnk_top, lnk_sub]));
    }
}
