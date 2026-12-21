//! Minimal built-in English/Spanish catalog shared by the overlay and the Explorer bridge.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Locale {
    /// English, the fallback.
    #[default]
    En,
    /// Spanish.
    Es,
}

impl Locale {
    /// Parse a BCP-47-ish tag (`es`, `es-ES`, `en_US`, ...).
    pub fn from_tag(tag: &str) -> Option<Self> {
        let language = tag.split(['-', '_']).next()?.trim().to_ascii_lowercase();
        match language.as_str() {
            "en" => Some(Self::En),
            "es" => Some(Self::Es),
            _ => None,
        }
    }

    /// Resolve `THROW_TRASH_LANG` first and then the OS tag.
    pub fn detect(env_override: Option<&str>, os_tag: Option<&str>) -> Self {
        env_override
            .and_then(Self::from_tag)
            .or_else(|| os_tag.and_then(Self::from_tag))
            .unwrap_or_default()
    }

    pub const fn tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
        }
    }
}

/// Translate one catalog key.
pub fn text(locale: Locale, key: &str) -> String {
    let value = match (locale, key) {
        (Locale::En, "menu.action") => "Throw to Trash",
        (Locale::Es, "menu.action") => "Lanzar a la papelera",
        (Locale::En, "overlay.exit") => "Exit",
        (Locale::Es, "overlay.exit") => "Salir",
        (Locale::En, "overlay.exit_hint") => "Press Esc to exit",
        (Locale::Es, "overlay.exit_hint") => "Pulsa Esc para salir",
        (Locale::En, "overlay.title") => "Throw to Trash",
        (Locale::Es, "overlay.title") => "Lanzar a la papelera",
        (_, other) => other,
    };
    value.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localizes_menu_and_overlay_in_both_languages() {
        assert_eq!(text(Locale::Es, "menu.action"), "Lanzar a la papelera");
        assert_eq!(text(Locale::En, "menu.action"), "Throw to Trash");
        assert_eq!(
            text(Locale::Es, "overlay.exit_hint"),
            "Pulsa Esc para salir"
        );
        assert_eq!(text(Locale::En, "overlay.exit_hint"), "Press Esc to exit");
    }

    #[test]
    fn language_override_wins_over_the_os_tag() {
        assert_eq!(Locale::detect(Some("es-ES"), Some("en-US")), Locale::Es);
        assert_eq!(Locale::detect(Some("en"), Some("es-ES")), Locale::En);
        assert_eq!(Locale::detect(None, Some("es_ES.UTF-8")), Locale::Es);
        assert_eq!(Locale::detect(None, Some("fr-FR")), Locale::En);
    }
}
