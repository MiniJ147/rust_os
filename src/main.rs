#![no_std]
#![no_main]

mod vga;
use core::panic::PanicInfo;

use crate::vga::Buffer;

static HELLO: &[u8] = b"Hello World!\n";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut vga_buf = Buffer::new();

    vga_buf.write("Hello\nHello2!");
    vga_buf.refresh();
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
