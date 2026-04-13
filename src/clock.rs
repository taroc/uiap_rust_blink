use crate::register::Reg32;

// FLASH_ACTLR (0x4002_2000)
// bit0  LATENCY: 0=0WS, 1=1WS (48MHz 動作では 1 推奨)
// bit31..1       : 本実装では未使用
const FLASH_ACTLR: Reg32 = Reg32::new(0x4002_2000);

// RCC_CTLR (0x4002_1000) 主なビット
// bit0   HSION   : 内部HSI有効
// bit1   HSIRDY  : 内部HSI安定フラグ
// bit24  PLLON   : PLL有効
// bit25  PLLRDY  : PLL安定フラグ
// bit31..26,23..2: 本実装では未使用
const RCC_CTLR: Reg32 = Reg32::new(0x4002_1000);

// RCC_CFGR0 (0x4002_1004) 主なビット
// bit1..0   SW      : SYSCLK切替 (00=HSI, 10=PLL)
// bit3..2   SWS     : SYSCLK状態
// bit16     PLLSRC  : PLL入力クロック選択
// bit21..18 PLLMUL  : PLL倍率設定(本実装では 0 クリアのみ)
// bit31..22,17,15..4: 本実装では未使用
const RCC_CFGR0: Reg32 = Reg32::new(0x4002_1004);

pub struct Clocks;
pub struct Clock;

impl Clock {
    pub fn init_48mhz() -> Clocks {
        // 48MHz 動作前に FLASH wait state = 1 を設定
        // bit0 を 1 にする: 0000_0000_0000_0000_0000_0000_0000_0001
        FLASH_ACTLR.modify(|r| (r & !0x1) | 0x1);

        // HSI ON
        // bit0 を 1 にする: 0000_0000_0000_0000_0000_0000_0000_0001
        RCC_CTLR.modify(|r| r | (1 << 0));

        // HSI ready wait
        // bit1 を監視:       0000_0000_0000_0000_0000_0000_0000_0010
        while RCC_CTLR.read() & (1 << 1) == 0 {}

        // CH32V003: PLL source = HSI(24MHz)
        // bit16 を 0 にする: 0000_0000_0000_0001_0000_0000_0000_0000
        RCC_CFGR0.modify(|r| r & !(1 << 16));

        // RCC_CFGR0[21:18] (PLLMUL) を 0 にクリアする。
        // CH32V003 ではこの倍率設定は使わず、PLL は HSI(24MHz) を 2逓倍して 48MHz を生成する。
        // bit[21:18] を 0:    0000_0000_0011_1100_0000_0000_0000_0000
        RCC_CFGR0.modify(|mut r| {
            r &= !(0b1111 << 18);
            r
        });

        // PLL ON
        // bit24 を 1 にする: 0000_0001_0000_0000_0000_0000_0000_0000
        RCC_CTLR.modify(|r| r | (1 << 24));

        // PLL ready wait
        // bit25 を監視:       0000_0010_0000_0000_0000_0000_0000_0000
        while RCC_CTLR.read() & (1 << 25) == 0 {}

        // SYSCLK = PLL
        // SW[1:0] を 10b に設定
        // クリア対象:          0000_0000_0000_0000_0000_0000_0000_0011
        // 設定値(10b):         0000_0000_0000_0000_0000_0000_0000_0010
        RCC_CFGR0.modify(|mut r| {
            r &= !0b11;
            r |= 0b10;
            r
        });

        // switch complete wait
        // SWS[1:0] = (bits[3:2]) が 10b になるまで待つ
        // 抽出マスク:          0000_0000_0000_0000_0000_0000_0000_0011 (>>2 後)
        while ((RCC_CFGR0.read() >> 2) & 0b11) != 0b10 {}

        Clocks
    }
}
