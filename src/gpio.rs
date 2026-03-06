use crate::register::Reg32;

const RCC_APB2PCENR: Reg32 = Reg32::new(0x4002_1018);
const GPIOC_CFGLR: Reg32 = Reg32::new(0x4001_1000);
const GPIOC_OUTDR: Reg32 = Reg32::new(0x4001_100C);

pub struct GPIOC;

impl GPIOC {
    pub fn enable() {
        // IOPCEN = bit 4
        RCC_APB2PCENR.modify(|r| r | (1 << 4));
    }

    pub fn init_led_pc0() {
        GPIOC_CFGLR.modify(|mut r| {
            // PC0 = general purpose push-pull output, 10MHz
            // MODE=01, CNF=00 => 0b0001
            r &= !(0xF << 0);
            r |= 0x1 << 0;
            r
        });
    }

    pub fn init_i2c_pins() {
        GPIOC_CFGLR.modify(|mut r| {
            // PC1 = AF open-drain, 10MHz
            // MODE=01, CNF=11 => 0b1101
            r &= !(0xF << 4);
            r |= 0xD << 4;

            // PC2 = AF open-drain, 10MHz
            // MODE=01, CNF=11 => 0b1101
            r &= !(0xF << 8);
            r |= 0xD << 8;

            r
        });
    }

    pub fn pc0_high() {
        GPIOC_OUTDR.modify(|r| r | (1 << 0));
    }
}
