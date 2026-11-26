#![no_std]
#![no_main]

use mspm0l2228_hal::gpio::PinMode;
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
        core::ptr::write_volatile(0xE000_ED08 as *mut u32, 0x10000);
        cortex_m::asm::dsb();
        cortex_m::asm::isb();
        cortex_m::asm::bootload(0x10000 as *const u32)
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
    let sp = unsafe { core::ptr::read_volatile(0x10000 as *const u32) };
    let rv = unsafe { core::ptr::read_volatile((0x10000 + 4) as *const u32) };
    (0x2020_0000..=0x2020_8000).contains(&sp)
        && rv & 1 == 1
        && (0x10000..0x13000).contains(&(rv & !1))
}

#[entry]
fn main() -> ! {
    let p = pac::Peripherals::take().unwrap();
    let dmav = dma::Dma::new(p.dma);
    let chans = dmav.chans();
    let uart = mspm0l2228_hal::uart::Uart0::new(p.uart0, &p.iomux, 115200, chans.chan2);
    let gpiob = mspm0l2228_hal::gpio::gpiob::new(p.gpiob);
    let gpiob_pins = gpiob.pins();
    let btn = gpiob_pins.pin8.into_input_pullup();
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
    let metadata_start: u32 = 0xffc0;

    if a == 0xde && b == 0xad && c == 0xc0 && d == 0xde {
        let stage_addr: u32 = 0x37000;
        let run_addr: u32 = 0x10000;

        let size = read_u32(&uart);
        if size % 8 != 0 {
            red_led.set_high();
            panic!();
        }

        red_led.set_low();
        green_led.set_low();

        if flash.simple_erase_page(&stage_addr).is_err() {
            red_led.set_high();
            panic!();
        }

        for i in 0..(size / 8) {
            let array = [read_u32(&uart), read_u32(&uart)];
            if flash.simple_write(&(stage_addr + 8 * i), &array).is_err() {
                red_led.set_high();
                panic!();
            }
        }

        //c checking happens TODO

        let mut slot: u32 = 1;
        let mut slot_buf: [u8; 16] = [0; 16];
        for i in 1..=8 {
            flash.simple_read(0x10000 + i * 0x3000, &mut slot_buf);
            if slot_buf[0] == 0xff {
                slot = i;
                break;
            }
        }

        let mut buf: [u8; 1008] = [0; 1008];
        flash.simple_read(stage_addr, &mut buf);

        let run_buf: [u32; 252] = core::array::from_fn(|i| {
            let chunk = buf[i * 4..(i + 1) * 4].try_into().unwrap();
            u32::from_le_bytes(chunk)
        });

        if flash.simple_erase_page(&(0x10000 + slot * 0x3000)).is_err() {
            red_led.set_high();
            panic!();
        }

        let zbuf: [u32; 4] = [0; 4];

        if flash
            .simple_write(&(0x10000 + slot * 0x3000), &zbuf)
            .is_err()
        {
            red_led.set_high();
            panic!();
        }

        if flash
            .simple_write(&(0x10000 + 16 + slot * 0x3000), &run_buf)
            .is_err()
        {
            red_led.set_high();
            panic!();
        }

        if flash.simple_erase_page(&run_addr).is_err() {
            red_led.set_high();
            panic!();
        }

        if flash.simple_write(&run_addr, &run_buf).is_err() {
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
        let run_addr: u32 = 0x10000;
        let slot: u8 = uart.read_byte_blocking();
        if slot > 8 || slot == 0 {
            panic!();
        }

        let mut slot_buf: [u8; 16] = [0; 16];
        flash.simple_read(0x10000 + slot as u32 * 0x3000, &mut slot_buf);
        if slot_buf[0] == 0xff {
            panic!();
        }

        let mut buf: [u8; 1008] = [0; 1008];
        flash.simple_read(0x10000 + 16 + slot as u32 * 0x3000, &mut buf);

        let run_buf: [u32; 252] = core::array::from_fn(|i| {
            let chunk = buf[i * 4..(i + 1) * 4].try_into().unwrap();
            u32::from_le_bytes(chunk)
        });

        if flash.simple_erase_page(&run_addr).is_err() {
            red_led.set_high();
            panic!();
        }

        if flash.simple_write(&run_addr, &run_buf).is_err() {
            red_led.set_high();
            panic!();
        }

        green_led.set_high();
        delay(500);
        green_led.set_low();
        unsafe {
            bootload();
        }
    }
}
