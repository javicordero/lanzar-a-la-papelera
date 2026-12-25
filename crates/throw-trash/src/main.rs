#![cfg_attr(windows, windows_subsystem = "windows")]

mod crumple;
mod overlay;
mod platform;
mod theme;
mod ui;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix_files;
mod win_icon;

use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use throw_trash_core::i18n::{Locale, text};
use throw_trash_core::payload::{MAX_PAYLOAD_BYTES, SelectionPayload};
use throw_trash_core::{FileKind, ThrowOutcome};

fn main() {
    if let Err(error) = run() {
        platform::error_box("Lanzar a la papelera / Throw to Trash", &error);
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let mut raw = std::env::args_os().skip(1).peekable();
        let mut anchor = [0.22_f32, 0.32_f32];
        if raw.peek().is_some_and(|a| a == "--anchor") {
            let _ = raw.next();
            if let (Some(ax), Some(ay)) = (raw.next(), raw.next()) {
                if let (Ok(x), Ok(y)) = (
                    ax.to_string_lossy().parse::<f32>(),
                    ay.to_string_lossy().parse::<f32>(),
                ) {
                    if x.is_finite() && y.is_finite() {
                        anchor = [x.clamp(0.05, 0.95), y.clamp(0.05, 0.95)];
                    }
                }
            }
        }
        if raw.peek().is_some_and(|a| a == "--files") {
            let _ = raw.next();
            let paths = unix_files::selection(raw)?;
            return run_throw_overlay(paths, anchor, true);
        }
    }
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("throw-trash {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let overlay_mode = args.iter().any(|a| a == "--throw-overlay");
    let tooling = args.iter().any(|a| {
        matches!(
            a.as_str(),
            "--snap"
                | "--window"
                | "--tree"
                | "--trace"
                | "--script"
                | "--frames"
                | "--strip"
                | "--video"
                | "--html"
                | "--desktop"
                | "--list-windows"
                | "--list-scenes"
                | "--scene"
        )
    });
    if overlay_mode {
        let payload = read_stdin_payload()?;
        let paths = payload
            .paths
            .iter()
            .map(|units| platform::path_from_wide(units))
            .collect();
        return run_throw_overlay(paths, payload.anchor, true);
    }
    if tooling || args.iter().any(|a| a == "--demo") {
        // `--demo some/file.zip` shows that file; a demo never deletes anything.
        let shown = args
            .iter()
            .skip_while(|a| *a != "--demo")
            .nth(1)
            .filter(|a| !a.starts_with('-'))
            .map_or("demo.txt", String::as_str);
        #[cfg(debug_assertions)]
        if let Some(seed) = std::env::var("THROW_TRASH_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
        {
            // Repeatable layouts for scripted captures.
            fastrand::seed(seed);
        }
        // The Windows shell only accepts absolute paths with backslashes.
        let shown = std::path::absolute(shown).unwrap_or_else(|_| shown.into());
        return run_throw_overlay(vec![shown], [0.22, 0.32], false);
    }
    println!(
        "{}: throw-trash --demo",
        text(platform::locale(), "menu.action")
    );
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    println!("throw-trash --files /absolute/path [...]");
    Ok(())
}

fn run_throw_overlay(
    paths: Vec<PathBuf>,
    anchor: [f32; 2],
    read_selection: bool,
) -> Result<(), String> {
    if paths.is_empty() {
        return Err("no selection was received".into());
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let identities = || {
        paths
            .iter()
            .map(|p| unix_files::identity(p))
            .collect::<Result<Vec<_>, _>>()
    };
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let original = if read_selection {
        identities()?
    } else {
        Vec::new()
    };
    let locale = platform::locale();
    let first = &paths[0];
    let is_dir = first.is_dir();
    let file_icon = win_icon::extract_icon(first);
    let kind = FileKind::of_selection(paths.iter().map(|path| {
        if path.is_dir() {
            FileKind::Folder
        } else {
            FileKind::from_path(path)
        }
    }));

    // By default Rune terminates the process on quit. We must return from
    // app.run() to verify the result and recycle only a scored selection.
    rune::orderly_exit();
    let outcome: Arc<Mutex<Option<ThrowOutcome>>> = Arc::new(Mutex::new(None));
    let game = overlay::ThrowGame::new(
        theme::Appearance::Dark,
        anchor,
        file_icon,
        is_dir,
        kind,
        locale,
        outcome.clone(),
    );
    #[cfg(target_os = "linux")]
    let window = unix_files::needs_window();
    #[cfg(not(target_os = "linux"))]
    let window = false;
    if window {
        overlay::run_window(game, read_selection);
    } else {
        let spec = rune::AppSpec::new(
            "Lanzar a la papelera",
            (1.0, 1.0),
            || (),
            |_: &(), _| rune::el(),
        );
        let mut app = rune::App::new(spec).windowless();
        if read_selection {
            app = app.args([]);
        }
        let handle = overlay::create(&mut app, game);
        handle.show();
        handle.request_keys();
        app.run();
    }

    let result = *outcome
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    match result {
        Some(ThrowOutcome::Scored) if read_selection => {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            if identities()? != original {
                return Err("Selection changed during animation".into());
            }
            trash_paths(&paths, locale)
        }
        Some(ThrowOutcome::Scored) => Ok(()),
        Some(ThrowOutcome::Cancelled) => Ok(()),
        None if !read_selection || window => Ok(()),
        None => Err("the desktop overlay could not be shown".to_owned()),
    }
}

fn read_stdin_payload() -> Result<SelectionPayload, String> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .lock()
        .take(MAX_PAYLOAD_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("could not read the selection: {error}"))?;
    if bytes.len() > MAX_PAYLOAD_BYTES {
        return Err("the selection is too large".to_owned());
    }
    SelectionPayload::decode(&bytes).map_err(|error| error.to_string())
}

fn trash_paths(paths: &[PathBuf], locale: Locale) -> Result<(), String> {
    // A fresh thread gives the trash crate its own COM initialization and keeps
    // the overlay event loop free of shell work.
    let owned = paths.to_vec();
    let worker = std::thread::Builder::new()
        .name("throw-trash-recycle".to_owned())
        .spawn(move || {
            let mut failures = Vec::new();
            for path in owned {
                if let Err(error) = trash::delete(&path) {
                    failures.push(format!("{}: {error}", path.display()));
                }
            }
            failures
        })
        .map_err(|error| format!("could not start the Recycle Bin worker: {error}"))?;
    let failures = worker
        .join()
        .map_err(|_| "the Recycle Bin worker stopped unexpectedly".to_owned())?;
    if failures.is_empty() {
        Ok(())
    } else {
        let heading = text(locale, "overlay.title");
        Err(format!("{heading}:\n{}", failures.join("\n")))
    }
}
