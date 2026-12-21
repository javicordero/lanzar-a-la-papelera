#![cfg(windows)]
//! Windows Explorer context-menu bridge for the standalone throw-to-trash utility.
//!
//! Two COM classes share one lightweight launcher:
//! - `CLSID_CLASSIC` implements `IContextMenu` + `IShellExtInit` for per-user
//!   registry registration (Windows 10 and Windows 11 "Show more options").
//! - `CLSID_MODERN` implements `IExplorerCommand` for a sparse MSIX package
//!   (`windows.fileExplorerContextMenus`, loaded through `com:SurrogateServer`).

mod classic;
mod launcher;
mod modern;
mod registry;
mod util;

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{E_FAIL, E_POINTER};
use windows::Win32::System::Com::IClassFactory;
use windows::Win32::System::Com::IClassFactory_Impl;
use windows::core::BOOL;
use windows::core::{GUID, HRESULT, IUnknown, Interface, Ref, implement};

use throw_trash_core::i18n::{Locale, text};

/// Stable CLSID of the classic per-user context-menu handler.
pub const CLSID_CLASSIC: GUID = GUID::from_u128(0xc7a4e8d2_3b6f_4f1a_9d2c_5e8a1b7f6c31);
/// Stable CLSID of the packaged Windows 11 `IExplorerCommand` handler.
pub const CLSID_MODERN: GUID = GUID::from_u128(0xe2b9f6c4_7a1d_4c8e_b3f5_9d6a2e4c8b70);

static LIVE_OBJECTS: AtomicIsize = AtomicIsize::new(0);

pub(crate) struct LiveGuard;
impl LiveGuard {
    pub(crate) fn new() -> Self {
        LIVE_OBJECTS.fetch_add(1, Ordering::SeqCst);
        Self
    }
}
impl Drop for LiveGuard {
    fn drop(&mut self) {
        LIVE_OBJECTS.fetch_sub(1, Ordering::SeqCst);
    }
}

pub(crate) fn menu_label() -> String {
    text(current_locale(), "menu.action")
}

pub(crate) fn current_locale() -> Locale {
    let env = std::env::var("THROW_TRASH_LANG").ok();
    let os = unsafe {
        let lang = windows::Win32::Globalization::GetUserDefaultUILanguage();
        if lang & 0x03ff == 0x0a {
            Some("es".to_owned())
        } else {
            Some("en".to_owned())
        }
    };
    Locale::detect(env.as_deref(), os.as_deref())
}

#[derive(Clone, Copy)]
pub(crate) enum ClassKind {
    Classic,
    Modern,
}

#[implement(IClassFactory)]
struct Factory {
    kind: ClassKind,
    _live: LiveGuard,
}
impl Factory {
    fn new(kind: ClassKind) -> Self {
        Self {
            kind,
            _live: LiveGuard::new(),
        }
    }
}

const CLASS_E_NOAGGREGATION: HRESULT = HRESULT(0x80040110u32 as i32);
const CLASS_E_CLASSNOTAVAILABLE: HRESULT = HRESULT(0x80040111u32 as i32);

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        punkouter: Ref<'_, IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> windows::core::Result<()> {
        if punkouter.as_ref().is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        if ppvobject.is_null() {
            return Err(E_POINTER.into());
        }
        if riid.is_null() {
            return Err(E_POINTER.into());
        }
        let unknown: IUnknown = match self.kind {
            ClassKind::Classic => {
                windows::core::ComObject::new(classic::ClassicMenu::new()).to_interface()
            }
            ClassKind::Modern => {
                windows::core::ComObject::new(modern::ExplorerCommand::new()).to_interface()
            }
        };
        unsafe {
            *ppvobject = std::ptr::null_mut();
            unknown.query(riid, ppvobject).ok()
        }
    }

    fn LockServer(&self, _flock: BOOL) -> windows::core::Result<()> {
        Ok(())
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if rclsid.is_null() || riid.is_null() || ppv.is_null() {
        return E_POINTER;
    }
    unsafe {
        *ppv = std::ptr::null_mut();
        let clsid = *rclsid;
        let kind = if clsid == CLSID_CLASSIC {
            ClassKind::Classic
        } else if clsid == CLSID_MODERN {
            ClassKind::Modern
        } else {
            return CLASS_E_CLASSNOTAVAILABLE;
        };
        let factory: IClassFactory =
            windows::core::ComObject::new(Factory::new(kind)).to_interface();
        factory.query(riid, ppv)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    if LIVE_OBJECTS.load(Ordering::SeqCst) == 0 {
        HRESULT(0)
    } else {
        HRESULT(1)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    match registry::register_classic() {
        Ok(()) => HRESULT(0),
        Err(_) => E_FAIL,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    registry::unregister_classic();
    HRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_and_modern_clsids_are_distinct() {
        assert_ne!(CLSID_CLASSIC, CLSID_MODERN);
    }
}
