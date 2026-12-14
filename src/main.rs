#![no_std]
#![no_main]

mod vga;
use core::panic::PanicInfo;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello world!");
    println!(
        "Println! macro is working within the KERNEL! {}",
        "LETS GO!"
    );
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
