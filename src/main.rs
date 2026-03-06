#![no_std]
#![no_main]

use core::panic::PanicInfo;
use qingke_rt::entry;

mod clock;
mod gpio;
mod i2c;
mod register;
mod ssd1306;

use clock::Clock;
use gpio::GPIOC;
use i2c::I2c1;
use ssd1306::SSD1306;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn led_on() {
    GPIOC::pc0_high();
}

#[entry]
fn main() -> ! {
    let _clocks = Clock::init_48mhz();

    GPIOC::enable();
    GPIOC::init_led_pc0();

    I2c1::init();

    if SSD1306::init_128x64().is_err() {
        led_on();
    }

    SSD1306::clear().ok();
    SSD1306::test_pattern().ok();

    loop {
        core::hint::spin_loop();
    }
}
