use crate::register::Reg32;

// RCC_APB2PCENR (0x4002_1018) 主なビット
// bit4 IOPCEN: GPIOC クロック有効
// bit5 IOPDEN: GPIOD クロック有効 (seamless.rs で使用)
// bit31..6,3..0: 本実装では未使用
const RCC_APB2PCENR: Reg32 = Reg32::new(0x4002_1018);

// GPIOC_CFGLR (0x4001_1000) 4bit/pin 構成
// pin n の設定は bit[4n+3:4n] を使用
// bit[1:0] MODE, bit[3:2] CNF (nibbleごとに同じ規則)
// 例: PC0=bit[3:0], PC1=bit[7:4], PC2=bit[11:8]
const GPIOC_CFGLR: Reg32 = Reg32::new(0x4001_1000);

// GPIOC_OUTDR (0x4001_100C)
// bit0..bit15: 各 GPIOC ピンの出力データ (1=High, 0=Low)
// 本実装では bit0(PC0) のみ使用
const GPIOC_OUTDR: Reg32 = Reg32::new(0x4001_100C);

pub struct GPIOC;

impl GPIOC {
    pub fn enable() {
        // IOPCEN = bit 4
        // bit4 を 1 にする: 0000_0000_0000_0000_0000_0000_0001_0000
        RCC_APB2PCENR.modify(|r| r | (1 << 4));
    }

    pub fn init_led_pc0() {
        GPIOC_CFGLR.modify(|mut r| {
            // PC0 = general purpose push-pull output, 10MHz
            // MODE=01, CNF=00 => 0b0001
            // 対象 nibble(bit[3:0]) をクリア:
            // 0000_0000_0000_0000_0000_0000_0000_1111
            r &= !(0xF << 0);
            // bit[3:0] に 0001 を設定:
            // 0000_0000_0000_0000_0000_0000_0000_0001
            r |= 0x1 << 0;
            r
        });
    }

    pub fn init_i2c_pins() {
        GPIOC_CFGLR.modify(|mut r| {
            // PC1 = AF open-drain, 10MHz
            // MODE=01, CNF=11 => 0b1101
            // 対象 nibble(bit[7:4]) をクリア:
            // 0000_0000_0000_0000_0000_0000_1111_0000
            r &= !(0xF << 4);
            // bit[7:4] に 1101 を設定:
            // 0000_0000_0000_0000_0000_0000_1101_0000
            r |= 0xD << 4;

            // PC2 = AF open-drain, 10MHz
            // MODE=01, CNF=11 => 0b1101
            // 対象 nibble(bit[11:8]) をクリア:
            // 0000_0000_0000_0000_0000_1111_0000_0000
            r &= !(0xF << 8);
            // bit[11:8] に 1101 を設定:
            // 0000_0000_0000_0000_0000_1101_0000_0000
            r |= 0xD << 8;

            r
        });
    }

    pub fn pc0_high() {
        // bit0 を 1 にする: 0000_0000_0000_0000_0000_0000_0000_0001
        GPIOC_OUTDR.modify(|r| r | (1 << 0));
    }
}
