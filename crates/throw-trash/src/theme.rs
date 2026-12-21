//! Small standalone palette and type scale for the overlay controls.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

const fn hex_digit(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => panic!("invalid hex color"),
    }
}

const fn hex_pair(bytes: &[u8], at: usize) -> u8 {
    hex_digit(bytes[at]) * 16 + hex_digit(bytes[at + 1])
}

impl Color {
    pub const fn from_hex(hex: &str) -> Self {
        let bytes = hex.as_bytes();
        assert!(bytes.len() == 7 || bytes.len() == 9);
        Self {
            r: hex_pair(bytes, 1),
            g: hex_pair(bytes, 3),
            b: hex_pair(bytes, 5),
            a: if bytes.len() == 9 {
                hex_pair(bytes, 7)
            } else {
                255
            },
        }
    }

    pub fn to_rune(self) -> rune::Color {
        fn linear(c: u8) -> f32 {
            let c = c as f32 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        rune::Color {
            r: linear(self.r),
            g: linear(self.g),
            b: linear(self.b),
            a: self.a as f32 / 255.0,
        }
    }
}

pub struct Palette {
    pub surface_overlay: Color,
    pub surface_hover: Color,
    pub surface_active: Color,
    pub border: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub accent: Color,
    pub shadow: Color,
    pub focus_ring: Color,
}

pub const DARK: Palette = Palette {
    surface_overlay: Color::from_hex("#2A3049"),
    surface_hover: Color::from_hex("#2B314C"),
    surface_active: Color::from_hex("#353D5A"),
    border: Color::from_hex("#454E6E"),
    text_primary: Color::from_hex("#F0F1FB"),
    text_secondary: Color::from_hex("#C4C8DF"),
    accent: Color::from_hex("#B9A5FF"),
    shadow: Color::from_hex("#060814"),
    focus_ring: Color::from_hex("#CCB9FF"),
};

pub const LIGHT: Palette = Palette {
    surface_overlay: Color::from_hex("#FFFFFF"),
    surface_hover: Color::from_hex("#EDEAF2"),
    surface_active: Color::from_hex("#E5E1EE"),
    border: Color::from_hex("#DBD6D0"),
    text_primary: Color::from_hex("#272538"),
    text_secondary: Color::from_hex("#555369"),
    accent: Color::from_hex("#5542BA"),
    shadow: Color::from_hex("#211D36"),
    focus_ring: Color::from_hex("#5E48C8"),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[allow(dead_code)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
}

impl Appearance {
    pub const fn palette(self) -> &'static Palette {
        match self {
            Self::Dark => &DARK,
            Self::Light => &LIGHT,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeToken {
    pub size: f32,
    pub line_height: f32,
    pub weight: u16,
}

impl TypeToken {
    const fn new(size: f32, line_height: f32, weight: u16) -> Self {
        Self {
            size,
            line_height,
            weight,
        }
    }
    pub const fn rune(self) -> rune::tok::TextStyle {
        rune::tok::TextStyle::new(self.size, self.weight as f32).lh(self.line_height)
    }
}

pub const TYPE_MICRO: TypeToken = TypeToken::new(11.0, 14.99, 500);
pub const RADIUS_PILL: f32 = 999.0;
