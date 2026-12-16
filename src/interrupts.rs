use x86_64::instructions::segmentation;
use x86_64::registers::segmentation::Segment;
use x86_64::structures::gdt::SegmentSelector;

type HandlerFunc = extern "C" fn() -> !;

use lazy_static;

#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct EntryOptions(u16);

impl EntryOptions {
    pub const fn minimal() -> Self {
        // Bits 9..11 must be 1 (0b1110_0000_0000 = 0x0E00) for a 64-bit Interrupt/Trap Gate
        EntryOptions(0x0E00)
    }

    pub fn new() -> Self {
        let mut opts = Self::minimal();
        opts.set_present(true).disable_interrupts(true);
        opts
    }

    pub fn set_present(&mut self, present: bool) -> &mut Self {
        if present {
            self.0 |= 1 << 15;
        } else {
            self.0 &= !(1 << 15);
        }
        self
    }

    pub fn disable_interrupts(&mut self, disable: bool) -> &mut Self {
        // Bit 8: 0 = Interrupt Gate (disables interrupts), 1 = Trap Gate
        if disable {
            self.0 &= !(1 << 8);
        } else {
            self.0 |= 1 << 8;
        }
        self
    }

    pub fn set_privilege_level(&mut self, dpl: u16) -> &mut Self {
        self.0 = (self.0 & !(0b11 << 13)) | ((dpl & 0b11) << 13);
        self
    }

    pub fn set_stack_index(&mut self, index: u16) -> &mut Self {
        // IST index is 1-based in hardware (0 means don't switch stacks)
        self.0 = (self.0 & !0b111) | ((index + 1) & 0b111);
        self
    }
}

#[repr(C, align(16))]
pub struct Idt {
    entries: [IdtEntry; 16],
}

// #repr(C, packed) attribute ensures that the compiler keeps the field ordering (NO padding)
// x86_64 structures implement ugly bitmask math to set options and gdt_selector
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct IdtEntry {
    func_ptr_low: u16,
    gdt_selector: SegmentSelector,
    opts: EntryOptions,
    func_ptr_mid: u16,
    func_ptr_high: u32,
    reserved: u32,
}

impl IdtEntry {
    fn new(gdt_selector: SegmentSelector, handler: HandlerFunc) -> Self {
        let ptr = handler as u64;
        IdtEntry {
            gdt_selector: gdt_selector,
            opts: EntryOptions::new(),
            func_ptr_low: ptr as u16,
            func_ptr_mid: (ptr >> 16) as u16,
            func_ptr_high: (ptr >> 32) as u32,
            reserved: 0,
        }
    }

    fn missing() -> Self {
        IdtEntry {
            func_ptr_low: 0,
            gdt_selector: SegmentSelector(0),
            opts: EntryOptions::minimal(),
            func_ptr_mid: 0,
            func_ptr_high: 0,
            reserved: 0,
        }
    }
}

impl Idt {
    pub fn new() -> Self {
        Idt {
            entries: [IdtEntry::missing(); 16],
        }
    }

    // 'static referenced IDT MUST be valid as long as our kernel runs
    pub fn load(&'static self) {
        // Loads the IDT table into active IDT table for our CPU
        use core::mem::size_of;
        use x86_64::VirtAddr;
        use x86_64::instructions::tables::{DescriptorTablePointer, lidt};

        // TODO: understand this code snippet
        // (Yes it is loading the IDT for the CPU, but rather why base and limit are the values they are)
        let ptr = DescriptorTablePointer {
            base: VirtAddr::new(self as *const _ as u64),
            limit: (size_of::<Self>() - 1) as u16,
        };

        unsafe { lidt(&ptr) };
    }

    pub fn set_handler(&mut self, entry: u8, handler: HandlerFunc) -> &mut EntryOptions {
        self.entries[entry as usize] = IdtEntry::new(segmentation::CS::get_reg(), handler);
        return &mut self.entries[entry as usize].opts;
    }
}

pub fn init() {
    IDT.load();
}

use crate::println;

extern "C" fn divide_by_zero_handler() -> ! {
    println!("EXCEPTION: DIVIDE BY ZERO");
    loop {}
}

lazy_static::lazy_static! {
    static ref IDT: Idt = {
        let mut idt = Idt::new();

        idt.set_handler(0, divide_by_zero_handler);

        idt
    };
}
