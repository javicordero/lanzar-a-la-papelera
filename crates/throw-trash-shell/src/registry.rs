use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
    RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW,
};
use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
use windows::core::PCWSTR;

use crate::util;

fn set_value(key: &HKEY, name: &str, value: &str) -> Result<(), String> {
    let name = util::wide(name);
    let value = util::wide(value);
    let bytes = unsafe {
        std::slice::from_raw_parts(value.as_ptr().cast::<u8>(), value.len() * size_of::<u16>())
    };
    let status = unsafe { RegSetValueExW(*key, PCWSTR(name.as_ptr()), None, REG_SZ, Some(bytes)) };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!("RegSetValueExW failed: {}", status.0))
    }
}

fn create_and_set(subkey: &str, values: &[(&str, &str)]) -> Result<(), String> {
    let subkey = util::wide(subkey);
    let mut key = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!(
            "RegCreateKeyExW failed for {}: {}",
            String::from_utf16_lossy(&subkey[..subkey.len().saturating_sub(1)]),
            status.0
        ));
    }
    let mut result = Ok(());
    for (name, value) in values {
        if let Err(error) = set_value(&key, name, value) {
            result = Err(error);
            break;
        }
    }
    unsafe {
        let _ = RegCloseKey(key);
    };
    result
}

fn delete_tree(subkey: &str) {
    let subkey = util::wide(subkey);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(subkey.as_ptr()));
    }
}

fn notify_shell() {
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
}

/// Register the classic per-user context-menu handler under HKCU.
pub fn register_classic() -> Result<(), String> {
    let dll = util::module_path().ok_or("Could not locate the shell DLL")?;
    let dll = dll.to_string_lossy().into_owned();
    let clsid = util::guid_string(&crate::CLSID_CLASSIC);
    let class_key = format!("Software\\Classes\\CLSID\\{clsid}");
    let server_key = format!("{class_key}\\InprocServer32");
    create_and_set(&class_key, &[("", "Throw to Trash Explorer bridge")])?;
    create_and_set(&server_key, &[("", &dll), ("ThreadingModel", "Apartment")])?;
    for root in ["*", "Directory"] {
        let key = format!("Software\\Classes\\{root}\\shellex\\ContextMenuHandlers\\ThrowToTrash");
        create_and_set(&key, &[("", &clsid)])?;
    }
    notify_shell();
    Ok(())
}

pub fn unregister_classic() {
    let clsid = util::guid_string(&crate::CLSID_CLASSIC);
    delete_tree(&format!("Software\\Classes\\CLSID\\{clsid}"));
    for root in ["*", "Directory"] {
        delete_tree(&format!(
            "Software\\Classes\\{root}\\shellex\\ContextMenuHandlers\\ThrowToTrash"
        ));
    }
    notify_shell();
}

#[allow(dead_code)]
fn _keep_c_void(_: *mut c_void) {}
