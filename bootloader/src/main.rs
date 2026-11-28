#![no_std]
#![no_main]

use mspm0l2228_hal::gpio::gpiob_mod::Pin;
// pick a panicking behavior
use panic_halt as _; // you can put a breakpoint on `rust_begin_unwind` to catch panics
// use panic_abort as _; // requires nightly
// use panic_itm as _; // logs messages over ITM; requires ITM support
// use panic_semihosting as _; // logs messages to the host stderr; requires a debugger

use cortex_m_rt::entry;

use core::arch::asm;
use core::panic;
use ed25519_dalek::{Signature, VerifyingKey};
use mspm0l2228_hal::dma;
use mspm0l2228_hal::flash::Flash;
use mspm0l2228_hal::mpu::mpu_config::{
    AccessPermission, CachePolicy, MemoryAttributes, Region, Size, Subregions,
};
use mspm0l2228_hal::mpu::{ArrayVec, Mpu};
use mspm0l2228_hal::pac::CorePeripherals;
use mspm0l2228_hal::pac::{self, Peripherals};
use mspm0l2228_hal::uart::{Uart0, UartRead};

/// Ed25519 public keys of the trusted vendors. Index = uid - 1.
static VENDOR_KEYS: [[u8; 32]; 8] = [
    // vendor 1
    [
        0xfe, 0x30, 0x84, 0xea, 0xc7, 0xa3, 0xe2, 0x5c, 0xd9, 0x32, 0x57, 0x76, 0x9c, 0x07, 0x50,
        0x96, 0xde, 0x5c, 0x32, 0x5a, 0xb6, 0xfb, 0x4b, 0xe2, 0xc7, 0xaf, 0xb8, 0x07, 0x73, 0x7f,
        0xf3, 0x7e,
    ],
    // vendor 2
    [
        0xd9, 0x72, 0xb6, 0xa1, 0x08, 0x11, 0xf1, 0x28, 0xaf, 0x66, 0x0a, 0x04, 0x4b, 0x4d, 0x6e,
        0x4b, 0x08, 0xf2, 0x1c, 0x88, 0xb0, 0x65, 0xf7, 0x7f, 0xef, 0x83, 0xb5, 0x55, 0x32, 0xb4,
        0x41, 0x9e,
    ],
    // vendor 3
    [
        0xf0, 0xa2, 0x04, 0x4b, 0x62, 0xa1, 0x74, 0x95, 0xca, 0xe8, 0x0e, 0x7b, 0xd0, 0x63, 0xc8,
        0xd5, 0xee, 0x6c, 0x5f, 0xf1, 0xd7, 0xd6, 0x90, 0x18, 0x34, 0xce, 0xa5, 0x2d, 0xb6, 0xbd,
        0xa6, 0x02,
    ],
    // vendor 4
    [
        0x78, 0xfa, 0x7f, 0xe4, 0xf5, 0xda, 0xac, 0x93, 0x06, 0x6e, 0x32, 0xcb, 0x79, 0x42, 0xf2,
        0xfd, 0xb9, 0x34, 0xa5, 0x73, 0x9a, 0x30, 0xbc, 0x4d, 0xef, 0xf5, 0x40, 0x38, 0xe5, 0xe1,
        0x2d, 0x9e,
    ],
    // vendor 5
    [
        0xe1, 0x10, 0x77, 0xe9, 0x84, 0x12, 0x7b, 0x45, 0x0a, 0x20, 0x94, 0x23, 0x9b, 0xe6, 0x92,
        0x19, 0xc6, 0x81, 0x65, 0xa0, 0x9e, 0x99, 0xdc, 0xf0, 0x6b, 0xa0, 0x96, 0xae, 0xa1, 0x3e,
        0x03, 0x81,
    ],
    // vendor 6
    [
        0x5c, 0xe1, 0x9d, 0xfc, 0x9d, 0x89, 0x86, 0xe6, 0xc8, 0x71, 0x73, 0x0a, 0xed, 0x5e, 0xbd,
        0x9d, 0x93, 0xcd, 0x17, 0x24, 0xb3, 0x0d, 0x7f, 0x19, 0xb2, 0x4b, 0xa9, 0xc0, 0x58, 0x80,
        0x88, 0x22,
    ],
    // vendor 7
    [
        0xe6, 0x21, 0x5e, 0x18, 0xd1, 0xf9, 0xf4, 0x5b, 0x21, 0x43, 0x07, 0x2d, 0x17, 0x64, 0xd5,
        0xf4, 0x82, 0x99, 0x2e, 0x37, 0x76, 0x4b, 0x41, 0x12, 0x7e, 0x4a, 0x95, 0x2c, 0xcb, 0x03,
        0xc3, 0xe1,
    ],
    // vendor 8
    [
        0x9e, 0x9b, 0x06, 0xe5, 0x06, 0x0c, 0xeb, 0x54, 0x7a, 0x3c, 0xd2, 0x1d, 0x57, 0xb6, 0xc4,
        0xba, 0x95, 0x1b, 0x91, 0x51, 0x32, 0x77, 0x9d, 0xec, 0xef, 0xdc, 0x55, 0x5b, 0x1b, 0x18,
        0x05, 0x05,
    ],
];

const RSTCAUSE: *const u32 = 0x400B_0220 as *const u32;
const RESETLEVEL: *mut u32 = 0x400B_0300 as *mut u32;
const RESETCMD: *mut u32 = 0x400B_0304 as *mut u32;
const CAUSE_SW_SYSRST: u32 = 0x1B;

pub fn reset_to_bootloader() -> ! {
    unsafe {
        RESETLEVEL.write_volatile(0); // 0 = SYSRST
        RESETCMD.write_volatile(0xE400_0001); // key + GO
    }
    loop {
        cortex_m::asm::nop();
    }
}

#[inline(always)]
fn delay(millis: u32) {
    // 75449 -> .98126864
    for _ in 0..(millis * 76889 / 10) {
        unsafe { asm!("nop") };
    }
}

fn read_u32(uart: &Uart0) -> u32 {
    let a = uart.read_byte_blocking();
    let b = uart.read_byte_blocking();
    let c = uart.read_byte_blocking();
    let d = uart.read_byte_blocking();
    let size: u32 = ((d as u32) << 24) + ((c as u32) << 16) + ((b as u32) << 8) + ((a as u32) << 0);
    size
}

core::arch::global_asm!(
    ".section .text.SVCall, \"ax\"",
    ".global SVCall",
    ".thumb_func",
    "SVCall:",
    "ldr  r0, [sp, #0]", // image stack top (the caller's r0, stacked on MSP)
    "ldr  r1, [sp, #4]", // image entry address (the caller's r1)
    "subs r0, r0, #32",  // room for an 8-word exception frame on the image's stack
    "movs r2, #0",
    "str  r2, [r0, #0]",  // r0
    "str  r2, [r0, #4]",  // r1
    "str  r2, [r0, #8]",  // r2
    "str  r2, [r0, #12]", // r3
    "str  r2, [r0, #16]", // r12
    "str  r2, [r0, #20]", // lr
    "str  r1, [r0, #24]", // pc = entry
    "movs r2, #1",
    "lsls r2, r2, #24",
    "str  r2, [r0, #28]", // xPSR: Thumb bit
    "msr  psp, r0",
    "movs r0, #1",
    "msr  control, r0",     // nPRIV = 1 (SPSEL is set by the EXC_RETURN below)
    "ldr  r0, =0xFFFFFFFD", // EXC_RETURN: thread mode, return on PSP
    "bx   r0",
    ".ltorg",
);

unsafe fn bootload() -> ! {
    unsafe {
        cortex_m::interrupt::disable();
        let p = Peripherals::steal();
        p.uart0.uart0_gprcm(0).uart0_rstctl().write(|w| {
            w.resetassert().assert();
            w.resetstkyclr().clr();
            w.key_unlock().unlock()
        }); // reset uart to default
        p.dma
            .dma_dmachan(2)
            .dma_dmactl()
            .write(|w| w.dmaen().disable());
        // disable channel 2 used by uart
        // supposedly flash is reset after every command
        core::ptr::write_volatile(0xE000_E180 as *mut u32, 0xFFFF_FFFF); // ICER
        core::ptr::write_volatile(0xE000_E280 as *mut u32, 0xFFFF_FFFF); // ICPR
        cortex_m::asm::dsb();
        cortex_m::asm::isb();

        const FLASH_ATTR: MemoryAttributes = MemoryAttributes::Normal {
            shareable: false,
            cache_policy: CachePolicy::WriteThrough,
        };
        const SRAM_ATTR: MemoryAttributes = MemoryAttributes::Normal {
            shareable: true,
            cache_policy: CachePolicy::WriteThrough,
        };

        let regions: ArrayVec<Region, { Mpu::REGION_COUNT as usize }> = [
            // 0: all of flash. Unprivileged code gets nothing. Keep it executable: NX applies to
            //    privileged code too, and your bootloader and its handlers run from here.
            Region {
                base_addr: 0x0000_0000,
                size: Size::S256K,
                subregions: Subregions::ALL,
                executable: true,
                permissions: AccessPermission::NoAccess,
                attributes: FLASH_ATTR,
            },
            // 1: the image's window. It overrides region 0 because it has a higher number.
            Region {
                base_addr: 0x0002_0000,
                size: Size::S8K,
                subregions: Subregions::ALL,
                executable: true,
                permissions: AccessPermission::ReadOnly,
                attributes: FLASH_ATTR,
            },
            // 2: image RAM
            Region {
                base_addr: 0x2020_0000,
                size: Size::S16K,
                subregions: Subregions::ALL,
                executable: false,
                permissions: AccessPermission::ReadWrite,
                attributes: SRAM_ATTR,
            },
            // 3: bootloader RAM
            Region {
                base_addr: 0x2020_4000,
                size: Size::S16K,
                subregions: Subregions::ALL,
                executable: false,
                permissions: AccessPermission::NoAccess,
                attributes: SRAM_ATTR,
            },
            // 4: GPIOA + GPIOB, so the image can drive the LEDs
            Region {
                base_addr: 0x400A_0000,
                size: Size::S16K,
                subregions: Subregions::ALL,
                executable: false,
                permissions: AccessPermission::ReadWrite,
                attributes: MemoryAttributes::Device,
            },
            // 5: IOMUX, only if the image has to change pin functions itself (see below)
            Region {
                base_addr: 0x4042_8000,
                size: Size::S4K, // probably enough: check the TRM
                subregions: Subregions::ALL,
                executable: false,
                permissions: AccessPermission::ReadWrite,
                attributes: MemoryAttributes::Device,
            },
            // 6: DMA: ONLY if you accept that the image can then bypass the MPU through it
            // Region {
            //     base_addr: 0x4042_A000,
            //     size: Size::S4K, // assumed; check the TRM for the block size
            //     subregions: Subregions::ALL,
            //     executable: false,
            //     permissions: AccessPermission::ReadWrite,
            //     attributes: MemoryAttributes::Device,
            // },
        ]
        .into_iter()
        .collect();

        let core = CorePeripherals::steal(); // or CorePeripherals::take().unwrap() once
        let mut mpu = Mpu::new(core.MPU);
        mpu.configure_unprivileged(&regions);
        cortex_m::interrupt::enable();

        core::arch::asm!(
            "svc 0",
            in("r0") 0x2020_4000,     // 0x2020_4000, chosen by you, not read from the image
            in("r1") 0x0002_00c1,           // validated entry address
            options(noreturn),
        );
    }
}
fn button_held(btn: &Pin<8>) -> bool {
    // Debounce: it must read "pressed" for the whole window.
    for _ in 0..20 {
        if !btn.is_low() {
            // is_low() / is_high(): HAL-specific; flip if active-high
            return false;
        }
        delay(1); // about 0.5 ms
    }
    true
}

fn app_is_valid() -> bool {
    let sp = unsafe { core::ptr::read_volatile(0x20000 as *const u32) };
    let rv = unsafe { core::ptr::read_volatile((0x20000 + 4) as *const u32) };
    sp == 0x2020_4000 && rv == 0x0002_00c1
}

fn flash_write(addr: u32, buf: &[u32], flash: &Flash) {
    if flash.simple_erase_page(&addr).is_err() {
        // red_led.set_high();
        panic!();
    }

    if flash.simple_write(&addr, &buf).is_err() {
        // red_led.set_high();
        panic!();
    }
}

fn verify_image(uid: u32, message: &[u8], sig: &[u8; 64]) -> bool {
    let Some(key_bytes) = VENDOR_KEYS.get((uid as usize).wrapping_sub(1)) else {
        return false; // uid out of range
    };
    let Ok(key) = VerifyingKey::from_bytes(key_bytes) else {
        return false;
    };
    let signature = Signature::from_bytes(sig);
    key.verify_strict(message, &signature).is_ok()
}

#[entry]
fn main() -> ! {
    let p = pac::Peripherals::take().unwrap();
    let dmav = dma::Dma::new(p.dma);
    let chans = dmav.chans();
    let uart = mspm0l2228_hal::uart::Uart0::new(p.uart0, &p.iomux, 115200, chans.chan2);
    let gpiob = mspm0l2228_hal::gpio::gpiob::new(p.gpiob);
    let gpiob_pins = gpiob.pins();
    let btn = gpiob_pins.pin8.into_input();
    let mut red_led = gpiob_pins.pin10.into_output();
    let mut green_led = gpiob_pins.pin9.into_output();
    red_led.set_low();
    green_led.set_low();

    let flash = Flash::new(p.flashctl, p.cpuss, p.factoryregion, p.sysctl);

    let cause = unsafe { RSTCAUSE.read_volatile() } & 0x1F;
    let forced = cause == CAUSE_SW_SYSRST;

    if !forced && !button_held(&btn) && app_is_valid() {
        unsafe { bootload() }
    }

    let mut a = uart.read_byte_blocking();
    let mut b = uart.read_byte_blocking();
    let mut c = uart.read_byte_blocking();
    let mut d = uart.read_byte_blocking();
    while (a != 0xde || b != 0xad || c != 0xc0 || d != 0xde)
        && (a != 0xde || b != 0xad || c != 0xbe || d != 0xef)
    {
        a = b;
        b = c;
        c = d;
        d = uart.read_byte_blocking();
    }

    if a == 0xde && b == 0xad && c == 0xc0 && d == 0xde {
        let stage_addr: u32 = 0x3e000;
        let run_addr: u32 = 0x20000;

        let size = read_u32(&uart);
        if size % 8 != 0 {
            red_led.set_high();
            delay(500);
            red_led.set_low();
            reset_to_bootloader();
        }

        if size > 1008 {
            red_led.set_high();
            delay(500);
            red_led.set_low();
            reset_to_bootloader();
        }

        let uid = read_u32(&uart);
        let vnum = read_u32(&uart);

        let mut signature: [u8; 64] = [0; 64];
        for i in 0..64 {
            signature[i] = uart.read_byte_blocking();
        }

        red_led.set_low();
        green_led.set_low();

        if flash.simple_erase_page(&stage_addr).is_err() {
            red_led.set_high();
            panic!(); // real
        }

        for i in 0..(size / 8) {
            let array = [read_u32(&uart), read_u32(&uart)];
            if flash.simple_write(&(stage_addr + 8 * i), &array).is_err() {
                red_led.set_high();
                panic!(); // real
            }
        }

        //c checking happens dowwqn
        let mut buf: [u8; 1008] = [0; 1008];
        flash.simple_read(stage_addr, &mut buf);
        let uid_bytes: [u8; 4] = uid.to_le_bytes();
        let vnum_bytes: [u8; 4] = vnum.to_le_bytes();

        let sigbuf: [u8; 1016] = {
            let mut out = [0; 1016];
            out[..4].copy_from_slice(&uid_bytes);
            out[4..8].copy_from_slice(&vnum_bytes);
            out[8..1016].copy_from_slice(&buf);
            out
        };
        if !verify_image(uid, &sigbuf[..(size + 8) as usize], &signature) {
            red_led.set_high();
            delay(500);
            red_led.set_low();
            reset_to_bootloader();
        }

        let slot = uid;
        if slot == 0 || slot > 8 {
            red_led.set_high();
            delay(500);
            red_led.set_low();
            reset_to_bootloader();
        }

        let mut buf_head: [u8; 16] = [0; 16];
        flash.simple_read(0x20000 + slot * 0x2000, &mut buf_head);

        if buf_head[0] != 0xff {
            let stored_vnum = buf_head[12] as u32
                + ((buf_head[13] as u32) << 8)
                + ((buf_head[14] as u32) << 16)
                + ((buf_head[15] as u32) << 24);
            if stored_vnum >= vnum {
                red_led.set_high();
                delay(500);
                red_led.set_low();
                reset_to_bootloader();
            }
        }

        let run_buf: [u32; 252] = core::array::from_fn(|i| {
            let chunk = buf[i * 4..(i + 1) * 4].try_into().unwrap();
            u32::from_le_bytes(chunk)
        });

        let head_buf: [u32; 4] = [0, 0, uid, vnum];
        flash_write(0x20000 + slot * 0x2000, &head_buf, &flash);
        flash_write(run_addr, &run_buf, &flash);
        if flash
            .simple_write(&(0x20000 + 16 + slot * 0x2000), &run_buf)
            .is_err()
        {
            red_led.set_high();
            panic!(); // real
        }

        green_led.set_high();
        delay(500);
        green_led.set_low();
        unsafe {
            bootload();
        }
    } else {
        let run_addr: u32 = 0x20000;
        let slot: u8 = uart.read_byte_blocking();
        if slot > 8 || slot == 0 {
            red_led.set_high();
            delay(500);
            red_led.set_low();
            reset_to_bootloader();
        }

        let mut slot_buf: [u8; 16] = [0; 16];
        flash.simple_read(0x20000 + slot as u32 * 0x2000, &mut slot_buf);
        if slot_buf[0] == 0xff {
            red_led.set_high();
            delay(500);
            red_led.set_low();
            reset_to_bootloader();
        }

        let mut buf: [u8; 1008] = [0; 1008];
        flash.simple_read(0x20000 + 16 + slot as u32 * 0x2000, &mut buf);

        let run_buf: [u32; 252] = core::array::from_fn(|i| {
            let chunk = buf[i * 4..(i + 1) * 4].try_into().unwrap();
            u32::from_le_bytes(chunk)
        });
        flash_write(run_addr, &run_buf, &flash);

        green_led.set_high();
        delay(500);
        green_led.set_low();
        unsafe {
            bootload();
        }
    }
}
