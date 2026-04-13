#![no_std]
#![no_main]

use core::panic::PanicInfo;
use qingke_rt::entry;

mod clock;
mod gpio;
mod i2c;
mod register;
mod seamless;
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
    seamless::init_v14();
    GPIOC::enable();
    GPIOC::init_led_pc0();

    I2c1::init();

    let mut oled = SSD1306::new();

    oled.init().ok();
    oled.clear_buf();

    for x in 0..128 {
        for y in 0..64 {
            if (x / 8) % 5 == 0 {
                oled.draw_pixel(x, y, true);
            }
        }
    }

    oled.flush().ok();
    oled.display_on().ok();

    led_on();

    loop {
        core::hint::spin_loop();
    }
}
