#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

mod interrupts;
mod vga;
use core::arch::asm;
use core::panic::PanicInfo;

fn trigger_divide_by_zero() {
    unsafe {
        asm!(
            "mov dx, 0",
            "div dx",
            in("ax") 1u16,
            in("dx") 0u16,
            options(nostack)
        );
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello world!");

    interrupts::init();

    println!(
        "Println! macro is working within the KERNEL! {}",
        "LETS GO!"
    );

    println!("Before breakpoint...");
    unsafe {
        core::arch::asm!("int3");
    }
    println!("It did not crash! Resumed execution.");

    // trigger_divide_by_zero();

    // println!("After divide by zero");
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
