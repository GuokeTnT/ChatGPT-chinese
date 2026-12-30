use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct ProcessInfo {
    pub pid: u32,
    pub image_path: Option<PathBuf>,
    pub exe_name: String,
}

#[cfg(windows)]
mod windows {
    use super::*;
    use std::ffi::OsString;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn K32EnumProcesses(process_ids: *mut u32, bytes: u32, needed: *mut u32) -> i32;
    }

    unsafe fn wide_to_string(wide: &[u16]) -> String {
        let len = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
        String::from_utf16_lossy(&wide[..len])
    }

    unsafe fn query_path(pid: u32) -> Option<PathBuf> {
        let handle: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buffer = vec![0_u16; 32_768];
        let mut len = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 || len == 0 {
            None
        } else {
            Some(PathBuf::from(OsString::from_wide(&buffer[..len as usize])))
        }
    }

    fn enumerate(filter_clients: bool) -> Vec<ProcessInfo> {
        let mut result = Vec::new();
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
                return result;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
            let mut ok = Process32FirstW(snapshot, &mut entry) != 0;
            while ok {
                let exe_name = wide_to_string(&entry.szExeFile);
                let lower = exe_name.to_ascii_lowercase();
                let is_client = lower == "chatgpt.exe"
                    || lower == "codex.exe"
                    || lower == "chatgpt-desktop.exe"
                    || lower.starts_with("openai.codex");
                if !filter_clients || is_client {
                    result.push(ProcessInfo {
                        pid: entry.th32ProcessID,
                        image_path: query_path(entry.th32ProcessID),
                        exe_name,
                    });
                }
                ok = Process32NextW(snapshot, &mut entry) != 0;
            }
            CloseHandle(snapshot);
        }
        result
    }

    pub fn list() -> Vec<ProcessInfo> {
        enumerate(true)
    }

    pub fn image_path_for_pid(pid: u32) -> Option<PathBuf> {
        unsafe { query_path(pid) }
    }

    pub fn process_exists(pid: u32) -> bool {
        enumerate_process_ids().contains(&pid)
    }

    fn enumerate_process_ids() -> Vec<u32> {
        let mut capacity = 4096_usize;
        loop {
            let mut process_ids = vec![0_u32; capacity];
            let mut needed = 0_u32;
            let bytes = (process_ids.len() * std::mem::size_of::<u32>()) as u32;
            let ok = unsafe { K32EnumProcesses(process_ids.as_mut_ptr(), bytes, &mut needed) };
            if ok == 0 {
                return Vec::new();
            }
            let count = (needed as usize / std::mem::size_of::<u32>()).min(process_ids.len());
            if count < process_ids.len() || capacity >= 131_072 {
                process_ids.truncate(count);
                process_ids.retain(|pid| *pid != 0);
                return process_ids;
            }
            capacity = (capacity * 2).min(131_072);
        }
    }

    /// K32EnumProcesses returns every PID in the system even when a restricted
    /// token cannot open a particular process. Image-path lookups may fail for
    /// an existing process, so "query failed" must not be treated as "exited".
    pub fn list_all() -> Vec<ProcessInfo> {
        enumerate_process_ids()
            .into_iter()
            .map(|pid| {
                let image = unsafe { query_path(pid) };
                let exe_name = image
                    .as_ref()
                    .and_then(|path| path.file_name())
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                ProcessInfo {
                    pid,
                    image_path: image,
                    exe_name,
                }
            })
            .collect()
    }
}

#[cfg(windows)]
pub use windows::{image_path_for_pid, list, list_all, process_exists};

#[cfg(not(windows))]
pub fn list() -> Vec<ProcessInfo> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn list_all() -> Vec<ProcessInfo> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn image_path_for_pid(_pid: u32) -> Option<PathBuf> {
    None
}

#[cfg(not(windows))]
pub fn process_exists(_pid: u32) -> bool {
    false
}
