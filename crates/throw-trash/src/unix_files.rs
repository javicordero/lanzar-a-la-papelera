use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry::{Event, WlRegistry},
};

// Only the initial registry snapshot is needed. A second connection would
// consume a launcher's single-use WAYLAND_SOCKET, so avoid probing that case.
#[cfg(target_os = "linux")]
struct Probe;
#[cfg(target_os = "linux")]
impl Dispatch<WlRegistry, GlobalListContents> for Probe {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

#[cfg(target_os = "linux")]
pub fn needs_window() -> bool {
    if std::env::var_os("THROW_TRASH_FULLSCREEN").as_deref() == Some("1".as_ref())
        || std::env::var_os("WAYLAND_SOCKET").is_some()
    {
        return true;
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return false;
    }
    let Ok(conn) = Connection::connect_to_env() else {
        return true;
    };
    let Ok((globals, _)) = registry_queue_init::<Probe>(&conn) else {
        return true;
    };
    !globals
        .contents()
        .with_list(|list| list.iter().any(|g| g.interface == "zwlr_layer_shell_v1"))
}

pub fn selection(args: impl Iterator<Item = std::ffi::OsString>) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for arg in args {
        let path = PathBuf::from(arg);
        if !path.is_absolute()
            || path.file_name().is_none()
            || path
                .components()
                .any(|p| p == std::path::Component::ParentDir)
        {
            return Err(format!(
                "Expected an absolute local path: {}",
                path.display()
            ));
        }
        if seen.insert(path.clone()) {
            paths.push(path);
        }
    }
    if paths.is_empty() {
        return Err("Missing selection after --files".into());
    }
    Ok(paths)
}

// Do not follow the final symlink. Refuse a replacement at the selected name
// if another process moved or replaced the item during the animation.
pub fn identity(path: &Path) -> Result<(u64, u64), String> {
    let meta = path
        .symlink_metadata()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((meta.dev(), meta.ino()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_paths_only() {
        for bad in ["", "/", "../a", "/tmp/..", "smb://host/share", "--demo"] {
            assert!(selection([bad.into()].into_iter()).is_err());
        }
        assert!(selection(std::iter::empty()).is_err());
    }
    #[test]
    fn preserve_native_names_and_order() {
        use std::os::unix::ffi::OsStringExt;
        let a = std::ffi::OsString::from("/tmp/--demo $ ' \nñ");
        let b = std::ffi::OsString::from_vec(b"/tmp/\xff".to_vec());
        assert_eq!(
            selection([a.clone(), b.clone(), a.clone()].into_iter()).unwrap(),
            [PathBuf::from(a), PathBuf::from(b)]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn recycle_in_isolated_data_home() {
        // Only the child changes HOME, so parallel tests keep their own environment.
        if std::env::var_os("THROW_TRASH_TEST_CHILD").is_none() {
            let dir = std::env::temp_dir().join(format!("throw-test-{}", fastrand::u64(..)));
            std::fs::create_dir(&dir).unwrap();
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "unix_files::tests::recycle_in_isolated_data_home",
                ])
                .env("THROW_TRASH_TEST_CHILD", "1")
                .env("HOME", &dir)
                .env("XDG_DATA_HOME", &dir)
                .current_dir(&dir)
                .status()
                .unwrap();
            std::fs::remove_dir_all(dir).unwrap();
            assert!(status.success());
            return;
        }
        let root = std::env::current_dir().unwrap();
        assert_eq!(
            std::env::var_os("XDG_DATA_HOME").as_deref(),
            Some(root.as_os_str())
        );
        let source = root.join("test-selection");
        std::fs::create_dir(&source).unwrap();
        let file = source.join("prueba ñ");
        let folder = source.join("folder");
        let link = source.join("link");
        let target = source.join("kept");
        std::fs::write(&file, "file").unwrap();
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(&target, "kept").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert_ne!(identity(&target).unwrap(), identity(&link).unwrap());
        crate::trash_paths(&[file, folder, link], crate::Locale::Es).unwrap();
        assert!(target.is_file());
        assert!(root.join("Trash/files/prueba ñ").is_file());
        assert!(root.join("Trash/files/folder").is_dir());
        assert!(root.join("Trash/files/link").is_symlink());
        assert!(root.join("Trash/info/prueba ñ.trashinfo").is_file());
    }
}
