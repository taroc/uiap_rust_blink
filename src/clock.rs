use crate::register::Reg32;

const RCC_CTLR: Reg32 = Reg32::new(0x4002_1000);
const RCC_CFGR0: Reg32 = Reg32::new(0x4002_1004);

pub struct Clocks;
pub struct Clock;

impl Clock {
    pub fn init_48mhz() -> Clocks {
        // HSI ON
        RCC_CTLR.modify(|r| r | (1 << 0));

        // HSI ready wait
        while RCC_CTLR.read() & (1 << 1) == 0 {}

        // PLL source = HSI
        RCC_CFGR0.modify(|r| r & !(1 << 16));

        // PLL mul = x6
        RCC_CFGR0.modify(|mut r| {
            r &= !(0b1111 << 18);
            r |= 0b0100 << 18;
            r
        });

        // PLL ON
        RCC_CTLR.modify(|r| r | (1 << 24));

        // PLL ready wait
        while RCC_CTLR.read() & (1 << 25) == 0 {}

        // SYSCLK = PLL
        RCC_CFGR0.modify(|mut r| {
            r &= !0b11;
            r |= 0b10;
            r
        });

        // switch complete wait
        while ((RCC_CFGR0.read() >> 2) & 0b11) != 0b10 {}

        Clocks
    }
}
