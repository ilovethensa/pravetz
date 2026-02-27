use bootloader_api::info::{FrameBufferInfo, PixelFormat};
use core::fmt;
use noto_sans_mono_bitmap::{
    FontWeight, RasterHeight, RasterizedChar, get_raster, get_raster_width,
};
use spin::Mutex;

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
const OS_NAME: &str = "BASIC OS v0.1.0";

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
}

impl FrameBufferWriter {
    pub fn new(framebuffer: &'static mut [u8], info: FrameBufferInfo) -> Self {
        let mut logger = Self {
            framebuffer,
            info,
            x_pos: BORDER_PADDING,
            y_pos: HEADER_HEIGHT + BORDER_PADDING, // Start text below the header
            cursor_visible: false,
        };
        logger.clear();
        logger
    }

    fn newline(&mut self) {
        self.y_pos += CHAR_RASTER_HEIGHT.val() + LINE_SPACING;
        self.carriage_return();
    }

    fn carriage_return(&mut self) {
        self.x_pos = BORDER_PADDING;
    }

    /// Clears the screen and redraws the header bar.
    pub fn clear(&mut self) {
        // 1. Clear the entire framebuffer to black (0)
        self.framebuffer.fill(0);

        // 2. Draw the Header Background (Amber)
        self.draw_rect(0, 0, self.width(), HEADER_HEIGHT, 0xFF);

        // 3. Draw Header Text (Inverted: Black text on Amber)
        let mut x_offset = 10;
        for c in OS_NAME.chars() {
            self.write_char_absolute(x_offset, 2, c);
            x_offset += CHAR_RASTER_WIDTH;
        }

        // 4. Reset cursor to below the header
        self.x_pos = BORDER_PADDING;
        self.y_pos = HEADER_HEIGHT + BORDER_PADDING;
    }

    fn width(&self) -> usize {
        self.info.width
    }

    fn height(&self) -> usize {
        self.info.height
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
                    self.clear();
                }

                self.write_rendered_char(get_char_raster(c));
            }
        }
    }

    fn backspace(&mut self) {
        if self.y_pos < HEADER_HEIGHT + BORDER_PADDING {
            self.y_pos = HEADER_HEIGHT + BORDER_PADDING;
        }

        if self.x_pos > BORDER_PADDING {
            self.x_pos -= CHAR_RASTER_WIDTH + LETTER_SPACING;
            for y in 0..CHAR_RASTER_HEIGHT.val() as usize {
                for x in 0..CHAR_RASTER_WIDTH {
                    self.write_pixel(self.x_pos + x, self.y_pos + y, 0);
                }
            }
        }
    }

    fn write_rendered_char(&mut self, rendered_char: RasterizedChar) {
        for (y, row) in rendered_char.raster().iter().enumerate() {
            for (x, byte) in row.iter().enumerate() {
                self.write_pixel(self.x_pos + x, self.y_pos + y, *byte);
            }
        }
        self.x_pos += rendered_char.width() + LETTER_SPACING;
    }

    fn write_pixel(&mut self, x: usize, y: usize, intensity: u8) {
        let pixel_offset = y * self.info.stride + x;
        let amber = intensity;

        let color = match self.info.pixel_format {
            PixelFormat::Rgb => [amber, amber / 2, 0, 0],
            PixelFormat::Bgr => [0, amber / 2, amber, 0],
            PixelFormat::U8 => [if intensity > 200 { 0xf } else { 0 }, 0, 0, 0],
            other => panic!("pixel format {:?} not supported", other),
        };

        let bytes_per_pixel = self.info.bytes_per_pixel;
        let byte_offset = pixel_offset * bytes_per_pixel;

        if byte_offset + bytes_per_pixel <= self.framebuffer.len() {
            self.framebuffer[byte_offset..(byte_offset + bytes_per_pixel)]
                .copy_from_slice(&color[..bytes_per_pixel]);
        }
    }

    // --- Drawing Helpers ---

    fn draw_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: u8) {
        for dy in 0..height {
            for dx in 0..width {
                self.write_pixel(x + dx, y + dy, color);
            }
        }
    }

    fn write_char_absolute(&mut self, x: usize, y: usize, c: char) {
        let raster = get_char_raster(c);
        for (row_idx, row) in raster.raster().iter().enumerate() {
            for (col_idx, byte) in row.iter().enumerate() {
                let px = x + col_idx;
                let py = y + row_idx;
                if px < self.width() && py < self.height() {
                    let inverted_intensity = 255 - byte;
                    self.write_pixel(px, py, inverted_intensity);
                }
            }
        }
    }

    // Writes a number at an absolute position (Helper for stats)
    fn write_int_absolute(&mut self, x: usize, y: usize, mut num: u64) {
        if num == 0 {
            self.write_char_absolute(x, y, '0');
            return;
        }

        let mut buffer = [0u8; 20]; // Max 20 digits for u64
        let mut i = 0;

        while num > 0 {
            buffer[i] = (num % 10) as u8 + b'0';
            num /= 10;
            i += 1;
        }

        // Write digits in reverse order
        let start_x = x; // Alignment helper
        let mut written_chars = 0;
        for j in (0..i).rev() {
            self.write_char_absolute(
                start_x + (written_chars * CHAR_RASTER_WIDTH),
                y,
                buffer[j] as char,
            );
            written_chars += 1;
        }
    }

    // --- Cursor Logic ---

    fn draw_cursor(&mut self) {
        for dy in 0..CHAR_RASTER_HEIGHT.val() as usize {
            for dx in 0..CHAR_RASTER_WIDTH {
                self.write_pixel(self.x_pos + dx, self.y_pos + dy, 0xFF);
            }
        }
    }

    fn erase_cursor(&mut self) {
        for dy in 0..CHAR_RASTER_HEIGHT.val() as usize {
            for dx in 0..CHAR_RASTER_WIDTH {
                self.write_pixel(self.x_pos + dx, self.y_pos + dy, 0);
            }
        }
    }
}

unsafe impl Send for FrameBufferWriter {}
unsafe impl Sync for FrameBufferWriter {}

impl fmt::Write for FrameBufferWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            self.write_char(c);
        }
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

// --- 1.B: Dynamic Stats ---
/// Updates the header with uptime ticks. Called by Timer.
pub fn update_header_uptime(ticks: u64) {
    if let Some(mut guard) = WRITER.try_lock() {
        if let Some(ref mut writer) = *guard {
            // 1. Clear right side of header
            let clear_x = writer.width() - 150;
            writer.draw_rect(clear_x, 0, 150, HEADER_HEIGHT, 0xFF); // Amber background

            // 2. Draw "Up: " label
            let label = "Up: ";
            let mut x = clear_x + 5;
            for c in label.chars() {
                writer.write_char_absolute(x, 2, c);
                x += CHAR_RASTER_WIDTH;
            }

            // 3. Draw number
            writer.write_int_absolute(x, 2, ticks);

            // 4. Draw " ticks"
            x += (digits(ticks) + 1) * CHAR_RASTER_WIDTH;
            // We can skip units to save space/logic
        }
    }
}

// Helper to count digits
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

// --- 3.A: Boot Progress Bar ---
/// Draws a progress bar at the bottom of the screen
pub fn draw_boot_progress(current: usize, total: usize) {
    if let Some(ref mut writer) = *WRITER.lock() {
        let bar_width = writer.width() - 40; // 20px padding each side
        let bar_height = 10;
        let x_start = 20;
        let y_start = writer.height() - 30; // Near bottom

        // 1. Draw empty bar outline (Amber)
        writer.draw_rect(x_start, y_start, bar_width, bar_height, 0xFF);
        // Clear inside (Black)
        writer.draw_rect(x_start + 2, y_start + 2, bar_width - 4, bar_height - 4, 0);

        // 2. Fill progress
        let progress_width = (bar_width - 4) * current / total;
        writer.draw_rect(
            x_start + 2,
            y_start + 2,
            progress_width,
            bar_height - 4,
            0xFF,
        );
    }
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
