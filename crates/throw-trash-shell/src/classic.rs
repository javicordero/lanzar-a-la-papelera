use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::mem::size_of;
use std::path::PathBuf;

use windows::Win32::Foundation::{E_FAIL, E_INVALIDARG};
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Registry::HKEY;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    CMF_DEFAULTONLY, CMINVOKECOMMANDINFO, GCS_VERBW, IContextMenu, IContextMenu_Impl,
    IShellExtInit, IShellExtInit_Impl, IShellItemArray, SHCreateShellItemArrayFromDataObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HMENU, InsertMenuItemW, MENUITEMINFOW, MFT_STRING, MIIM_FTYPE, MIIM_ID, MIIM_STRING,
};
use windows::core::{BOOL, HRESULT, IUnknown, Ref, Result, implement};

use crate::launcher;
use crate::util;

#[implement(IContextMenu, IShellExtInit)]
pub struct ClassicMenu {
    paths: RefCell<Vec<PathBuf>>,
    anchor: Cell<Option<[f32; 2]>>,
    _live: crate::LiveGuard,
}

impl ClassicMenu {
    pub fn new() -> Self {
        Self {
            paths: RefCell::new(Vec::new()),
            anchor: Cell::new(None),
            _live: crate::LiveGuard::new(),
        }
    }
}

impl IShellExtInit_Impl for ClassicMenu_Impl {
    fn Initialize(
        &self,
        _pidlfolder: *const ITEMIDLIST,
        pdtobj: Ref<'_, IDataObject>,
        _hkeyprogid: HKEY,
    ) -> Result<()> {
        self.anchor.set(Some(util::capture_anchor()));
        let paths = pdtobj
            .as_ref()
            .and_then(|object| unsafe {
                SHCreateShellItemArrayFromDataObject::<_, IShellItemArray>(object).ok()
            })
            .map(|items| util::extract_paths(&items))
            .unwrap_or_default();
        *self.paths.borrow_mut() = paths;
        Ok(())
    }
}

impl IContextMenu_Impl for ClassicMenu_Impl {
    fn QueryContextMenu(
        &self,
        hmenu: HMENU,
        indexmenu: u32,
        idcmdfirst: u32,
        idcmdlast: u32,
        uflags: u32,
    ) -> HRESULT {
        if uflags & CMF_DEFAULTONLY != 0 || idcmdfirst > idcmdlast || self.paths.borrow().is_empty()
        {
            return HRESULT(0);
        }
        let mut label = util::wide(&crate::menu_label());
        let info = MENUITEMINFOW {
            cbSize: size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_ID | MIIM_STRING | MIIM_FTYPE,
            fType: MFT_STRING,
            wID: idcmdfirst,
            dwTypeData: windows::core::PWSTR(label.as_mut_ptr()),
            cch: (label.len().saturating_sub(1)) as u32,
            ..Default::default()
        };
        match unsafe { InsertMenuItemW(hmenu, indexmenu, true, &info) } {
            Ok(()) => HRESULT(1),
            Err(_) => HRESULT(0x80004005u32 as i32),
        }
    }

    fn InvokeCommand(&self, pici: *const CMINVOKECOMMANDINFO) -> Result<()> {
        if pici.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let verb = unsafe { (*pici).lpVerb.0 as usize };
        if verb != 0 {
            if verb <= 0xffff {
                return Ok(());
            }
            let name =
                unsafe { std::ffi::CStr::from_ptr((*pici).lpVerb.0.cast()) }.to_string_lossy();
            if name != "throw-trash" {
                return Ok(());
            }
        }
        let paths = self.paths.borrow().clone();
        if paths.is_empty() {
            return Ok(());
        }
        let anchor = self.anchor.take().unwrap_or_else(util::capture_anchor);
        if let Err(error) = launcher::launch_overlay(&paths, anchor) {
            eprintln!("throw-trash-shell: {error}");
        }
        Ok(())
    }

    fn GetCommandString(
        &self,
        idcmd: usize,
        utype: u32,
        _preserved: *const u32,
        pszname: windows::core::PSTR,
        cchmax: u32,
    ) -> Result<()> {
        if idcmd != 0 {
            return Err(E_FAIL.into());
        }
        if utype == 2 || utype == 6 {
            return Ok(());
        }
        let value = if utype == GCS_VERBW || utype == 0 {
            "throw-trash".to_owned()
        } else {
            crate::menu_label()
        };
        util::write_command_string(
            windows::core::PWSTR(pszname.0.cast::<u16>()),
            cchmax,
            utype,
            &value,
        )
    }
}

// Keep the unused hand-written import checked on all toolchains.
#[allow(dead_code)]
fn _assert_interfaces(_: Option<&IContextMenu>, _: Option<&IShellExtInit>, _: Option<&IUnknown>) {}

#[allow(dead_code)]
const _UNUSED_PTR: *const c_void = std::ptr::null();
#[allow(dead_code)]
fn _assert_bool(_: BOOL) {}
