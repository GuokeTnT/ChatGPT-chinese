//! Minimal read/write access to Windows' inbox `winsqlite3.dll`.
//!
//! Avoiding a bundled C SQLite keeps the project to a pure Rust build while
//! still giving us transactional updates of Codex's state database.

#![allow(non_camel_case_types)]

use anyhow::{anyhow, bail, Context, Result};
use std::ffi::{c_char, c_int, c_uchar, c_void, CStr, CString};
use std::path::Path;
use std::ptr;

#[repr(C)]
struct sqlite3 {
    _private: [u8; 0],
}

#[repr(C)]
struct sqlite3_stmt {
    _private: [u8; 0],
}

type Destructor = Option<unsafe extern "C" fn(*mut c_void)>;

#[link(name = "winsqlite3", kind = "raw-dylib")]
unsafe extern "system" {
    fn sqlite3_open(filename: *const c_char, database: *mut *mut sqlite3) -> c_int;
    fn sqlite3_close(database: *mut sqlite3) -> c_int;
    fn sqlite3_busy_timeout(database: *mut sqlite3, milliseconds: c_int) -> c_int;
    fn sqlite3_exec(
        database: *mut sqlite3,
        sql: *const c_char,
        callback: Option<
            unsafe extern "C" fn(*mut c_void, c_int, *mut *mut c_char, *mut *mut c_char) -> c_int,
        >,
        arg: *mut c_void,
        error_message: *mut *mut c_char,
    ) -> c_int;
    fn sqlite3_free(pointer: *mut c_void);
    fn sqlite3_errmsg(database: *mut sqlite3) -> *const c_char;
    fn sqlite3_prepare_v2(
        database: *mut sqlite3,
        sql: *const c_char,
        length: c_int,
        statement: *mut *mut sqlite3_stmt,
        tail: *mut *mut c_char,
    ) -> c_int;
    fn sqlite3_bind_text(
        statement: *mut sqlite3_stmt,
        index: c_int,
        text: *const c_char,
        length: c_int,
        destructor: Destructor,
    ) -> c_int;
    fn sqlite3_step(statement: *mut sqlite3_stmt) -> c_int;
    fn sqlite3_column_text(statement: *mut sqlite3_stmt, column: c_int) -> *const c_uchar;
    fn sqlite3_column_bytes(statement: *mut sqlite3_stmt, column: c_int) -> c_int;
    fn sqlite3_finalize(statement: *mut sqlite3_stmt) -> c_int;
}

const SQLITE_OK: c_int = 0;
const SQLITE_ROW: c_int = 100;
const SQLITE_DONE: c_int = 101;

pub struct Database {
    handle: *mut sqlite3,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let display = path.display().to_string();
        let c_path = CString::new(display.as_bytes()).context("数据库路径包含 NUL 字符")?;
        let mut handle: *mut sqlite3 = ptr::null_mut();
        let code = unsafe { sqlite3_open(c_path.as_ptr(), &mut handle) };
        if code != SQLITE_OK || handle.is_null() {
            let message = if handle.is_null() {
                format!("sqlite3_open 返回 {code}")
            } else {
                let message = unsafe { error_message(handle) };
                unsafe { sqlite3_close(handle) };
                message
            };
            bail!("无法打开状态数据库 {display}：{message}");
        }
        let db = Self { handle };
        unsafe {
            sqlite3_busy_timeout(db.handle, 3000);
        }
        Ok(db)
    }

    fn message(&self) -> String {
        unsafe { error_message(self.handle) }
    }

    pub fn execute_batch(&self, sql: &str) -> Result<()> {
        let c_sql = CString::new(sql).context("SQL 文本包含 NUL")?;
        let mut error: *mut c_char = ptr::null_mut();
        let code = unsafe {
            sqlite3_exec(
                self.handle,
                c_sql.as_ptr(),
                None,
                ptr::null_mut(),
                &mut error,
            )
        };
        if code != SQLITE_OK {
            let message = if error.is_null() {
                self.message()
            } else {
                let message = unsafe { CStr::from_ptr(error) }
                    .to_string_lossy()
                    .to_string();
                unsafe { sqlite3_free(error.cast()) };
                message
            };
            bail!("SQLite 执行失败（{code}）：{message}");
        }
        Ok(())
    }

    fn prepare(&self, sql: &str, binds: &[&str]) -> Result<*mut sqlite3_stmt> {
        let c_sql = CString::new(sql).context("SQL 文本包含 NUL")?;
        let mut statement: *mut sqlite3_stmt = ptr::null_mut();
        let code = unsafe {
            sqlite3_prepare_v2(
                self.handle,
                c_sql.as_ptr(),
                -1,
                &mut statement,
                ptr::null_mut(),
            )
        };
        if code != SQLITE_OK || statement.is_null() {
            bail!("SQLite 预编译失败（{code}）：{}", self.message());
        }
        for (offset, value) in binds.iter().enumerate() {
            let c_value = CString::new(*value).context("SQL 绑定值包含 NUL")?;
            // SQLITE_TRANSIENT (-1) makes SQLite copy the string immediately.
            let destructor: Destructor = unsafe { std::mem::transmute::<isize, Destructor>(-1) };
            let code = unsafe {
                sqlite3_bind_text(
                    statement,
                    (offset + 1) as c_int,
                    c_value.as_ptr(),
                    c_value.as_bytes().len() as c_int,
                    destructor,
                )
            };
            if code != SQLITE_OK {
                unsafe { sqlite3_finalize(statement) };
                bail!("SQLite 绑定参数失败（{code}）：{}", self.message());
            }
        }
        Ok(statement)
    }

    pub fn execute(&self, sql: &str, binds: &[&str]) -> Result<()> {
        let statement = self.prepare(sql, binds)?;
        let code = unsafe { sqlite3_step(statement) };
        unsafe { sqlite3_finalize(statement) };
        if code != SQLITE_DONE && code != SQLITE_ROW {
            bail!("SQLite 写入失败（{code}）：{}", self.message());
        }
        Ok(())
    }

    pub fn query_optional(&self, sql: &str, binds: &[&str]) -> Result<Option<String>> {
        let statement = self.prepare(sql, binds)?;
        let code = unsafe { sqlite3_step(statement) };
        let result = if code == SQLITE_ROW {
            let pointer = unsafe { sqlite3_column_text(statement, 0) };
            let length = unsafe { sqlite3_column_bytes(statement, 0) };
            if pointer.is_null() {
                Ok(Some(String::new()))
            } else {
                let bytes = unsafe { std::slice::from_raw_parts(pointer, length.max(0) as usize) };
                Ok(Some(String::from_utf8_lossy(bytes).into_owned()))
            }
        } else if code == SQLITE_DONE {
            Ok(None)
        } else {
            Err(anyhow!("SQLite 查询失败（{code}）：{}", self.message()))
        };
        unsafe { sqlite3_finalize(statement) };
        result
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                sqlite3_close(self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}

unsafe fn error_message(handle: *mut sqlite3) -> String {
    let pointer = unsafe { sqlite3_errmsg(handle) };
    if pointer.is_null() {
        "未知 SQLite 错误".to_owned()
    } else {
        unsafe { CStr::from_ptr(pointer) }
            .to_string_lossy()
            .into_owned()
    }
}
