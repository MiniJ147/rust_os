use x86_64::instructions::segmentation;
use x86_64::registers::segmentation::Segment;
use x86_64::structures::gdt::SegmentSelector;
use x86_64::structures::idt::InterruptStackFrame;

pub type HandlerFunc = extern "x86-interrupt" fn(InterruptStackFrame);
pub type HandlerFuncWithErrCode =
    extern "x86-interrupt" fn(InterruptStackFrame, error_code: u64) -> ();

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
    fn from_addr(gdt_selector: SegmentSelector, handler_ptr: u64) -> Self {
        IdtEntry {
            gdt_selector: gdt_selector,
            opts: EntryOptions::new(),
            func_ptr_low: handler_ptr as u16,
            func_ptr_mid: (handler_ptr >> 16) as u16,
            func_ptr_high: (handler_ptr >> 32) as u32,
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
        self.set_raw_handler(entry, handler as u64)
    }

    pub fn set_handler_with_err_code(
        &mut self,
        entry: u8,
        handler: HandlerFuncWithErrCode,
    ) -> &mut EntryOptions {
        self.set_raw_handler(entry, handler as u64)
    }

    fn set_raw_handler(&mut self, entry: u8, handler_ptr: u64) -> &mut EntryOptions {
        self.entries[entry as usize] =
            IdtEntry::from_addr(segmentation::CS::get_reg(), handler_ptr);
        &mut self.entries[entry as usize].opts
    }
}

pub fn init() {
    IDT.load();
}

use crate::println;

/// divide by zero exception handler X/0
extern "x86-interrupt" fn divide_by_zero_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: DIVIDE BY ZERO\n{:#?}", stack_frame);
    loop {}
}

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: BREAK POINT\n{:#?}", stack_frame);
}

/// double fault handler, occurs when interrupt occurs while trying to handle the original one (2 interrupts in one).
extern "x86-interrupt" fn double_fault_handler(stack_frame: InterruptStackFrame, _error_code: u64) {
    println!("EXCEPTION: DOUBLE FAULT\n{:#?}", stack_frame);
    loop {}
}

lazy_static::lazy_static! {
    static ref IDT: Idt = {
        let mut idt = Idt::new();

        idt.set_handler(0, divide_by_zero_handler);
        idt.set_handler(3, breakpoint_handler);
        idt.set_handler_with_err_code(8, double_fault_handler);

        idt
    };
}
