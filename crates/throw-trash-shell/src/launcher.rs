use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;

use throw_trash_core::payload::SelectionPayload;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation};
use windows::Win32::Storage::FileSystem::WriteFile;
use windows::Win32::System::Pipes::CreatePipe;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CreateProcessW, PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOW,
};
use windows::core::{PCWSTR, PWSTR};

use crate::util;

/// Start the windowless overlay process and stream the selection over an
/// inherited anonymous pipe. The Explorer UI thread never waits for it.
pub fn launch_overlay(paths: &[PathBuf], anchor: [f32; 2]) -> Result<(), String> {
    let exe = util::exe_path();
    if !exe.is_file() {
        return Err(format!("overlay executable not found: {}", exe.display()));
    }
    let payload = SelectionPayload {
        anchor,
        paths: paths
            .iter()
            .map(|path| path.as_os_str().encode_wide().collect())
            .collect(),
    }
    .encode()
    .map_err(|error| error.to_string())?;

    unsafe {
        let mut read = HANDLE::default();
        let mut write = HANDLE::default();
        CreatePipe(&mut read, &mut write, None, 0)
            .map_err(|error| format!("CreatePipe failed: {error}"))?;
        if let Err(error) = SetHandleInformation(read, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) {
            let _ = CloseHandle(read);
            let _ = CloseHandle(write);
            return Err(format!("SetHandleInformation failed: {error}"));
        }

        let exe_wide = util::wide_os(exe.as_os_str());
        let command = format!("\"{}\" --throw-overlay", exe.display());
        let mut command_wide = util::wide(&command);
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            dwFlags: STARTF_USESTDHANDLES,
            hStdInput: read,
            hStdOutput: HANDLE::default(),
            hStdError: HANDLE::default(),
            ..Default::default()
        };
        let mut process = PROCESS_INFORMATION::default();
        let created = CreateProcessW(
            PCWSTR(exe_wide.as_ptr()),
            Some(PWSTR(command_wide.as_mut_ptr())),
            None,
            None,
            true,
            CREATE_NO_WINDOW,
            None,
            PCWSTR::null(),
            &startup,
            &mut process,
        );
        let _ = CloseHandle(read);
        if let Err(error) = created {
            let _ = CloseHandle(write);
            return Err(format!("CreateProcessW failed: {error}"));
        }
        let _ = CloseHandle(process.hThread);
        let _ = CloseHandle(process.hProcess);

        let live = crate::LiveGuard::new();
        let raw_write = write.0 as usize;
        let spawned = std::thread::Builder::new()
            .name("throw-trash-pipe".to_owned())
            .spawn(move || {
                let _live = live;
                let write = HANDLE(raw_write as *mut std::ffi::c_void);
                let mut offset = 0usize;
                while offset < payload.len() {
                    let mut written = 0u32;
                    let result =
                        WriteFile(write, Some(&payload[offset..]), Some(&mut written), None);
                    if result.is_err() || written == 0 {
                        break;
                    }
                    offset += written as usize;
                }
                let _ = CloseHandle(write);
            });
        if let Err(error) = spawned {
            let _ = CloseHandle(write);
            return Err(format!("could not stream the selection: {error}"));
        }
    }
    Ok(())
}
