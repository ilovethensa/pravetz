/// The standard color palette in VGA text mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    DarkBlack = 0x0,
    DarkBlue = 0x1,
    DarkGreen = 0x2,
    DarkCyan = 0x3,
    DarkRed = 0x4,
    DarkMagenta = 0x5,
    DarkYellow = 0x6,
    DarkWhite = 0x7,

    BrightBlack = 0x8,
    BrightBlue = 0x9,
    BrightGreen = 0xA,
    BrightCyan = 0xB,
    BrightRed = 0xC,
    BrightMagenta = 0xD,
    BrightYellow = 0xE,
    BrightWhite = 0xF,
}

impl Color {
    pub fn from_vga_index(code: usize) -> Color {
        match code {
            0x0 => Color::DarkBlack,
            0x1 => Color::DarkBlue,
            0x2 => Color::DarkGreen,
            0x3 => Color::DarkCyan,
            0x4 => Color::DarkRed,
            0x5 => Color::DarkMagenta,
            0x6 => Color::DarkYellow,
            0x7 => Color::DarkWhite,
            0x8 => Color::BrightBlack,
            0x9 => Color::BrightBlue,
            0xA => Color::BrightGreen,
            0xB => Color::BrightCyan,
            0xC => Color::BrightRed,
            0xD => Color::BrightMagenta,
            0xE => Color::BrightYellow,
            0xF => Color::BrightWhite,
            _ => Color::DarkBlack, // TODO: Error
        }
    }

    pub fn from_ansi_index(code: usize) -> Color {
        match code {
            0x0 => Color::DarkBlack,
            0x1 => Color::DarkRed,
            0x2 => Color::DarkGreen,
            0x3 => Color::DarkYellow,
            0x4 => Color::DarkBlue,
            0x5 => Color::DarkMagenta,
            0x6 => Color::DarkCyan,
            0x7 => Color::DarkWhite,
            0x8 => Color::BrightBlack,
            0x9 => Color::BrightRed,
            0xA => Color::BrightGreen,
            0xB => Color::BrightYellow,
            0xC => Color::BrightBlue,
            0xD => Color::BrightMagenta,
            0xE => Color::BrightCyan,
            0xF => Color::BrightWhite,
            _ => Color::DarkBlack, // TODO: Error
        }
    }

    pub fn from_ansi_fg(code: usize) -> Color {
        Self::from_ansi_index((if code < 90 { code } else { code + 8 }) % 30)
    }

    pub fn from_ansi_bg(code: usize) -> Color {
        Self::from_ansi_fg(code - 10)
    }

    pub fn register(&self) -> usize {
        match self {
            Color::DarkBlack => 0x00,
            Color::DarkBlue => 0x01,
            Color::DarkGreen => 0x02,
            Color::DarkCyan => 0x03,
            Color::DarkRed => 0x04,
            Color::DarkMagenta => 0x05,
            Color::DarkYellow => 0x14,
            Color::DarkWhite => 0x07,
            Color::BrightBlack => 0x38,
            Color::BrightBlue => 0x39,
            Color::BrightGreen => 0x3A,
            Color::BrightCyan => 0x3B,
            Color::BrightRed => 0x3C,
            Color::BrightMagenta => 0x3D,
            Color::BrightYellow => 0x3E,
            Color::BrightWhite => 0x3F,
        }
    }

    /// Returns the standard 24-bit RGB tuple for the VGA color.
    pub fn rgb(&self) -> (u8, u8, u8) {
        match self {
            Color::DarkBlack => (0x00, 0x00, 0x00),
            Color::DarkBlue => (0x00, 0x00, 0xAA),
            Color::DarkGreen => (0x00, 0xAA, 0x00),
            Color::DarkCyan => (0x00, 0xAA, 0xAA),
            Color::DarkRed => (0xAA, 0x00, 0x00),
            Color::DarkMagenta => (0xAA, 0x00, 0xAA),
            Color::DarkYellow => (0xAA, 0x55, 0x00), // Standard VGA Brown/Dark Yellow
            Color::DarkWhite => (0xAA, 0xAA, 0xAA),
            Color::BrightBlack => (0x55, 0x55, 0x55),
            Color::BrightBlue => (0x55, 0x55, 0xFF),
            Color::BrightGreen => (0x55, 0xFF, 0x55),
            Color::BrightCyan => (0x55, 0xFF, 0xFF),
            Color::BrightRed => (0xFF, 0x55, 0x55),
            Color::BrightMagenta => (0xFF, 0x55, 0xFF),
            Color::BrightYellow => (0xFF, 0xFF, 0x55),
            Color::BrightWhite => (0xFF, 0xFF, 0xFF),
        }
    }
}
