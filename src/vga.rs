/*  File: vga.rs
    Purpose: VGA TextMode Driver for Kernel
*/
use core::fmt;
use lazy_static;
use spin::Mutex;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0,
    Blue = 1,
    Green = 2,
    Cyan = 3,
    Red = 4,
    Magenta = 5,
    Brown = 6,
    LightGray = 7,
    DarkGray = 8,
    LightBlue = 9,
    LightGreen = 10,
    LightCyan = 11,
    LightRed = 12,
    Pink = 13,
    Yellow = 14,
    White = 15,
}

const COLS: usize = 80;
const ROWS: usize = 25;
const BUF_SIZE: usize = COLS * ROWS;
const VGA_ADDR: usize = 0xb8000;

pub struct Buffer {
    pointer: usize,           // tracks position in text_buf
    text_buf: [u8; BUF_SIZE], // 80 cols x 25 rows text space
    attr_buf: [u8; BUF_SIZE], // 80 cols x 25 rows attribute space
}

impl Buffer {
    pub fn new() -> Self {
        Buffer {
            pointer: 0,
            text_buf: [0; BUF_SIZE],
            attr_buf: [0; BUF_SIZE],
        }
    }

    fn addr(&self) -> *mut u8 {
        VGA_ADDR as *mut u8
    }

    fn ptr_new_line(&self) -> usize {
        let curr_row = self.pointer / COLS;
        ((curr_row + 1) % ROWS) * COLS // ensure wrap around
    }

    pub fn write(&mut self, _str: &str) {
        for chr in _str.chars() {
            if chr == '\n' {
                self.pointer = self.ptr_new_line();
                continue; // don't render not valid char in VGA
            }
            self.text_buf[self.pointer] = chr as u8;
            self.attr_buf[self.pointer] = 0b10000011;
            self.pointer = (self.pointer + 1) % BUF_SIZE;
        }
        self.refresh();
    }

    pub fn refresh(&self) {
        let addr = self.addr();
        for i in 0..BUF_SIZE {
            unsafe {
                addr.add(i * 2).write_volatile(self.text_buf[i]);
                addr.add(i * 2 + 1).write_volatile(self.attr_buf[i]);
            }
        }
    }
}

impl fmt::Write for Buffer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write(s);
        Ok(())
    }
}

lazy_static::lazy_static! {
    pub static ref BUFFER: Mutex<Buffer> = Mutex::new(Buffer {
        pointer: 0,
        text_buf: [0; BUF_SIZE],
        attr_buf: [0; BUF_SIZE],
    });
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::vga::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    BUFFER.lock().write_fmt(args).unwrap();
}
