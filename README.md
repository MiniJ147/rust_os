# RustOS

Simple operating system built in Rust with the following resources:
1. [osdev.org](https://wiki.osdev.org/Introduction)
2. [Writing an OS in Rust by Philipp Oppermann](https://os.phil-opp.com/)

# Dev Log
A Collection of notes and changes made throughout this project.

## 12/15/26:
Continuing Interrupts...

### Interrupts (Again)
An exception signals that something is wrong with the current instruction. (Divide by Zero)

When an exception occurs, the CPU interrupts its current work and immediately calls a specific exception handler function. 

In order to catch and handle exceptions we have to set up a **Interrupt Descriptor Table (IDT)**. 
In this table we specify a handler function for each CPU exception. The hardware uses this table directly, so we need to follow a predefined format.


Each Entry should have the following 16-byte structure:
```rust
struct Entry {
    func_ptr_lower: u16,
    GDT_selector: u16,
    opts: u16,
    func_ptr_middle: u16,
    func_ptr_upper: u32
    reserved: u32
}
```

The options field has the following format:
```
Bits
0-2     Interrupt Stack Table
3-7     Reserved
8       Interrupt/Trap Gate
9-11    Must be one
12      Must be zero
13-14   Descriptor Privilege Level (DPL)
15      Present
```

Each exception has a predefined IDT index. Because of this the hardware can automatically load the corresponding IDT entry for each exception. The **Exception Table** shows the IDT indexes of all exceptions.

When an exception occurs the CPU does the following:
1. Reads entry from IDT
2. Push registers on stack
3. Disable interrupts if entry is interrupt gate
4. Load GDT selector into CS segment
5. Jump to specified handler function

Once the IDT is created and the functions are laid out. You need to tell the CPU to load the current IDT. This is accomplished through a special register to store the IDTs ptr and length. known as the `lidt` instruction.



## 12/14/26:
Took a long break from this project but coming back now. Just working at the end of the night on a sess. Just catching up on how things work.

Dependency
```
cargo install bootimage
```

To Build:
```
cargo bootimage
```

To Run:
```
qemu-system-x86_64 -drive format=raw,file=target/x86_64-rust_os/debug/bootimage-rust_os.bin
```

### VGA Text Mode
To get text rendering to the screen we need to use the VGA Text mode.

Each screen character is represented by two bytes aligned as a **16-bit** word accessible by the CPU in a single operation.

A character is broken down into the following memory layout:
- The first byte is used to set the *attribute*
- The second byte is used to set the *character*

The attribute is broken down into:
- first byte = blink
- second - fourth = background color
- fifth to eight = Foreground color

The VGA text buffer is located at physical memory address **0xB8000*. 

```rust
static HELLO: &[u8] = b"Hello World!";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let vga_buffer = 0xb8000 as *mut u8;

    for (i, &byte) in HELLO.iter().enumerate() {
        unsafe {
            *vga_buffer.offset(i as isize * 2) = byte;
            *vga_buffer.offset(i as isize * 2 + 1) = 0b10001110;
        }
    }

    loop {}
}
```

**Going to write my VGA buffer.**
The goal for this part is to have a safe 80x25 grid to write text on.   
When it overlaps we will overwrite from the beginning.   
After we get access to RAM we can then improve the functionality of our text.  

Ok so we have a good point for the VGA buffer. We have the println! macro working. 
Involved some funny marco stuff that I'm not entire confident in. But we will learn more as we go.

### Interrupts
[wiki.osdev.org/x86_interrupts](https://wiki.osdev.org/X86_Interrupts)  
**Interrupts** are signals from a device, such as a keyboard or a hard drive, to the CPU, telling it to immediately stop whatever it is currently doing and do something else.
For example, a keyboard controller can send an interrupt when a character key was pressed. Then the OS can display the character on screen immediately, even if the CPU was doing something completely unrelated before.

When a specific interrupt arises, the CPU looks up an entry for that specific interrupt from a table provided by the OS. This table is called the **Interrupt Descriptor Table (IDT)** and can have up to 256 entries (size can vary depending on CPU architecture).

This code that is run response to the interrupt is known as a **interrupt service routine (ISR)** or an **interrupt handler**.

#### Types of Interrupts
**Exceptions:** generated internally by the CPU and used to alert the running kernel of an event or situation which requires its attention.  

**Interrupt Request (IRQ) or Hardware Interrupt:** generated externally by the chip set, and it is signaled by latching onto the #INTR pin or equivalent signal of the CPU in question.

**Software Interrupt:** is an interrupt signaled by software running on a CPU to indicate that it needs the kernel's attention. These types of interrupts are generally used for **System Calls**. The instruction which is used to initiate a software interrupt is the "INT" instruction. An x86 CPU can use any of the 256 available interrupt vectors for software interrupts, kernels general choose one.

#### What do I need to do?
- Make space for the interrupt descriptor table
- Tell the CPU where that space is 
- Tell the PIC that ou no longer want to use the BIOS defaults
- Write a couple of ISR handlers 
- Put the addresses of the ISR handlers in the appropriate descriptors 
- Enable all supported interrupts in the IRQ mask (of the PIC)


### Global Descriptor Table (GDT)
[wiki.osdev.org/GDT_Tutorial](https://wiki.osdev.org/GDT_Tutorial)  
Each descriptor stores information about a single object (e.g. service routine, a task, a chunk of code or data) the CPU might need at some time. We have three types of this table:
1. Global Descriptor Table
2. Local Descriptor Table
3. Interrupt Descriptor Table

Each table is defined using their size and **linear address** to the CPU.

**Segmentation**  
Segmentation is the first memory protection scheme that was supported by the x86 architecture.
It involves splitting the real memory into dependent, discriminated segments or sections, each for a different purpose like code, data stack and so on.

Segmentation as a technique for memory protection is considered obsolete. However it is needed to transition between long mode and compatibility mode.

**Segment Register**  
A register of your CPU that refers to a segment for a particular (CS,DS,SS,ES) purpose or for general use (FS,GS).

**Segment Selector**
A reference to a descriptor which you can load into a segment register - the selector is an offset into a descriptor table pointing to one of its entries.

**Segment Descriptor**
An entry in a descriptor table. These are binary data structure that tells the CPU the attributes of a given segment.

What I am taking away from this is that the GDT uses segmentation to layout its memory. Our CPU holds a segment register which tells 

## 11/16/26:
Followed: [A Freestanding Rust Binary](https://os.phil-opp.com/freestanding-rust-binary/)
1. Removed std 
2. Provided Panic Implementation
3. Disabled Unwinding
4. Removed Main and Provide C _start func
5. Removed linking errors

to build:
```bash
rustup target add thumbv7em-none-eabihf # if you don't have it installed

cargo build --target thumbv7em-none-eabihf  
```

The purpose of this section is to get rust to compile a **bare metal** application. 
A bare metal application is one that requires no OS to run. 
The application has direct access to the hardware resources with no kernel. 
However, this means we lose the standard library and everything built on these abstractions. Thats okay because we need our kernel to be a bare-metal application. 

## Part 2
Followed: [A Minimal Rust Kernel](https://os.phil-opp.com/minimal-rust-kernel/)
yada...

## The boot process:  
When you turn on your computer, it begins executing firmware code that is stored in the motherboards ROM.
This code performs a **power-on self tests (POST)**, to set the initial state of the device and detect if any hardware components are non-functional. It detects available RAM, and rpe-initializes the CPU and hardware. 
Afterwards, it looks for a bootable disk and starts booting the operating system kernel.

On x86 there are two firmware standards:
1. Basic Input/Output System (BIOS)
2. Unified Extensible Firmware Interface (UEFI).

```
Personal Note: (not from blog)
The purpose of these 2 firmwares is to act as the low-level bridge between a computers physical hardware and the operating system during the pre-boot startup phase.

When you turn on your computer, the CPU startrs in a blank state with no drivers or operating system loaded in RAM. 

The motherboard firmware steps in to:
1. Perform a POST: check vital hardware is present and working 
2. Initialize Hardware: wake up and configure system components like input devices, graphics output, etc..
3. Provide System Data & Background tasks
4. Hand Off to the OS: locate a bootable storage drive, read the bootloader, and launch the operating system.

This bootable firmware is the classic Chicken and Egg problem. We need the firmware to get some jumping off point.

UEFI replaced BIOS because legacy BIOS could no longer handle modern computer hardware, storage sizes, and security demands.
```

The BIOS after running its tests on the hardware looks for *bootable disks*. 
If it finds one the control is transferred to its *bootloader*, which is a 512-byte protion of executable code stored at the disk's beginning.
Most bootloaders are large than 512 bytes, so bootloaders are commonly split into a small stage, which fits into 512 bytes, and a second stage, which is loaded by the first stage.

The *bootloader* has to determine the location of the *kernel image* on the disk and load it into memory.

It also needs to switch the CPU into 64-bit long moe, where 64-bit registers and the complete main memory is available.

Its third job is to query certain information from the BOIS and pass it to the OS kernel.

Writing a bootloader is a bit cumbersome and requires assembly language and a lot of magic values. To bypass this you can use a tool named **bootimage** that automatically prepends a bootloader to your kernel. For now I will skip building a bootloader and will use the tool instead.

## Summary
I think I am happy with todays progress. 

I would like to go back and learn a little fundamental concepts. I feel like I'm jumping a little too fast?

Other than that this is the farthest I got with an OS project. Still confused on a lot of things, but just going to keep pushing and see. I think I fall into the trap of trying to understand everything all at once, instead of just tackling it bit by bit. 