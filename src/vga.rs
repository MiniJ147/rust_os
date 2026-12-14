// File: vga.rs
// Purpose: VGA TextMode Driver for Kernel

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

pub struct Buffer {
    addr: *mut u8,
    pointer: usize,       // tracks position in text_buf
    text_buf: [u8; 2000], // 80 cols x 25 rows text space
    attr_buf: [u8; 2000], // 80 cols x 25 rows attribute space
}

impl Buffer {
    pub fn new() -> Self {
        Buffer {
            addr: 0xb8000 as *mut u8, // 0xb8000 start of VGA text buffer
            pointer: 0,
            text_buf: [0; 2000],
            attr_buf: [0; 2000],
        }
    }

    fn ptr_new_line(&self) -> usize {
        let curr_row = self.pointer / ROWS;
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
            self.pointer = (self.pointer + 1) % 2000;
        }
    }

    pub fn refresh(&self) {
        for i in 0..2000 {
            unsafe {
                *self.addr.offset(i as isize * 2) = self.text_buf[i];
                *self.addr.offset(i as isize * 2 + 1) = self.attr_buf[i];
            }
        }
    }
}
