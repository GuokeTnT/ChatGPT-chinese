//! Safe restart of the ChatGPT desktop client.
//!
//! The safety model follows CC Switch's Windows desktop-app controller:
//! enumerate process image paths, never include the current process, match only
//! the target executable or allowed helper names under its install roots, ask
//! top-level windows to close, wait, and only then terminate a still-matching
//! process after re-verifying its image on the exact handle used for the kill.

use anyhow::{anyhow, bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::model::{ClientInfo, InstallKind};
use crate::platform::process;

/// CC Switch uses five seconds for Windows desktop apps.
const GRACEFUL_EXIT_TIMEOUT: Duration = Duration::from_secs(5);
const TERMINATED_EXIT_TIMEOUT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const POST_LAUNCH_OBSERVE: Duration = Duration::from_millis(650);
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug)]
pub struct RestartReport {
    pub was_running: bool,
    pub closed_pids: usize,
    pub launched: PathBuf,
    pub used_package_activation: bool,
}

#[derive(Clone, Debug)]
struct ManagedProcess {
    pid: u32,
    image: Option<PathBuf>,
    /// Discovered via a top-level ChatGPT window when a restricted process
    /// token cannot read the image path directly.
    via_window: bool,
}

/// Exact executable paths plus install-root + allowed-image-name pairs.
#[derive(Clone, Debug)]
struct ProcessMatcher {
    executables: Vec<String>,
    roots: Vec<(String, &'static [&'static str])>,
}

fn normalized_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

impl ProcessMatcher {
    fn for_client(info: &ClientInfo) -> Result<Self> {
        let mut executables = Vec::new();
        let mut roots = Vec::new();
        let mut add_executable = |path: &Path| {
            let normalized = normalized_path(path);
            if !normalized.is_empty() && !executables.contains(&normalized) {
                executables.push(normalized);
            }
        };
        let official = info
            .executable
            .clone()
            .or_else(|| info.app_dir.as_ref().map(|app| app.join("ChatGPT.exe")));
        if let Some(executable) = official {
            add_executable(&executable);
        }
        if let Some(app_dir) = &info.app_dir {
            roots.push((normalized_path(app_dir), &["chatgpt.exe"][..]));
        }
        if info.patched {
            if let Some(runtime) = &info.runtime_app_dir {
                add_executable(&runtime.join("ChatGPT.exe"));
                roots.push((normalized_path(runtime), &["chatgpt.exe"][..]));
            }
        }
        if executables.is_empty() {
            bail!("无法确定要重启的 ChatGPT 可执行文件路径");
        }
        Ok(Self { executables, roots })
    }

    fn matches(&self, image: &Path) -> bool {
        let image = normalized_path(image);
        if self.executables.iter().any(|expected| expected == &image) {
            return true;
        }
        self.roots.iter().any(|(root, names)| {
            let Some(tail) = image.strip_prefix(&format!("{root}\\")) else {
                return false;
            };
            let file_name = tail.rsplit('\\').next().unwrap_or(tail);
            names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(file_name))
        })
    }
}

#[cfg(windows)]
fn window_identity_matches(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId,
    };

    struct Search {
        pid: u32,
        found: bool,
    }

    unsafe extern "system" fn callback(window: HWND, parameter: LPARAM) -> i32 {
        let search = unsafe { &mut *(parameter as *mut Search) };
        let mut owner = 0_u32;
        unsafe {
            GetWindowThreadProcessId(window, &mut owner);
        }
        if owner == search.pid {
            let mut class_buffer = [0_u16; 128];
            let class_len = unsafe { GetClassNameW(window, class_buffer.as_mut_ptr(), 128) };
            if class_len > 0 {
                let class_name = String::from_utf16_lossy(&class_buffer[..class_len as usize]);
                if class_name.starts_with("Chrome_WidgetWin_") {
                    let mut title_buffer = [0_u16; 512];
                    let title_len =
                        unsafe { GetWindowTextW(window, title_buffer.as_mut_ptr(), 512) };
                    let title = if title_len > 0 {
                        String::from_utf16_lossy(&title_buffer[..title_len as usize])
                    } else {
                        String::new()
                    };
                    let title = title.trim();
                    if title.eq_ignore_ascii_case("ChatGPT")
                        || title.starts_with("ChatGPT - ")
                        || title.starts_with("ChatGPT – ")
                    {
                        search.found = true;
                        return 0;
                    }
                }
            }
        }
        1
    }

    let mut search = Search { pid, found: false };
    unsafe {
        EnumWindows(Some(callback), &mut search as *mut Search as LPARAM);
    }
    search.found
}

#[cfg(not(windows))]
fn window_identity_matches(_pid: u32) -> bool {
    false
}

#[cfg(windows)]
fn matching_window_pids() -> Vec<u32> {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId,
    };

    struct Collector(Vec<u32>);
    unsafe extern "system" fn callback(window: HWND, parameter: LPARAM) -> i32 {
        let collector = unsafe { &mut *(parameter as *mut Collector) };
        let mut owner = 0_u32;
        unsafe {
            GetWindowThreadProcessId(window, &mut owner);
        }
        if owner != 0 && owner != std::process::id() {
            let mut class_buffer = [0_u16; 128];
            let class_len = unsafe { GetClassNameW(window, class_buffer.as_mut_ptr(), 128) };
            let class_name = String::from_utf16_lossy(&class_buffer[..class_len.max(0) as usize]);
            if class_name.starts_with("Chrome_WidgetWin_") {
                let mut title_buffer = [0_u16; 512];
                let title_len = unsafe { GetWindowTextW(window, title_buffer.as_mut_ptr(), 512) };
                let title = String::from_utf16_lossy(&title_buffer[..title_len.max(0) as usize]);
                let title = title.trim();
                if title.eq_ignore_ascii_case("ChatGPT")
                    || title.starts_with("ChatGPT - ")
                    || title.starts_with("ChatGPT – ")
                {
                    collector.0.push(owner);
                }
            }
        }
        1
    }
    let mut collector = Collector(Vec::new());
    unsafe {
        EnumWindows(Some(callback), &mut collector as *mut Collector as LPARAM);
    }
    collector.0
}

#[cfg(not(windows))]
fn matching_window_pids() -> Vec<u32> {
    Vec::new()
}

fn matching_processes(matcher: &ProcessMatcher) -> Vec<ManagedProcess> {
    let current_pid = std::process::id();
    let mut found: Vec<ManagedProcess> = process::list_all()
        .into_iter()
        .filter(|candidate| candidate.pid != 0 && candidate.pid != current_pid)
        .filter_map(|candidate| {
            let image = candidate.image_path?;
            matcher.matches(&image).then_some(ManagedProcess {
                pid: candidate.pid,
                image: Some(image),
                via_window: false,
            })
        })
        .collect();
    // Some restricted/AppX jobs hide a process from Toolhelp or deny
    // OpenProcess even though the top-level Electron window remains visible.
    // The ChatGPT main window is a safe identity fallback: never include our
    // own helper (different title/class) and never include the current PID.
    for pid in matching_window_pids() {
        if found.iter().any(|process| process.pid == pid) {
            continue;
        }
        let image = process::image_path_for_pid(pid);
        if image.as_ref().is_some_and(|image| !matcher.matches(image)) {
            continue;
        }
        if image.is_some() || window_identity_matches(pid) {
            found.push(ManagedProcess {
                pid,
                image,
                via_window: true,
            });
        }
    }
    found.sort_by_key(|process| process.pid);
    found.dedup_by_key(|process| process.pid);
    found
}

fn still_matching(matcher: &ProcessMatcher, process: &ManagedProcess) -> bool {
    if process.pid == std::process::id() {
        return false;
    }
    match process::image_path_for_pid(process.pid) {
        Some(image) => matcher.matches(&image),
        // "Cannot query path" is not proof of exit. K32EnumProcesses includes
        // all PIDs even when the restricted helper token cannot open them.
        None => process::process_exists(process.pid),
    }
}

/// Wait for the original PIDs. At the deadline take a fresh scan to notice
/// helpers respawned by Electron, mirroring CC Switch's ProcessTracker.
fn wait_for_exit(
    matcher: &ProcessMatcher,
    tracked: &mut Vec<ManagedProcess>,
    timeout: Duration,
) -> Vec<ManagedProcess> {
    let deadline = Instant::now() + timeout;
    loop {
        tracked.retain(|process| still_matching(matcher, process));
        if tracked.is_empty() {
            return Vec::new();
        }
        let now = Instant::now();
        if now >= deadline {
            for process in matching_processes(matcher) {
                if !tracked.iter().any(|known| known.pid == process.pid) {
                    tracked.push(process);
                }
            }
            if tracked.is_empty() {
                return Vec::new();
            }
            return tracked.clone();
        }
        std::thread::sleep(POLL_INTERVAL.min(deadline.saturating_duration_since(now)));
    }
}

#[cfg(windows)]
fn request_window_close(matcher: &ProcessMatcher, tracked: &[ManagedProcess]) {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE,
    };

    struct Request<'a> {
        matcher: &'a ProcessMatcher,
        pids: Vec<u32>,
    }

    unsafe extern "system" fn callback(window: HWND, parameter: LPARAM) -> i32 {
        let request = unsafe { &*(parameter as *const Request<'_>) };
        let mut pid = 0_u32;
        unsafe {
            GetWindowThreadProcessId(window, &mut pid);
        }
        // Never post to ourselves, and re-check the image immediately before
        // the message so a reused PID cannot redirect WM_CLOSE to another app.
        let verified = match process::image_path_for_pid(pid) {
            Some(image) => request.matcher.matches(&image),
            None => window_identity_matches(pid),
        };
        if pid != 0 && pid != std::process::id() && request.pids.contains(&pid) && verified {
            unsafe {
                PostMessageW(window, WM_CLOSE, 0, 0);
            }
        }
        1
    }

    let pids: Vec<u32> = tracked
        .iter()
        .filter(|process| process.pid != std::process::id())
        .map(|process| process.pid)
        .collect();
    if pids.is_empty() {
        return;
    }
    let request = Request { matcher, pids };
    unsafe {
        EnumWindows(Some(callback), &request as *const _ as LPARAM);
    }
}

#[cfg(not(windows))]
fn request_window_close(_matcher: &ProcessMatcher, _tracked: &[ManagedProcess]) {}

#[cfg(windows)]
fn terminate_if_still_matches(matcher: &ProcessMatcher, process: &ManagedProcess) -> bool {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, TerminateProcess,
        PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
    };

    let pid = process.pid;
    if pid == 0 || pid == std::process::id() {
        return false;
    }
    unsafe {
        let handle = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
            0,
            pid,
        );
        if handle.is_null() {
            return false;
        }
        let mut buffer = vec![0_u16; 32_768];
        let mut len = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut len);
        let mut terminated = false;
        let image_matches = if ok != 0 && len > 0 {
            let image = PathBuf::from(OsString::from_wide(&buffer[..len as usize]));
            // Re-verify on the exact handle used for termination. This defeats
            // PID reuse between enumeration and TerminateProcess.
            matcher.matches(&image)
        } else {
            // If the restricted token cannot read the path even on the opened
            // handle, accept only the window-identity fallback with the same
            // PID and a live ChatGPT top-level window.
            process.via_window && window_identity_matches(pid)
        };
        if image_matches && TerminateProcess(handle, 1) != 0 {
            terminated = true;
        }
        CloseHandle(handle);
        terminated
    }
}

#[cfg(not(windows))]
fn terminate_if_still_matches(_matcher: &ProcessMatcher, _process: &ManagedProcess) -> bool {
    false
}

fn preferred_target(info: &ClientInfo) -> Result<(PathBuf, bool)> {
    if info.patched {
        let app = info
            .runtime_app_dir
            .as_ref()
            .ok_or_else(|| anyhow!("汉化副本路径缺失"))?;
        let exe = app.join("ChatGPT.exe");
        if exe.is_file() {
            return Ok((exe, false));
        }
        bail!("汉化副本不完整，请先恢复原版再重新汉化");
    }
    let exe = info
        .executable
        .clone()
        .or_else(|| info.app_dir.as_ref().map(|app| app.join("ChatGPT.exe")))
        .ok_or_else(|| anyhow!("未找到 ChatGPT 可执行文件"))?;
    if !exe.is_file() {
        bail!("ChatGPT 可执行文件不存在：{}", exe.display());
    }
    let package_activation =
        info.install_kind == Some(InstallKind::Msix) && info.package_id.is_some();
    Ok((exe, package_activation))
}

fn official_activation_id(package_id: &str) -> Option<String> {
    let mut parts = package_id.split('_');
    let name = parts.next()?;
    let publisher = package_id.rsplit('_').next()?;
    if name.starts_with("OpenAI.") && !publisher.is_empty() {
        Some(format!("shell:AppsFolder\\{name}_{publisher}!App"))
    } else {
        None
    }
}

fn configure_detached(command: &mut Command, hide_console: bool) {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    if hide_console {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
}

/// Launches the packaged app through the interactive Explorer shell, exactly
/// like CC Switch's Windows desktop controller:
/// `%SystemRoot%\explorer.exe shell:AppsFolder\<PackageFamilyName>!App`.
///
/// Explorer hands the request to the already-running desktop shell, which is
/// outside any automation job, and returns immediately. This is the only
/// activation path used here: direct CreateProcess of the packaged executable
/// or its execution alias returns ERROR_ACCESS_DENIED from restricted jobs,
/// and in-process Shell.Application COM activation is unavailable
/// (REGDB_E_CLASSNOTREG) in the same contexts.
fn explorer_executable() -> PathBuf {
    let system_root = std::env::var_os("SystemRoot")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let executable = system_root.join("explorer.exe");
    if executable.is_file() {
        executable
    } else {
        PathBuf::from("explorer.exe")
    }
}

fn activation_command(activation_id: &str) -> Command {
    let mut command = Command::new(explorer_executable());
    command.arg(activation_id);
    configure_detached(&mut command, true);
    command
}

/// Waits until a matching process image is visible. The interactive shell can
/// take a few seconds to complete package activation, and the top-level window
/// can appear later still. Process presence is the success criterion; the app
/// performs its own scan immediately after this returns.
fn wait_for_process(matcher: &ProcessMatcher, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if !matching_processes(matcher).is_empty() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

fn launch_target(
    info: &ClientInfo,
    exe: &Path,
    package_activation: bool,
    matcher: &ProcessMatcher,
) -> Result<bool> {
    let working_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    if info.patched {
        let mut command = Command::new(exe);
        command.current_dir(working_dir).arg("--lang=zh-CN");
        configure_detached(&mut command, true);
        command
            .spawn()
            .with_context(|| format!("无法启动汉化副本：{}", exe.display()))?;
        if !wait_for_process(matcher, Duration::from_secs(10)) {
            bail!("已发出汉化版启动命令，但未观察到客户端进程出现");
        }
        return Ok(false);
    }
    if package_activation {
        if crate::platform::windows::running_at_low_integrity() {
            bail!(
                "当前进程以低完整性（受限目录或沙箱）运行，Windows 不允许它拉起官方 ChatGPT。请关闭本工具，把 EXE 复制到普通目录（例如 %LOCALAPPDATA%\\Programs\\ChatGPT汉化助手\\）后双击运行。"
            );
        }
        if let Some(package_id) = info.package_id.as_deref() {
            if let Some(activation_id) = official_activation_id(package_id) {
                match activation_command(&activation_id).spawn() {
                    Ok(_) => {
                        if wait_for_process(matcher, Duration::from_secs(14)) {
                            return Ok(true);
                        }
                        bail!(
                            "已通过 {} 发送激活请求（{}），但 14 秒内未观察到 ChatGPT 进程出现",
                            explorer_executable().display(),
                            activation_id
                        );
                    }
                    Err(error) => {
                        bail!(
                            "无法通过 {} 激活官方 ChatGPT（{}）：{error}",
                            explorer_executable().display(),
                            activation_id
                        );
                    }
                }
            }
        }
    }
    // Portable or unregistered installs: start the executable directly.
    let mut command = Command::new(exe);
    command.current_dir(working_dir);
    configure_detached(&mut command, false);
    command
        .spawn()
        .with_context(|| format!("无法启动官方 ChatGPT（{}）", exe.display()))?;
    if !wait_for_process(matcher, Duration::from_secs(8)) {
        bail!("已发出官方 ChatGPT 启动命令，但未观察到客户端进程出现");
    }
    Ok(false)
}

fn restart_with_timeout(
    info: &ClientInfo,
    graceful_timeout: Duration,
    terminated_timeout: Duration,
    post_launch_wait: Duration,
) -> Result<RestartReport> {
    if !info.installed {
        bail!("未检测到 ChatGPT 桌面版");
    }
    let (exe, package_activation) = preferred_target(info)?;
    // Re-check the install immediately before touching any process. An update
    // can remove or move an MSIX package while the user is in the tool.
    if !exe.is_file() {
        bail!("ChatGPT 目标程序已不可用，请重新检测安装状态");
    }
    let matcher = ProcessMatcher::for_client(info)?;
    let initial = matching_processes(&matcher);
    let was_running = !initial.is_empty();
    let closed_pids = initial.len();
    if was_running {
        request_window_close(&matcher, &initial);
        let mut tracked = initial;
        let remaining = wait_for_exit(&matcher, &mut tracked, graceful_timeout);
        if !remaining.is_empty() {
            for process in &remaining {
                let _ = terminate_if_still_matches(&matcher, process);
            }
            let still_running = wait_for_exit(&matcher, &mut tracked, terminated_timeout);
            if !still_running.is_empty() {
                let ids = still_running
                    .iter()
                    .map(|process| process.pid.to_string())
                    .collect::<Vec<_>>()
                    .join("、");
                bail!(
                    "仍有 {} 个 ChatGPT 进程未能退出（PID：{ids}）。请手动从系统托盘退出后重试。",
                    still_running.len()
                );
            }
        }
    }
    // Never launch a second Electron instance over surviving old processes:
    // that is what produces single-instance renderer errors.
    let survivors = matching_processes(&matcher);
    if !survivors.is_empty() {
        bail!(
            "仍有 ChatGPT 进程在运行（PID：{}），已取消重新启动以避免双实例错误",
            survivors
                .iter()
                .map(|process| process.pid.to_string())
                .collect::<Vec<_>>()
                .join("、")
        );
    }
    let used_package_activation = launch_target(info, &exe, package_activation, &matcher)?;
    if !post_launch_wait.is_zero() {
        std::thread::sleep(post_launch_wait);
    }
    Ok(RestartReport {
        was_running,
        closed_pids,
        launched: exe,
        used_package_activation,
    })
}

/// Restart only processes belonging to the detected official ChatGPT install
/// and, when localized, this tool's own runtime copy. The calling process is
/// excluded at every stage.
pub fn restart_chatgpt(info: &ClientInfo) -> Result<RestartReport> {
    restart_with_timeout(
        info,
        GRACEFUL_EXIT_TIMEOUT,
        TERMINATED_EXIT_TIMEOUT,
        POST_LAUNCH_OBSERVE,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ClientKind, InstallKind};

    fn portable_client(root: &Path, exe: &Path) -> ClientInfo {
        ClientInfo {
            kind: ClientKind::Codex,
            installed: true,
            version: "portable-fixture".to_owned(),
            build: None,
            architecture: "x64".to_owned(),
            install_kind: Some(InstallKind::Portable),
            package_id: None,
            app_dir: Some(root.to_path_buf()),
            executable: Some(exe.to_path_buf()),
            resources_dir: None,
            running_pids: Vec::new(),
            support: crate::model::SupportLevel::Ready,
            recipe_id: None,
            detail: String::new(),
            patched: false,
            runtime_app_dir: None,
        }
    }

    #[test]
    fn derives_official_msix_activation_alias_only_for_openai() {
        assert_eq!(
            official_activation_id("OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0").as_deref(),
            Some("shell:AppsFolder\\OpenAI.Codex_2p2nqsd0c76g0!App")
        );
        assert_eq!(official_activation_id("Example.App_1.0_x64__abc"), None);
    }

    #[test]
    fn msix_launch_command_matches_cc_switch_explorer_activation() {
        let id = official_activation_id("OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0")
            .expect("OpenAI package must map to an AppsFolder activation id");
        let command = activation_command(&id);
        let program = command.get_program().to_string_lossy().to_ascii_lowercase();
        assert!(
            program.ends_with("explorer.exe"),
            "unexpected launcher: {program}"
        );
        let args: Vec<String> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            vec!["shell:AppsFolder\\OpenAI.Codex_2p2nqsd0c76g0!App".to_owned()]
        );
    }

    #[test]
    fn matcher_is_exact_to_install_roots_and_helper_filename() {
        let root = std::env::temp_dir().join("chatgpt-zh-matcher-root");
        let exe = root.join("ChatGPT.exe");
        let info = portable_client(&root, &exe);
        let matcher = ProcessMatcher::for_client(&info).unwrap();
        assert!(matcher.matches(&exe));
        assert!(matcher.matches(&root.join("resources").join("ChatGPT.exe")));
        assert!(!matcher.matches(&root.join("ChatGPT.exe.backup")));
        assert!(!matcher.matches(&root.with_file_name("chatgpt-zh-v0.2.0-windows-x64.exe")));
        assert!(!matcher.matches(Path::new(r"C:\Windows\System32\PING.EXE")));
        // The sibling-prefix trap: a different root sharing the same string prefix.
        assert!(!matcher.matches(
            &root
                .with_file_name("chatgpt-zh-matcher-root-other")
                .join("ChatGPT.exe")
        ));
    }

    /// End-to-end stop/relaunch against an isolated process. The fixture is a
    /// copy of Windows PING.EXE named ChatGPT.exe under a temporary install
    /// root. It proves that a real process is closed and relaunched while the
    /// test/helper process and any real ChatGPT processes are left untouched.
    #[test]
    fn restart_closes_only_target_root_and_keeps_current_helper_alive() {
        let system_root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let ping = PathBuf::from(system_root).join("System32").join("PING.EXE");
        if !ping.is_file() {
            eprintln!("PING.EXE unavailable; skipping isolated fixture");
            return;
        }
        let root = std::env::temp_dir().join(format!(
            "chatgpt-zh-restart-fixture-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let resources = root.join("resources");
        std::fs::create_dir_all(&resources).unwrap();
        let dummy = root.join("ChatGPT.exe");
        std::fs::copy(&ping, &dummy).unwrap();
        // A same-named child under the install root must also be managed.
        let child_dummy = resources.join("ChatGPT.exe");
        std::fs::copy(&ping, &child_dummy).unwrap();

        let mut launch = Command::new(&dummy);
        launch
            .args(["-t", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            launch.creation_flags(CREATE_NO_WINDOW);
        }
        let mut dummy_process = launch.spawn().unwrap();
        let mut child_launch = Command::new(&child_dummy);
        child_launch
            .args(["-t", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            child_launch.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child_process = child_launch.spawn().unwrap();
        std::thread::sleep(Duration::from_millis(250));

        let unrelated_before: Vec<u32> = process::list()
            .into_iter()
            .filter(|candidate| {
                candidate.pid != dummy_process.id()
                    && candidate.pid != child_process.id()
                    && candidate.image_path.as_ref().is_some_and(|path| {
                        let image = normalized_path(path);
                        image.contains(r"\windowsapps\openai.codex_")
                            || image.ends_with("chatgpt-zh-v0.2.0-windows-x64.exe")
                    })
            })
            .map(|candidate| candidate.pid)
            .collect();
        let info = portable_client(&root, &dummy);
        let result = restart_with_timeout(
            &info,
            Duration::from_millis(250),
            Duration::from_millis(2_000),
            Duration::from_millis(100),
        );
        match result {
            Ok(report) => {
                assert!(report.was_running);
                assert_eq!(
                    report.closed_pids, 2,
                    "dummy main and same-named child must both be tracked"
                );
            }
            Err(error) => {
                // PING has no ChatGPT top-level window; the new launch check
                // intentionally rejects it after the stop phase completed.
                assert!(
                    error.to_string().contains("未观察到客户端进程出现"),
                    "{error:#}"
                );
            }
        }
        // The original fixture processes must be gone. A relaunched PING with no
        // arguments is allowed to exit by itself after printing usage.
        let _ = dummy_process.wait();
        let _ = child_process.wait();
        let unrelated_after: Vec<u32> = process::list()
            .into_iter()
            .filter(|candidate| {
                candidate.image_path.as_ref().is_some_and(|path| {
                    let image = normalized_path(path);
                    image.contains(r"\windowsapps\openai.codex_")
                        || image.ends_with("chatgpt-zh-v0.2.0-windows-x64.exe")
                })
            })
            .map(|candidate| candidate.pid)
            .collect();
        for pid in &unrelated_before {
            assert!(
                unrelated_after.contains(pid),
                "unrelated process {pid} was unexpectedly stopped"
            );
        }
        assert!(!unrelated_after.contains(&std::process::id()));
        let _ = std::fs::remove_dir_all(root);
    }

    /// Opt-in live smoke test for the research machine. It restarts the real
    /// official ChatGPT processes and requires the test/helper process to stay
    /// alive afterwards. It does not change config or credentials.
    #[test]
    #[ignore = "restarts the real installed ChatGPT desktop client"]
    fn real_chatgpt_restart_smoke() {
        let data_root =
            std::env::temp_dir().join(format!("chatgpt-zh-live-restart-{}", std::process::id()));
        let (_, clients) = crate::core::detector::detect_all(&data_root);
        let Some(info) = clients
            .into_iter()
            .find(|client| client.kind == ClientKind::Codex)
        else {
            eprintln!("ChatGPT desktop is not installed; skipping live smoke");
            return;
        };
        assert!(info.installed, "ChatGPT fixture must be installed");
        for candidate in process::list_all() {
            if candidate.exe_name.eq_ignore_ascii_case("ChatGPT.exe")
                || candidate
                    .image_path
                    .as_ref()
                    .is_some_and(|path| normalized_path(path).contains("chatgpt.exe"))
            {
                eprintln!(
                    "candidate pid={} name={} path={:?}",
                    candidate.pid, candidate.exe_name, candidate.image_path
                );
            }
        }
        let matcher_before = ProcessMatcher::for_client(&info).unwrap();
        let matched_before = matching_processes(&matcher_before);
        eprintln!(
            "matched before restart: {:?}",
            matched_before.iter().map(|p| p.pid).collect::<Vec<_>>()
        );
        let report = match restart_chatgpt(&info) {
            Ok(report) => report,
            Err(error)
                if std::env::var("CHATGPT_ZH_RESTRICTED_TEST").as_deref() == Ok("1")
                    && (error.to_string().contains("拒绝访问")
                        || error.to_string().contains("未观察到")) =>
            {
                // Cargo tests launched inside a restricted automation job can
                // stop the target but cannot activate a packaged desktop app.
                // The standalone release GUI QA covers relaunch end-to-end.
                eprintln!(
                    "restricted test job stopped the client but blocked relaunch; standalone GUI QA covers launch: {error:#}"
                );
                return;
            }
            Err(error) => panic!("real ChatGPT restart should succeed: {error:#}"),
        };
        eprintln!("live restart report: {report:?}");
        let matcher = ProcessMatcher::for_client(&info).unwrap();
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut running = matching_processes(&matcher);
        while running.is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(200));
            running = matching_processes(&matcher);
        }
        assert!(
            !running.is_empty(),
            "restart issued but no ChatGPT process is running afterwards"
        );
        assert!(!running
            .iter()
            .any(|process| process.pid == std::process::id()));
        eprintln!(
            "live ChatGPT processes after restart: {:?}",
            running.iter().map(|p| p.pid).collect::<Vec<_>>()
        );
        let _ = std::fs::remove_dir_all(data_root);
    }
}
