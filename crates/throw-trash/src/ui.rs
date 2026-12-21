//! Rune view helpers used by the overlay.

use crate::theme::{self, Color};
use rune::{El, Icon, icon, text};

pub trait Ink {
    fn ink(self) -> rune::Color;
}
impl Ink for Color {
    fn ink(self) -> rune::Color {
        self.to_rune()
    }
}

pub fn txt(value: impl Into<String>, style: theme::TypeToken, color: rune::Color) -> El {
    text(value.into()).font(style.rune()).color(color)
}

pub fn glyph(g: &'static Icon, size: f32, color: rune::Color) -> El {
    icon(g, size).color(color)
}

pub mod icons {
    use rune::Icon;
    macro_rules! icon {
        ($name:ident, $id:literal, $body:literal) => {
            pub static $name: Icon = Icon {
                name: $id,
                view: 16.0,
                body: $body,
            };
        };
    }
    icon!(
        CLOSE,
        "close",
        r#"<path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>"#
    );
    icon!(
        DOCUMENT,
        "throw-trash-document",
        r#"<path d="M3 2h6l4 4v8H3ZM9 2v4h4M5.5 9h5m-5 2.5H9" fill="none" stroke="currentColor" stroke-width="1.1" stroke-linejoin="round" stroke-linecap="round"/>"#
    );
    icon!(
        FOLDER_SOLID,
        "throw-trash-folder",
        r##"<defs><linearGradient id="face" x2="0" y2="1"><stop stop-color="#fff" stop-opacity=".24"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient></defs><path fill="#7964D4" d="M.8 3.6Q.8 2 2.4 2h3q.7 0 1.2.5l.8.8q.4.4 1 .4h4.4q1.6 0 1.6 1.6v6.8H.8Z"/><rect x="2" y="4.65" width="11.4" height="6" rx=".7" fill="#F0F1FB"/><g fill="currentColor"><path id="front" d="M.65 7.6q0-1.3 1.3-1.3h5.3q.6 0 1-.4l.5-.5q.4-.4 1-.4h4.3q1.3 0 1.3 1.3v6q0 1.7-1.7 1.7H2.35q-1.7 0-1.7-1.7Z"/></g><use xlink:href="#front" fill="url(#face)"/>"##
    );
}
