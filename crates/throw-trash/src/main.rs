#![cfg_attr(windows, windows_subsystem = "windows")]

mod overlay;
mod platform;
mod theme;
mod ui;
mod win_icon;

use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use throw_trash_core::ThrowOutcome;
use throw_trash_core::i18n::{Locale, text};
use throw_trash_core::payload::{MAX_PAYLOAD_BYTES, SelectionPayload};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("throw-trash {}", env!("CARGO_PKG_VERSION"));
        return;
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
    if overlay_mode || tooling || args.iter().any(|a| a == "--demo") {
        if let Err(error) = run_throw_overlay(overlay_mode) {
            eprintln!("throw-trash: {error}");
            platform::error_box("Lanzar a la papelera / Throw to Trash", &error);
            std::process::exit(1);
        }
        return;
    }
    println!(
        "throw-trash {}\n\nThis utility is started from the File Explorer context menu action \"{}\".\nOnce installed, right-click a file or folder and choose it; no window is opened.\n",
        env!("CARGO_PKG_VERSION"),
        text(platform::locale(), "menu.action")
    );
}

fn run_throw_overlay(read_selection: bool) -> Result<(), String> {
    let payload = if read_selection {
        read_stdin_payload()?
    } else {
        demo_payload()
    };
    let paths: Vec<PathBuf> = payload
        .paths
        .iter()
        .map(|units| platform::path_from_wide(units))
        .collect();
    if paths.is_empty() {
        return Err("no selection was received".to_owned());
    }

    let locale = platform::locale();
    let first = &paths[0];
    let is_dir = first.is_dir();
    let file_icon = win_icon::extract_icon(first);

    let outcome: Arc<Mutex<Option<ThrowOutcome>>> = Arc::new(Mutex::new(None));
    let spec = rune::AppSpec::new(
        "Lanzar a la papelera",
        (1.0, 1.0),
        || (),
        |_: &(), _| rune::el(),
    );
    let mut app = rune::App::new(spec).windowless();
    let game = overlay::ThrowGame::new(
        theme::Appearance::Dark,
        payload.anchor,
        file_icon,
        is_dir,
        locale,
        Some(app.handle()),
        outcome.clone(),
    );
    let handle = overlay::create(&mut app, game);
    handle.show();
    handle.request_keys();
    app.run();

    let result = *outcome
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    match result {
        Some(ThrowOutcome::Scored) if read_selection => trash_paths(&paths, locale),
        Some(ThrowOutcome::Scored) => Ok(()),
        Some(ThrowOutcome::Cancelled) => Ok(()),
        None if !read_selection => Ok(()),
        None => Err("the desktop overlay could not be shown".to_owned()),
    }
}

fn demo_payload() -> SelectionPayload {
    SelectionPayload {
        anchor: [0.22, 0.32],
        paths: vec!["demo.txt".encode_utf16().collect()],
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
