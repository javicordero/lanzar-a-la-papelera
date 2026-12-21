//! Locale detection and tiny platform helpers.

use std::path::PathBuf;
use throw_trash_core::i18n::Locale;

pub fn os_locale_tag() -> Option<String> {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::GetUserDefaultUILanguage;
        let lang = unsafe { GetUserDefaultUILanguage() };
        let primary = lang & 0x03ff;
        Some(if primary == 0x0a { "es" } else { "en" }.to_owned())
    }
    #[cfg(not(windows))]
    {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(|key| std::env::var(key).ok().filter(|v| !v.is_empty()))
    }
}

pub fn locale() -> Locale {
    let env = std::env::var("THROW_TRASH_LANG").ok();
    let os = os_locale_tag();
    Locale::detect(env.as_deref(), os.as_deref())
}

pub fn path_from_wide(units: &[u16]) -> PathBuf {
    #[cfg(windows)]
    {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;
        PathBuf::from(OsString::from_wide(units))
    }
    #[cfg(not(windows))]
    {
        PathBuf::from(String::from_utf16_lossy(units))
    }
}

pub fn error_box(title: &str, message: &str) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        use windows::core::PCWSTR;
        let title: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        let message: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let _ = MessageBoxW(
                None,
                PCWSTR(message.as_ptr()),
                PCWSTR(title.as_ptr()),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("{title}: {message}");
        #[cfg(target_os = "linux")]
        if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some() {
            let _ = std::process::Command::new("notify-send")
                .args(["--icon=user-trash", "--", title, message])
                .status();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_preserves_windows_style_path_text() {
        let units: Vec<u16> = "C:\\Users\\José\\archivo.txt".encode_utf16().collect();
        assert_eq!(
            super::path_from_wide(&units),
            PathBuf::from("C:\\Users\\José\\archivo.txt")
        );
    }
}
