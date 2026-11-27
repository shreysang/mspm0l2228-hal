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
use mspm0l2228_hal::dma;
use mspm0l2228_hal::flash::Flash;
use mspm0l2228_hal::mpu::mpu_config::{
    AccessPermission, CachePolicy, MemoryAttributes, Region, Size, Subregions,
};
use mspm0l2228_hal::mpu::{ArrayVec, Mpu};
use mspm0l2228_hal::pac::CorePeripherals;
use mspm0l2228_hal::pac::{self, Peripherals};
use mspm0l2228_hal::uart::{Uart0, UartRead};

#[inline(always)]
fn delay(millis: u32) {
    // 75449 -> .98126864
    for _ in 0..(millis * 76889 / 1000) {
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
                base_addr: 0x0003_C000,
                size: Size::S16K,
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

        // core::arch::asm!(
        //     "msr psp, {sp}",
        //     "msr control, {ctl}",     // 3 = SPSEL | nPRIV
        //     "isb",
        //     "bx {entry}",
        //     sp = in(reg) initial_sp,
        //     ctl = in(reg) 3u32,
        //     entry = in(reg) reset_vector,
        //     options(noreturn),
        // );
        core::arch::asm!(
            "svc 0",
            in("r0") 0x2020_4000,     // 0x2020_4000, chosen by you, not read from the image
            in("r1") 0x0003_c0c1,           // validated entry address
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
    let sp = unsafe { core::ptr::read_volatile(0x3c000 as *const u32) };
    let rv = unsafe { core::ptr::read_volatile((0x3c000 + 4) as *const u32) };
    (0x2020_0000..=0x2020_4000).contains(&sp)
        && rv & 1 == 1
        && (0x3c000..0x40000).contains(&(rv & !1))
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

    if !button_held(&btn) && app_is_valid() {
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
        let stage_addr: u32 = 0x10000;
        let run_addr: u32 = 0x3c000;

        let size = read_u32(&uart);
        if size % 8 != 0 {
            red_led.set_high();
            panic!();
        }

        if size > 1024 {
            red_led.set_high();
            panic!();
        }

        let uid = read_u32(&uart);
        let vnum = read_u32(&uart);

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

        //c checking happens TODO

        let slot = uid;
        if slot == 0 || slot > 8 {
            red_led.set_high();
            panic!();
        }

        let mut buf: [u8; 16] = [0; 16];
        flash.simple_read(0x10000 + slot * 0x3000, &mut buf);

        if buf[0] != 0xff {
            let stored_vnum = buf[12] as u32
                + ((buf[13] as u32) << 8)
                + ((buf[14] as u32) << 16)
                + ((buf[15] as u32) << 24);
            if stored_vnum >= vnum {
                red_led.set_high();
                panic!();
            }
        }

        let mut buf: [u8; 1024] = [0; 1024];
        flash.simple_read(stage_addr, &mut buf);

        let run_buf: [u32; 256] = core::array::from_fn(|i| {
            let chunk = buf[i * 4..(i + 1) * 4].try_into().unwrap();
            u32::from_le_bytes(chunk)
        });

        let head_buf: [u32; 4] = [0, 0, uid, vnum];
        flash_write(0x10000 + slot * 0x3000, &head_buf, &flash);
        flash_write(run_addr, &run_buf, &flash);
        if flash
            .simple_write(&(0x10000 + 16 + slot * 0x3000), &run_buf)
            .is_err()
        {
            red_led.set_high();
            panic!();
        }

        green_led.set_high();
        delay(500);
        green_led.set_low();
        unsafe {
            bootload();
        }
    } else {
        let run_addr: u32 = 0x3c000;
        let slot: u8 = uart.read_byte_blocking();
        if slot > 8 || slot == 0 {
            red_led.set_high();
            panic!();
        }

        let mut slot_buf: [u8; 16] = [0; 16];
        flash.simple_read(0x10000 + slot as u32 * 0x3000, &mut slot_buf);
        if slot_buf[0] == 0xff {
            red_led.set_high();
            panic!();
        }

        let mut buf: [u8; 1024] = [0; 1024];
        flash.simple_read(0x10000 + 16 + slot as u32 * 0x3000, &mut buf);

        let run_buf: [u32; 256] = core::array::from_fn(|i| {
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
