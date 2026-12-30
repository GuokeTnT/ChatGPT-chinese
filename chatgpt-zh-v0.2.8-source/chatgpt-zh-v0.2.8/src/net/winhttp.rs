//! Small blocking HTTPS client built on Windows' inbox WinHTTP.
//!
//! It is used only for explicit, user-triggered provider checks. No request is
//! sent automatically at startup, and API keys are never written to logs.

#![allow(non_camel_case_types)]

use anyhow::{anyhow, bail, Context, Result};
use std::time::Instant;
use url::Url;

#[derive(Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
    pub elapsed_ms: u128,
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::c_void;
    use std::ptr;

    type Hinternet = *mut c_void;
    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
    const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
    const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;

    #[link(name = "winhttp", kind = "raw-dylib")]
    unsafe extern "system" {
        fn WinHttpOpen(
            agent: *const u16,
            access_type: u32,
            proxy: *const u16,
            proxy_bypass: *const u16,
            flags: u32,
        ) -> Hinternet;
        fn WinHttpConnect(
            session: Hinternet,
            server: *const u16,
            port: u16,
            reserved: u32,
        ) -> Hinternet;
        fn WinHttpOpenRequest(
            connect: Hinternet,
            verb: *const u16,
            object: *const u16,
            version: *const u16,
            referrer: *const u16,
            accept_types: *const *const u16,
            flags: u32,
        ) -> Hinternet;
        fn WinHttpSendRequest(
            request: Hinternet,
            headers: *const u16,
            headers_length: u32,
            optional: *mut c_void,
            optional_length: u32,
            total_length: u32,
            context: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(request: Hinternet, reserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(
            request: Hinternet,
            info_level: u32,
            name: *const u16,
            buffer: *mut c_void,
            buffer_length: *mut u32,
            index: *mut u32,
        ) -> i32;
        fn WinHttpReadData(
            request: Hinternet,
            buffer: *mut c_void,
            bytes_to_read: u32,
            bytes_read: *mut u32,
        ) -> i32;
        fn WinHttpSetTimeouts(
            session: Hinternet,
            resolve_timeout: i32,
            connect_timeout: i32,
            send_timeout: i32,
            receive_timeout: i32,
        ) -> i32;
        fn WinHttpCloseHandle(handle: Hinternet) -> i32;
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    struct InternetHandle(Hinternet);
    impl Drop for InternetHandle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    fn last_error(stage: &str) -> anyhow::Error {
        let error = std::io::Error::last_os_error();
        anyhow!("WinHTTP {stage} 失败：{error}")
    }

    pub fn request(
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&[u8]>,
        timeout_ms: i32,
    ) -> Result<HttpResponse> {
        let started = Instant::now();
        let parsed = Url::parse(url).context("请求地址无效")?;
        let https = match parsed.scheme() {
            "https" => true,
            "http" => false,
            _ => bail!("只支持 HTTP(S) 请求"),
        };
        let host = parsed
            .host_str()
            .ok_or_else(|| anyhow!("请求地址缺少主机名"))?;
        let host = host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_owned();
        let port = parsed
            .port_or_known_default()
            .ok_or_else(|| anyhow!("无法确定请求端口"))?;
        let mut object = parsed.path().to_owned();
        if object.is_empty() {
            object.push('/');
        }
        if let Some(query) = parsed.query() {
            object.push('?');
            object.push_str(query);
        }
        let agent = wide("ChatGPT-HanHuaZhuShou/0.2");
        unsafe {
            let session = InternetHandle(WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                ptr::null(),
                ptr::null(),
                0,
            ));
            if session.0.is_null() {
                return Err(last_error("初始化"));
            }
            WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
            let host_w = wide(&host);
            let connect = InternetHandle(WinHttpConnect(session.0, host_w.as_ptr(), port, 0));
            if connect.0.is_null() {
                return Err(last_error("连接"));
            }
            let verb = wide(method);
            let object_w = wide(&object);
            let flags = if https { WINHTTP_FLAG_SECURE } else { 0 };
            let request = InternetHandle(WinHttpOpenRequest(
                connect.0,
                verb.as_ptr(),
                object_w.as_ptr(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                flags,
            ));
            if request.0.is_null() {
                return Err(last_error("创建请求"));
            }
            let mut headers = String::from("Accept: application/json\r\n");
            headers.push_str("Content-Type: application/json\r\n");
            if let Some(token) = bearer {
                headers.push_str("Authorization: Bearer ");
                headers.push_str(token);
                headers.push_str("\r\n");
            }
            headers.push_str("\r\n");
            let headers_w = wide(&headers);
            let (body_ptr, body_len) = body
                .map(|bytes| (bytes.as_ptr() as *mut c_void, bytes.len() as u32))
                .unwrap_or((ptr::null_mut(), 0));
            let sent = WinHttpSendRequest(
                request.0,
                headers_w.as_ptr(),
                u32::MAX,
                body_ptr,
                body_len,
                body_len,
                0,
            );
            if sent == 0 {
                return Err(last_error("发送请求"));
            }
            if WinHttpReceiveResponse(request.0, ptr::null_mut()) == 0 {
                return Err(last_error("读取响应"));
            }
            let mut status: u32 = 0;
            let mut status_len = std::mem::size_of::<u32>() as u32;
            let queried = WinHttpQueryHeaders(
                request.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                ptr::null(),
                &mut status as *mut u32 as *mut c_void,
                &mut status_len,
                ptr::null_mut(),
            );
            if queried == 0 {
                return Err(last_error("读取状态码"));
            }
            let mut body_bytes = Vec::new();
            let mut chunk = [0_u8; 16 * 1024];
            loop {
                let mut read = 0_u32;
                let ok = WinHttpReadData(
                    request.0,
                    chunk.as_mut_ptr() as *mut c_void,
                    chunk.len() as u32,
                    &mut read,
                );
                if ok == 0 {
                    return Err(last_error("读取响应正文"));
                }
                if read == 0 {
                    break;
                }
                if body_bytes.len() + read as usize > MAX_RESPONSE_BYTES {
                    bail!("供应商响应超过 4 MiB 上限，已停止读取");
                }
                body_bytes.extend_from_slice(&chunk[..read as usize]);
            }
            Ok(HttpResponse {
                status: status as u16,
                body: body_bytes,
                elapsed_ms: started.elapsed().as_millis(),
            })
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;

    pub fn request(
        _method: &str,
        _url: &str,
        _bearer: Option<&str>,
        _body: Option<&[u8]>,
        _timeout_ms: i32,
    ) -> Result<HttpResponse> {
        bail!("供应商连接检查仅支持 Windows")
    }
}

pub fn request(
    method: &str,
    url: &str,
    bearer: Option<&str>,
    body: Option<&[u8]>,
    timeout_ms: i32,
) -> Result<HttpResponse> {
    imp::request(method, url, bearer, body, timeout_ms)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    #[test]
    fn winhttp_get_sends_bearer_and_reads_response() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (tx, rx) = mpsc::channel();
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(std::time::Duration::from_secs(3)))
                .unwrap();
            let mut request = Vec::new();
            let mut buffer = [0_u8; 1024];
            loop {
                let read = socket.read(&mut buffer).unwrap_or(0);
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
                if request.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            let body = br#"{"object":"list","data":[{"id":"demo-model"}]}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            socket.write_all(response.as_bytes()).unwrap();
            socket.write_all(body).unwrap();
            let _ = tx.send(String::from_utf8_lossy(&request).to_string());
        });
        let response = request(
            "GET",
            &format!("http://{address}/v1/models"),
            Some("sk-local-unit-test"),
            None,
            5_000,
        )
        .unwrap();
        assert_eq!(response.status, 200);
        assert!(String::from_utf8_lossy(&response.body).contains("demo-model"));
        let captured = rx.recv_timeout(std::time::Duration::from_secs(4)).unwrap();
        assert!(captured.starts_with("GET /v1/models HTTP/1.1"));
        assert!(captured
            .to_ascii_lowercase()
            .contains("authorization: bearer sk-local-unit-test"));
        server.join().unwrap();
    }
}
