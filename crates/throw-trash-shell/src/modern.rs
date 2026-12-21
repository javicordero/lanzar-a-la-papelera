use std::cell::Cell;

use throw_trash_core::i18n::text;
use windows::Win32::Foundation::E_NOTIMPL;
use windows::Win32::System::Com::IBindCtx;
use windows::Win32::UI::Shell::{
    ECF_DEFAULT, ECS_ENABLED, ECS_HIDDEN, IEnumExplorerCommand, IExplorerCommand,
    IExplorerCommand_Impl, IShellItemArray,
};
use windows::core::{BOOL, GUID, PWSTR, Ref, Result, implement};

use crate::launcher;
use crate::util;

#[implement(IExplorerCommand)]
pub struct ExplorerCommand {
    anchor: Cell<Option<[f32; 2]>>,
    _live: crate::LiveGuard,
}

impl ExplorerCommand {
    pub fn new() -> Self {
        Self {
            anchor: Cell::new(None),
            _live: crate::LiveGuard::new(),
        }
    }

    fn note_cursor(&self) {
        // Refresh on every menu build so a dismissed menu never leaves a stale
        // anchor for the next invocation.
        self.anchor.set(Some(util::capture_anchor()));
    }
}

impl IExplorerCommand_Impl for ExplorerCommand_Impl {
    fn GetTitle(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        self.note_cursor();
        Ok(util::alloc_pwstr(&crate::menu_label()))
    }

    fn GetIcon(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        Ok(util::alloc_pwstr(&util::icon_location()))
    }

    fn GetToolTip(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetCanonicalName(&self) -> Result<GUID> {
        Ok(crate::CLSID_MODERN)
    }

    fn GetState(&self, psiitemarray: Ref<'_, IShellItemArray>, _foktobeslow: BOOL) -> Result<u32> {
        self.note_cursor();
        let has_paths = psiitemarray
            .as_ref()
            .map(|items| !util::extract_paths(items).is_empty())
            .unwrap_or(false);
        Ok(if has_paths {
            ECS_ENABLED.0 as u32
        } else {
            ECS_HIDDEN.0 as u32
        })
    }

    fn Invoke(
        &self,
        psiitemarray: Ref<'_, IShellItemArray>,
        _pbc: Ref<'_, IBindCtx>,
    ) -> Result<()> {
        let paths = psiitemarray
            .as_ref()
            .map(util::extract_paths)
            .unwrap_or_default();
        if paths.is_empty() {
            return Ok(());
        }
        let anchor = self.anchor.take().unwrap_or_else(util::capture_anchor);
        if let Err(error) = launcher::launch_overlay(&paths, anchor) {
            eprintln!("throw-trash-shell: {error}");
        }
        Ok(())
    }

    fn GetFlags(&self) -> Result<u32> {
        Ok(ECF_DEFAULT.0 as u32)
    }

    fn EnumSubCommands(&self) -> Result<IEnumExplorerCommand> {
        Err(E_NOTIMPL.into())
    }
}

#[allow(dead_code)]
fn _keep_locale_import() -> String {
    text(crate::current_locale(), "overlay.title")
}
