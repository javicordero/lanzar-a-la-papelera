//! Broad file families, so the paper ball can hint at what is being thrown away.

use std::path::Path;

/// What a selection looks like to a person, not its exact format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileKind {
    Folder,
    Text,
    Document,
    Pdf,
    Sheet,
    Slides,
    Image,
    Video,
    Audio,
    Archive,
    Code,
    App,
    /// Unknown formats and mixed selections.
    Other,
}

impl FileKind {
    pub const ALL: [Self; 13] = [
        Self::Folder,
        Self::Text,
        Self::Document,
        Self::Pdf,
        Self::Sheet,
        Self::Slides,
        Self::Image,
        Self::Video,
        Self::Audio,
        Self::Archive,
        Self::Code,
        Self::App,
        Self::Other,
    ];

    /// Classify by extension only; the file is never opened.
    pub fn from_path(path: &Path) -> Self {
        let Some(extension) = path.extension().and_then(|e| e.to_str()) else {
            return Self::Other;
        };
        match extension.to_ascii_lowercase().as_str() {
            "txt" | "md" | "markdown" | "log" | "rtf" | "nfo" => Self::Text,
            "doc" | "docx" | "odt" | "pages" | "epub" => Self::Document,
            "pdf" => Self::Pdf,
            "xls" | "xlsx" | "xlsm" | "ods" | "csv" | "tsv" | "numbers" => Self::Sheet,
            "ppt" | "pptx" | "odp" | "key" => Self::Slides,
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "heic" | "avif" | "tif"
            | "tiff" | "ico" | "psd" | "raw" => Self::Image,
            "mp4" | "mov" | "mkv" | "avi" | "webm" | "wmv" | "m4v" => Self::Video,
            "mp3" | "wav" | "flac" | "ogg" | "opus" | "m4a" | "aac" | "wma" => Self::Audio,
            "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" => Self::Archive,
            "rs" | "js" | "jsx" | "ts" | "tsx" | "py" | "c" | "h" | "cpp" | "cs" | "java"
            | "go" | "rb" | "php" | "swift" | "kt" | "html" | "css" | "json" | "toml" | "yaml"
            | "yml" | "xml" | "sql" | "sh" | "ps1" | "bat" => Self::Code,
            "exe" | "msi" | "msix" | "app" | "dmg" | "pkg" | "deb" | "rpm" | "appimage" | "apk"
            | "lnk" | "iso" => Self::App,
            _ => Self::Other,
        }
    }

    /// The shared kind of a selection, or `Other` when it mixes several.
    pub fn of_selection(mut kinds: impl Iterator<Item = Self>) -> Self {
        let Some(first) = kinds.next() else {
            return Self::Other;
        };
        if kinds.all(|kind| kind == first) {
            first
        } else {
            Self::Other
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_are_case_insensitive_and_unknown_ones_are_neutral() {
        for (name, kind) in [
            ("nota.TXT", FileKind::Text),
            ("fotos.Zip", FileKind::Archive),
            ("copia.tar.gz", FileKind::Archive),
            ("informe.pdf", FileKind::Pdf),
            ("sin_extension", FileKind::Other),
            (".gitignore", FileKind::Other),
            ("raro.xyz", FileKind::Other),
        ] {
            assert_eq!(FileKind::from_path(Path::new(name)), kind, "{name}");
        }
    }

    #[test]
    fn mixed_selections_are_neutral() {
        let of = |kinds: &[FileKind]| FileKind::of_selection(kinds.iter().copied());
        assert_eq!(of(&[FileKind::Pdf, FileKind::Pdf]), FileKind::Pdf);
        assert_eq!(of(&[FileKind::Pdf, FileKind::Text]), FileKind::Other);
        assert_eq!(of(&[]), FileKind::Other);
    }
}
