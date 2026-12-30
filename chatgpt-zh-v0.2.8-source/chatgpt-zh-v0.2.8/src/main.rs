#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod adapters;
mod app;
mod core;
mod localization;
mod model;
mod net;
mod platform;
mod providers;
mod theme;
mod ui;
mod updater;
mod usage;
mod util;

fn main() {
    let Some(_single_instance) = platform::single_instance::acquire() else {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                MessageBoxW, MB_ICONINFORMATION, MB_OK,
            };
            let title: Vec<u16> = "ChatGPT 汉化助手"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let message: Vec<u16> =
                "ChatGPT 汉化助手已经在运行。\n请切换到已打开的窗口；不要同时运行多个实例。"
                    .encode_utf16()
                    .chain(std::iter::once(0))
                    .collect();
            MessageBoxW(
                std::ptr::null_mut(),
                message.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONINFORMATION,
            );
        }
        return;
    };
    if let Err(error) = app::run() {
        let message = format!("ChatGPT 汉化助手启动失败：{error:#}");
        util::append_log(&util::data_root(), "FATAL", &message);
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
            let title: Vec<u16> = "ChatGPT 汉化助手"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let body: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
            MessageBoxW(
                std::ptr::null_mut(),
                body.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}
