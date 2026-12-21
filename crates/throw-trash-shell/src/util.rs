use std::ffi::{OsStr, OsString, c_void};
use std::mem::size_of;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::Com::{CoTaskMemAlloc, CoTaskMemFree};
use windows::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW,
};
use windows::Win32::UI::Shell::{IShellItemArray, SIGDN_FILESYSPATH};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::core::PCWSTR;
use windows::core::PWSTR;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn wide_os(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(std::iter::once(0)).collect()
}

pub fn guid_string(guid: &windows::core::GUID) -> String {
    let hex = format!("{:032X}", guid.to_u128());
    format!(
        "{{{}-{}-{}-{}-{}}}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

pub fn capture_anchor() -> [f32; 2] {
    unsafe {
        let mut point = POINT::default();
        if GetCursorPos(&mut point).is_err() {
            return [0.5, 0.5];
        }
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            let width = (info.rcMonitor.right - info.rcMonitor.left).max(1) as f32;
            let height = (info.rcMonitor.bottom - info.rcMonitor.top).max(1) as f32;
            let x = (point.x - info.rcMonitor.left) as f32 / width;
            let y = (point.y - info.rcMonitor.top) as f32 / height;
            return [x.clamp(0.05, 0.95), y.clamp(0.05, 0.95)];
        }
        [0.5, 0.5]
    }
}

pub fn alloc_pwstr(text: &str) -> PWSTR {
    let units: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = units.len() * size_of::<u16>();
    unsafe {
        let raw = CoTaskMemAlloc(bytes) as *mut u16;
        if raw.is_null() {
            return PWSTR(std::ptr::null_mut());
        }
        std::ptr::copy_nonoverlapping(units.as_ptr(), raw, units.len());
        PWSTR(raw)
    }
}

pub fn module_path() -> Option<PathBuf> {
    let mut buffer = vec![0u16; 32_768];
    // The host can be regsvr32, Explorer or the packaged COM surrogate.
    let mut module = HMODULE::default();
    unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(module_path as *const () as *const u16),
            &mut module,
        )
        .ok()?;
    }
    let len = unsafe { GetModuleFileNameW(Some(module), &mut buffer) } as usize;
    if len == 0 || len >= buffer.len() {
        return None;
    }
    Some(PathBuf::from(OsString::from_wide(&buffer[..len])))
}

pub fn exe_path() -> PathBuf {
    if let Some(path) = std::env::var_os("THROW_TRASH_EXE").map(PathBuf::from)
        && path.is_file()
    {
        return path;
    }
    module_path()
        .map(|dll| dll.with_file_name("throw-trash.exe"))
        .unwrap_or_default()
}

pub fn icon_location() -> String {
    let exe = exe_path();
    if exe.is_file() {
        format!("{},0", exe.display())
    } else {
        String::new()
    }
}

pub fn extract_paths(items: &IShellItemArray) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let count = unsafe { items.GetCount() }.unwrap_or(0);
    for index in 0..count {
        let Ok(item) = (unsafe { items.GetItemAt(index) }) else {
            continue;
        };
        let Ok(name) = (unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }) else {
            continue;
        };
        let text = unsafe { OsString::from_wide(name.as_wide()) };
        unsafe { CoTaskMemFree(Some(name.0.cast::<c_void>())) };
        if !text.is_empty() {
            paths.push(PathBuf::from(text));
        }
    }
    paths
}

pub fn write_command_string(
    pszname: PWSTR,
    cchmax: u32,
    utype: u32,
    label: &str,
) -> windows::core::Result<()> {
    use windows::Win32::UI::Shell::{GCS_HELPTEXTW, GCS_VERBW};
    if pszname.0.is_null() || cchmax == 0 {
        return Ok(());
    }
    let wide = matches!(utype, GCS_HELPTEXTW | GCS_VERBW) || utype == 0xF;
    if wide {
        let units: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
        let target = pszname.0 as *mut u16;
        let count = units.len().min(cchmax as usize);
        unsafe {
            std::ptr::copy_nonoverlapping(units.as_ptr(), target, count);
            *target.add(count - 1) = 0;
        }
    } else {
        let bytes: Vec<u8> = label.bytes().chain(std::iter::once(0)).collect();
        let target = pszname.0 as *mut u8;
        let count = bytes.len().min(cchmax as usize);
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), target, count);
            *target.add(count - 1) = 0;
        }
    }
    Ok(())
}
