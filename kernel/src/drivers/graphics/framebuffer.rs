use bootloader_api::info::{FrameBufferInfo, PixelFormat};
use core::fmt;
use noto_sans_mono_bitmap::{
    get_raster, get_raster_width, FontWeight, RasterHeight, RasterizedChar,
};
use spin::Mutex;

use alloc::string::String;
use alloc::vec::Vec;

use super::colors::{AnsiParser, Color, TerminalColor};

static WRITER: Mutex<Option<FrameBufferWriter>> = Mutex::new(None);

// --- Configuration ---
const LINE_SPACING: usize = 2;
const LETTER_SPACING: usize = 0;
const BORDER_PADDING: usize = 1;

const CHAR_RASTER_HEIGHT: RasterHeight = RasterHeight::Size16;
const CHAR_RASTER_WIDTH: usize = get_raster_width(FontWeight::Regular, CHAR_RASTER_HEIGHT);
const BACKUP_CHAR: char = '?';
const FONT_WEIGHT: FontWeight = FontWeight::Regular;

// --- Header Configuration ---
const HEADER_HEIGHT: usize = 20; // Pixels reserved for the top bar
const OS_NAME: &str = "PRAVETZ v0.1.0";

// --- Color Configuration ---
const COLOR_BG: Color = Color::DarkBlack;
const COLOR_FG: Color = Color::BrightWhite;
const COLOR_HEADER_BG: Color = Color::DarkRed; // Approximate match for #CD0000

fn get_char_raster(c: char) -> RasterizedChar {
    fn get(c: char) -> Option<RasterizedChar> {
        get_raster(c, FONT_WEIGHT, CHAR_RASTER_HEIGHT)
    }
    get(c).unwrap_or_else(|| get(BACKUP_CHAR).expect("Should get raster of backup char."))
}

pub struct FrameBufferWriter {
    framebuffer: &'static mut [u8],
    info: FrameBufferInfo,
    pub x_pos: usize,
    pub y_pos: usize,
    cursor_visible: bool,
    fg_color: TerminalColor,
    bg_color: TerminalColor,
}

impl FrameBufferWriter {
    pub fn new(framebuffer: &'static mut [u8], info: FrameBufferInfo) -> Self {
        let mut logger = Self {
            framebuffer,
            info,
            x_pos: BORDER_PADDING,
            y_pos: HEADER_HEIGHT + BORDER_PADDING,
            cursor_visible: false,
            fg_color: TerminalColor::Standard(COLOR_FG),
            bg_color: TerminalColor::Standard(COLOR_BG),
        };
        logger.clear();
        logger
    }

    fn newline(&mut self) {
        self.y_pos += CHAR_RASTER_HEIGHT.val() + LINE_SPACING;

        if self.y_pos + CHAR_RASTER_HEIGHT.val() >= self.height() {
            self.scroll_up();
        }

        self.carriage_return();
    }

    fn carriage_return(&mut self) {
        self.x_pos = BORDER_PADDING;
    }

    /// Clears the screen and redraws the header bar.
    pub fn clear(&mut self) {
        // 1. Clear the entire framebuffer to black (0)
        self.framebuffer.fill(0);

        // 2. Draw the Header Background (Red)
        self.draw_rect(0, 0, self.width(), HEADER_HEIGHT, COLOR_HEADER_BG);

        // 3. Draw Header Text (White text on Red background, blended)
        let mut x_offset = 10;
        for c in OS_NAME.chars() {
            self.write_char_blended(x_offset, 2, c, COLOR_FG, COLOR_HEADER_BG);
            x_offset += CHAR_RASTER_WIDTH;
        }

        // 4. Reset cursor
        self.x_pos = BORDER_PADDING;
        self.y_pos = HEADER_HEIGHT + BORDER_PADDING;
    }

    fn width(&self) -> usize {
        self.info.width
    }

    fn height(&self) -> usize {
        self.info.height
    }

    fn scroll_up(&mut self) {
        let char_height = CHAR_RASTER_HEIGHT.val() + LINE_SPACING;

        let header_bottom = HEADER_HEIGHT;
        let content_top = header_bottom + BORDER_PADDING;

        let bytes_per_row = self.info.stride * self.info.bytes_per_pixel;

        let src_start = content_top + char_height;
        let dst_start = content_top;

        if src_start >= self.height() {
            self.y_pos = content_top;
            return;
        }

        let copy_height = self.height() - src_start;
        let copy_bytes = copy_height * bytes_per_row;
        let total_bytes = self.framebuffer.len();

        let dst_bytes = dst_start * bytes_per_row;
        if copy_bytes <= total_bytes.saturating_sub(dst_bytes) {
            let src_offset = src_start * bytes_per_row;
            let dst_offset = dst_start * bytes_per_row;
            self.framebuffer
                .copy_within(src_offset..src_offset + copy_bytes, dst_offset);

            let clear_start = self.height() - char_height;
            let clear_bytes = char_height * bytes_per_row;
            let clear_offset = clear_start * bytes_per_row;
            if clear_offset + clear_bytes <= total_bytes {
                for i in 0..clear_bytes {
                    self.framebuffer[clear_offset + i] = 0;
                }
            }
        }

        self.y_pos -= char_height;
        if self.y_pos < content_top {
            self.y_pos = content_top;
        }
    }

    fn write_char(&mut self, c: char) {
        match c {
            '\n' => self.newline(),
            '\r' => self.carriage_return(),
            '\x08' => self.backspace(),
            c => {
                let new_xpos = self.x_pos + CHAR_RASTER_WIDTH;
                if new_xpos >= self.width() {
                    self.newline();
                }

                let new_ypos = self.y_pos + CHAR_RASTER_HEIGHT.val() + BORDER_PADDING;
                if new_ypos >= self.height() {
                    self.scroll_up();
                }

                self.write_rendered_char(get_char_raster(c));
            }
        }
    }

    fn backspace(&mut self) {
        let header_bottom = HEADER_HEIGHT + BORDER_PADDING;
        let char_height = CHAR_RASTER_HEIGHT.val() + LINE_SPACING;

        if self.y_pos < header_bottom {
            self.y_pos = header_bottom;
        }

        if self.x_pos > BORDER_PADDING {
            self.x_pos -= CHAR_RASTER_WIDTH + LETTER_SPACING;
            self.draw_rect_color(
                self.x_pos,
                self.y_pos,
                CHAR_RASTER_WIDTH,
                CHAR_RASTER_HEIGHT.val(),
                self.bg_color,
            );
        } else if self.y_pos > header_bottom {
            self.y_pos -= char_height;
            self.x_pos = self.width() - CHAR_RASTER_WIDTH - BORDER_PADDING;
        }
    }

    fn set_fg_color(&mut self, color: TerminalColor) {
        self.fg_color = color;
    }

    fn set_bg_color(&mut self, color: TerminalColor) {
        self.bg_color = color;
    }

    fn reset_colors(&mut self) {
        self.fg_color = TerminalColor::Standard(COLOR_FG);
        self.bg_color = TerminalColor::Standard(COLOR_BG);
    }

    fn parse_escape(&mut self, seq: &str) -> bool {
        if seq.starts_with("[") {
            let body = &seq[1..];
            let mut codes = Vec::new();
            let mut current = String::new();

            for c in body.chars() {
                if c == 'm' {
                    current.push(c);
                    codes.push(current.clone());
                    current.clear();
                } else if c == '[' {
                    continue;
                } else {
                    current.push(c);
                }
            }

            for code in codes {
                let code = code.trim_end_matches('m');
                let parts: Vec<&str> = code.split(';').collect();
                let mut i = 0;
                while i < parts.len() {
                    match parts[i] {
                        "0" => self.reset_colors(),
                        "1" => {}
                        "30" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(0))),
                        "31" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(1))),
                        "32" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(2))),
                        "33" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(3))),
                        "34" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(4))),
                        "35" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(5))),
                        "36" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(6))),
                        "37" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(7))),
                        "39" => self.set_fg_color(TerminalColor::Standard(COLOR_FG)),
                        "40" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(0))),
                        "41" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(1))),
                        "42" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(2))),
                        "43" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(3))),
                        "44" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(4))),
                        "45" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(5))),
                        "46" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(6))),
                        "47" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(7))),
                        "49" => self.set_bg_color(TerminalColor::Standard(COLOR_BG)),
                        "90" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(8))),
                        "91" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(9))),
                        "92" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(10))),
                        "93" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(11))),
                        "94" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(12))),
                        "95" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(13))),
                        "96" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(14))),
                        "97" => self.set_fg_color(TerminalColor::Standard(Color::from_ansi_fg(15))),
                        "100" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(8))),
                        "101" => self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(9))),
                        "102" => {
                            self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(10)))
                        }
                        "103" => {
                            self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(11)))
                        }
                        "104" => {
                            self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(12)))
                        }
                        "105" => {
                            self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(13)))
                        }
                        "106" => {
                            self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(14)))
                        }
                        "107" => {
                            self.set_bg_color(TerminalColor::Standard(Color::from_ansi_bg(15)))
                        }
                        "38" => {
                            if i + 2 < parts.len() {
                                if parts[i + 1] == "2" {
                                    if let (Ok(r), Ok(g), Ok(b)) = (
                                        parts[i + 2].parse::<u8>(),
                                        parts[i + 3].parse::<u8>(),
                                        parts[i + 4].parse::<u8>(),
                                    ) {
                                        self.set_fg_color(TerminalColor::Rgb(
                                            super::colors::RgbColor::new(r, g, b),
                                        ));
                                        i += 4;
                                    }
                                } else if let Ok(code) = parts[i + 1].parse::<usize>() {
                                    if let Some(c) = AnsiParser::parse_foreground(code) {
                                        self.set_fg_color(c);
                                    }
                                    i += 1;
                                }
                            }
                        }
                        "48" => {
                            if i + 2 < parts.len() {
                                if parts[i + 1] == "2" {
                                    if let (Ok(r), Ok(g), Ok(b)) = (
                                        parts[i + 2].parse::<u8>(),
                                        parts[i + 3].parse::<u8>(),
                                        parts[i + 4].parse::<u8>(),
                                    ) {
                                        self.set_bg_color(TerminalColor::Rgb(
                                            super::colors::RgbColor::new(r, g, b),
                                        ));
                                        i += 4;
                                    }
                                } else if let Ok(code) = parts[i + 1].parse::<usize>() {
                                    if let Some(c) = AnsiParser::parse_background(code) {
                                        self.set_bg_color(c);
                                    }
                                    i += 1;
                                }
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                }
            }
            return true;
        }
        false
    }

    fn write_string(&mut self, s: &str) {
        let mut escape_buf = String::new();
        let mut in_escape = false;

        for c in s.chars() {
            if in_escape {
                escape_buf.push(c);
                if c == 'm' {
                    let _ = self.parse_escape(&escape_buf);
                    escape_buf.clear();
                    in_escape = false;
                }
            } else if c == '\x1b' {
                in_escape = true;
                escape_buf.clear();
            } else {
                self.write_char(c);
            }
        }
    }

    /// Renders a character for the main terminal (White on Black).
    /// Utilizes intensity for anti-aliasing/smoothing.
    fn write_rendered_char(&mut self, rendered_char: RasterizedChar) {
        let (fg_r, fg_g, fg_b) = self.fg_color.rgb();
        let (bg_r, bg_g, bg_b) = self.bg_color.rgb();

        for (y, row) in rendered_char.raster().iter().enumerate() {
            for (x, byte) in row.iter().enumerate() {
                let intensity = *byte;
                let color = (
                    ((fg_r as u16 * intensity as u16) + (bg_r as u16 * (255 - intensity as u16)))
                        / 255,
                    ((fg_g as u16 * intensity as u16) + (bg_g as u16 * (255 - intensity as u16)))
                        / 255,
                    ((fg_b as u16 * intensity as u16) + (bg_b as u16 * (255 - intensity as u16)))
                        / 255,
                );
                self.write_pixel(
                    self.x_pos + x,
                    self.y_pos + y,
                    (color.0 as u8, color.1 as u8, color.2 as u8),
                );
            }
        }
        self.x_pos += rendered_char.width() + LETTER_SPACING;
    }

    fn write_pixel(&mut self, x: usize, y: usize, color: (u8, u8, u8)) {
        let pixel_offset = y * self.info.stride + x;
        let (r, g, b) = color;

        let color_bytes = match self.info.pixel_format {
            PixelFormat::Rgb => [r, g, b, 0],
            PixelFormat::Bgr => [b, g, r, 0],
            PixelFormat::U8 => {
                let gray = (r as u16 + g as u16 + b as u16) / 3;
                [gray as u8, 0, 0, 0]
            }
            other => panic!("pixel format {:?} not supported", other),
        };

        let bytes_per_pixel = self.info.bytes_per_pixel;
        let byte_offset = pixel_offset * bytes_per_pixel;

        if byte_offset + bytes_per_pixel <= self.framebuffer.len() {
            self.framebuffer[byte_offset..(byte_offset + bytes_per_pixel)]
                .copy_from_slice(&color_bytes[..bytes_per_pixel]);
        }
    }

    // --- Drawing Helpers ---

    fn draw_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: Color) {
        let rgb = color.rgb();
        for dy in 0..height {
            for dx in 0..width {
                self.write_pixel(x + dx, y + dy, rgb);
            }
        }
    }

    fn draw_rect_color(
        &mut self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        color: TerminalColor,
    ) {
        let rgb = color.rgb();
        for dy in 0..height {
            for dx in 0..width {
                self.write_pixel(x + dx, y + dy, rgb);
            }
        }
    }

    /// Renders a character with alpha blending (for headers/overlays).
    /// Blends Foreground color over Background color using font intensity.
    fn write_char_blended(&mut self, x: usize, y: usize, c: char, fg: Color, bg: Color) {
        let raster = get_char_raster(c);
        let (fg_r, fg_g, fg_b) = fg.rgb();
        let (bg_r, bg_g, bg_b) = bg.rgb();

        for (row_idx, row) in raster.raster().iter().enumerate() {
            for (col_idx, byte) in row.iter().enumerate() {
                let px = x + col_idx;
                let py = y + row_idx;

                if px < self.width() && py < self.height() {
                    let intensity = *byte as u16;

                    // Alpha blending formula: Out = (Fg * Alpha) + (Bg * (1 - Alpha))
                    let r = ((fg_r as u16 * intensity) + (bg_r as u16 * (255 - intensity))) / 255;
                    let g = ((fg_g as u16 * intensity) + (bg_g as u16 * (255 - intensity))) / 255;
                    let b = ((fg_b as u16 * intensity) + (bg_b as u16 * (255 - intensity))) / 255;

                    self.write_pixel(px, py, (r as u8, g as u8, b as u8));
                }
            }
        }
    }

    // Helper specifically for the stats update in the header
    fn write_int_absolute(&mut self, x: usize, y: usize, mut num: u64) {
        if num == 0 {
            self.write_char_blended(x, y, '0', COLOR_FG, COLOR_HEADER_BG);
            return;
        }

        let mut buffer = [0u8; 20];
        let mut i = 0;

        while num > 0 {
            buffer[i] = (num % 10) as u8 + b'0';
            num /= 10;
            i += 1;
        }

        let start_x = x;
        let mut written_chars = 0;
        for j in (0..i).rev() {
            self.write_char_blended(
                start_x + (written_chars * CHAR_RASTER_WIDTH),
                y,
                buffer[j] as char,
                COLOR_FG,
                COLOR_HEADER_BG,
            );
            written_chars += 1;
        }
    }

    // --- Cursor Logic ---

    fn draw_cursor(&mut self) {
        self.draw_rect(
            self.x_pos,
            self.y_pos,
            CHAR_RASTER_WIDTH,
            CHAR_RASTER_HEIGHT.val(),
            COLOR_FG,
        );
    }

    fn erase_cursor(&mut self) {
        self.draw_rect(
            self.x_pos,
            self.y_pos,
            CHAR_RASTER_WIDTH,
            CHAR_RASTER_HEIGHT.val(),
            COLOR_BG,
        );
    }
}

unsafe impl Send for FrameBufferWriter {}
unsafe impl Sync for FrameBufferWriter {}

impl fmt::Write for FrameBufferWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

// --- Public API ---

pub fn init(framebuffer: &'static mut [u8], info: FrameBufferInfo) {
    *WRITER.lock() = Some(FrameBufferWriter::new(framebuffer, info));
}

pub fn clear() {
    if let Some(ref mut writer) = *WRITER.lock() {
        writer.clear();
    }
}

pub fn toggle_cursor() {
    if let Some(mut guard) = WRITER.try_lock() {
        if let Some(ref mut writer) = *guard {
            if writer.cursor_visible {
                writer.erase_cursor();
            } else {
                writer.draw_cursor();
            }
            writer.cursor_visible = !writer.cursor_visible;
        }
    }
}

pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    if let Some(ref mut writer) = *WRITER.lock() {
        if writer.cursor_visible {
            writer.erase_cursor();
        }
        let _ = writer.write_fmt(args);
        if writer.cursor_visible {
            writer.draw_cursor();
        }
    }
}

// --- Dynamic Stats ---
/// Updates the header with uptime ticks. Called by Timer.
pub fn update_header_uptime(ticks: u64) {
    if let Some(mut guard) = WRITER.try_lock() {
        if let Some(ref mut writer) = *guard {
            // 1. Clear right side of header (Red Background)
            let clear_x = writer.width() - 150;
            writer.draw_rect(clear_x, 0, 150, HEADER_HEIGHT, COLOR_HEADER_BG);

            // 2. Draw "Up: " label (White text blended on Red)
            let label = "Up: ";
            let mut x = clear_x + 5;
            for c in label.chars() {
                writer.write_char_blended(x, 2, c, COLOR_FG, COLOR_HEADER_BG);
                x += CHAR_RASTER_WIDTH;
            }

            // 3. Draw number
            writer.write_int_absolute(x, 2, ticks);
        }
    }
}

// Helper to count digits
#[allow(dead_code)]
fn digits(n: u64) -> usize {
    if n == 0 {
        return 1;
    }
    let mut count = 0;
    let mut n = n;
    while n > 0 {
        n /= 10;
        count += 1;
    }
    count
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::drivers::graphics::framebuffer::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

pub fn set_fg_color(r: u8, g: u8, b: u8) {
    if let Some(ref mut writer) = *WRITER.lock() {
        writer.set_fg_color(TerminalColor::Rgb(super::colors::RgbColor::new(r, g, b)));
    }
}

pub fn set_bg_color(r: u8, g: u8, b: u8) {
    if let Some(ref mut writer) = *WRITER.lock() {
        writer.set_bg_color(TerminalColor::Rgb(super::colors::RgbColor::new(r, g, b)));
    }
}

pub fn set_color(fg: TerminalColor, bg: TerminalColor) {
    if let Some(ref mut writer) = *WRITER.lock() {
        writer.set_fg_color(fg);
        writer.set_bg_color(bg);
    }
}

pub fn reset_colors() {
    if let Some(ref mut writer) = *WRITER.lock() {
        writer.reset_colors();
    }
}

#[macro_export]
macro_rules! print_colored {
    ($fg:expr, $bg:expr, $($arg:tt)*) => {{
        use $crate::drivers::graphics::colors::{RgbColor, TerminalColor};
        $crate::drivers::graphics::framebuffer::set_color(
            TerminalColor::Rgb($fg),
            TerminalColor::Rgb($bg),
        );
        $crate::print!($($arg)*);
        $crate::drivers::graphics::framebuffer::reset_colors();
    }};
}

#[macro_export]
macro_rules! print_fg {
    ($fg:expr, $($arg:tt)*) => {{
        use $crate::drivers::graphics::colors::{RgbColor, TerminalColor, Color};
        $crate::drivers::graphics::framebuffer::set_fg_color($fg.r, $fg.g, $fg.b);
        $crate::print!($($arg)*);
        $crate::drivers::graphics::framebuffer::reset_colors();
    }};
}
