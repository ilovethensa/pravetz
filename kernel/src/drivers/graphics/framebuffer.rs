use bootloader_api::info::{FrameBufferInfo, PixelFormat};
use core::{fmt, ptr};
use noto_sans_mono_bitmap::{
    get_raster, get_raster_width, FontWeight, RasterHeight, RasterizedChar,
};
use spin::Mutex;

static WRITER: Mutex<Option<FrameBufferWriter>> = Mutex::new(None);
static CURSOR_STATE: Mutex<CursorState> = Mutex::new(CursorState {
    visible: true,
    x_pos: 0,
    y_pos: 0,
    print_in_progress: false,
});

struct CursorState {
    visible: bool,
    x_pos: usize,
    y_pos: usize,
    print_in_progress: bool,
}

const LINE_SPACING: usize = 2;
const LETTER_SPACING: usize = 0;
const BORDER_PADDING: usize = 1;

const CHAR_RASTER_HEIGHT: RasterHeight = RasterHeight::Size16;
const CHAR_RASTER_WIDTH: usize = get_raster_width(FontWeight::Regular, CHAR_RASTER_HEIGHT);
const BACKUP_CHAR: char = '?';
const FONT_WEIGHT: FontWeight = FontWeight::Regular;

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
}

impl FrameBufferWriter {
    pub fn new(framebuffer: &'static mut [u8], info: FrameBufferInfo) -> Self {
        let mut logger = Self {
            framebuffer,
            info,
            x_pos: 0,
            y_pos: 0,
        };
        logger.clear();
        logger
    }

    fn newline(&mut self) {
        self.y_pos += CHAR_RASTER_HEIGHT.val() + LINE_SPACING;
        self.carriage_return()
    }

    fn carriage_return(&mut self) {
        self.x_pos = BORDER_PADDING;
    }

    pub fn clear(&mut self) {
        self.x_pos = BORDER_PADDING;
        self.y_pos = BORDER_PADDING;
        self.framebuffer.fill(0);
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
        let amber = (255u16 * intensity as u16 / 255u16) as u8;
        let color = match self.info.pixel_format {
            PixelFormat::Rgb => [amber, amber / 2, 0, 0],
            PixelFormat::Bgr => [0, amber / 2, amber, 0],
            PixelFormat::U8 => [if intensity > 200 { 0xf } else { 0 }, 0, 0, 0],
            other => {
                self.info.pixel_format = PixelFormat::Rgb;
                panic!("pixel format {:?} not supported in logger", other)
            }
        };
        let bytes_per_pixel = self.info.bytes_per_pixel;
        let byte_offset = pixel_offset * bytes_per_pixel;
        self.framebuffer[byte_offset..(byte_offset + bytes_per_pixel)]
            .copy_from_slice(&color[..bytes_per_pixel]);
        let _ = unsafe { ptr::read_volatile(&self.framebuffer[byte_offset]) };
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

fn draw_cursor_at(writer: &mut FrameBufferWriter, x: usize, y: usize) {
    let color = 0xFF;
    for dy in 0..CHAR_RASTER_HEIGHT.val() as usize {
        for dx in 0..CHAR_RASTER_WIDTH {
            writer.write_pixel(x + dx, y + dy, color);
        }
    }
}

fn erase_cursor_at(writer: &mut FrameBufferWriter, x: usize, y: usize) {
    for dy in 0..CHAR_RASTER_HEIGHT.val() as usize {
        for dx in 0..CHAR_RASTER_WIDTH {
            writer.write_pixel(x + dx, y + dy, 0);
        }
    }
}

pub fn init(framebuffer: &'static mut [u8], info: FrameBufferInfo) {
    *WRITER.lock() = Some(FrameBufferWriter::new(framebuffer, info));
}

pub fn clear() {
    if let Some(ref mut writer) = *WRITER.lock() {
        writer.clear();
    }
}

pub fn hide_cursor() {
    let mut state = CURSOR_STATE.lock();
    if let Some(ref mut writer) = *WRITER.lock() {
        if state.visible && !state.print_in_progress {
            erase_cursor_at(writer, state.x_pos, state.y_pos);
        }
    }
    state.visible = false;
}

pub fn show_cursor() {
    let mut state = CURSOR_STATE.lock();
    if let Some(ref mut writer) = *WRITER.lock() {
        if !state.visible && !state.print_in_progress {
            draw_cursor_at(writer, state.x_pos, state.y_pos);
        }
    }
    state.visible = true;
}

pub fn toggle_cursor() {
    let mut state = CURSOR_STATE.lock();
    if state.print_in_progress {
        return;
    }

    if let Some(ref mut writer) = *WRITER.lock() {
        if state.visible {
            erase_cursor_at(writer, state.x_pos, state.y_pos);
        } else {
            draw_cursor_at(writer, state.x_pos, state.y_pos);
        }
        state.visible = !state.visible;
    }
}

pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;

    {
        let mut state = CURSOR_STATE.lock();
        state.print_in_progress = true;

        if let Some(ref mut writer) = *WRITER.lock() {
            if state.visible {
                erase_cursor_at(writer, state.x_pos, state.y_pos);
            }
            let _ = writer.write_fmt(args);
            state.x_pos = writer.x_pos;
            state.y_pos = writer.y_pos;
            if state.visible {
                draw_cursor_at(writer, state.x_pos, state.y_pos);
            }
        }
        state.print_in_progress = false;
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
