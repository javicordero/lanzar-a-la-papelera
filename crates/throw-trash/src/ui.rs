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
}
