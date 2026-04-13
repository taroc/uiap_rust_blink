use crate::register::Reg32;

// ==== FLASH ====
const FLASH_BASE: u32 = 0x4002_2000;
// FLASH_KEYR (0x4002_2004)
// Flash制御アンロックキー書き込み用
const FLASH_KEYR: Reg32 = Reg32::new(FLASH_BASE + 0x04);
// FLASH_STATR (0x4002_200C)
// bit14 FLASH_BOOT_FLAG: UIAP ブートフラグ
const FLASH_STATR: Reg32 = Reg32::new(FLASH_BASE + 0x0C);
// FLASH_CTLR (0x4002_2010)
// bit7 LOCK: Flash制御ロック
const FLASH_CTLR: Reg32 = Reg32::new(FLASH_BASE + 0x10);
// FLASH_BOOT_MODEKEYR (0x4002_2028)
// ブートモード制御アンロックキー書き込み用
const FLASH_BOOT_MODEKEYR: Reg32 = Reg32::new(FLASH_BASE + 0x28);

const FLASH_KEY1: u32 = 0x4567_0123;
const FLASH_KEY2: u32 = 0xCDEF_89AB;

// FLASH_STATR bit14
// 0000_0000_0000_0000_0100_0000_0000_0000
const FLASH_BOOT_FLAG: u32 = 1 << 14;
// FLASH_CTLR bit7
// 0000_0000_0000_0000_0000_0000_1000_0000
const FLASH_CTLR_LOCK: u32 = 1 << 7;

// ==== RCC / GPIOD ====
// ch32fun の funPinMode(PD4, GPIO_CFGLR_OUT_10Mhz_PP) 相当を自前でやる
const RCC_APB2PCENR: Reg32 = Reg32::new(0x4002_1018);
// GPIOD_CFGLR (0x4001_1400) 4bit/pin 構成
// pin n は bit[4n+3:4n] (MODE/CNF)
const GPIOD_CFGLR: Reg32 = Reg32::new(0x4001_1400);

// ==== PFIC / NVIC ====
// core_riscv.h の NVIC_SystemReset():
// NVIC->CFGR = NVIC_KEY3 | (1<<7)
// PFIC_CFGR (0xE000_E048)
// bit31..16 KEYCODE, bit7 SYSRESET
const PFIC_CFGR: Reg32 = Reg32::new(0xE000_E048);
const NVIC_KEY3: u32 = 0xBEEF_0000;
// PFIC_CFGR bit7
// 0000_0000_0000_0000_0000_0000_1000_0000
const NVIC_SYSRESET: u32 = 1 << 7;

fn nvic_system_reset() -> ! {
    PFIC_CFGR.write(NVIC_KEY3 | NVIC_SYSRESET);
    loop {
        core::hint::spin_loop();
    }
}

fn init_pd4_output_pp_10mhz() {
    // IOPDEN = bit 5
    // 0000_0000_0000_0000_0000_0000_0010_0000
    RCC_APB2PCENR.modify(|r| r | (1 << 5));

    // PD4 -> CFGLR bits [19:16]
    // GPIO_CFGLR_OUT_10Mhz_PP 相当 = 0b0001
    GPIOD_CFGLR.modify(|mut r| {
        // bit[19:16] をクリア:
        // 0000_0000_0000_1111_0000_0000_0000_0000
        r &= !(0xF << 16);
        // bit[19:16] に 0001 を設定:
        // 0000_0000_0000_0001_0000_0000_0000_0000
        r |= 0x1 << 16;
        r
    });
}

pub fn init_v14() {
    // UIAP/ch32fun 例:
    // if (FLASH->STATR & (1<<14)) NVIC_SystemReset();
    if (FLASH_STATR.read() & FLASH_BOOT_FLAG) != 0 {
        nvic_system_reset();
    }

    // UIAP/ch32fun 例:
    // FLASH->KEYR = FLASH_KEY1;
    // FLASH->KEYR = FLASH_KEY2;
    FLASH_KEYR.write(FLASH_KEY1);
    FLASH_KEYR.write(FLASH_KEY2);

    // UIAP/ch32fun 例:
    // FLASH->BOOT_MODEKEYR = FLASH_KEY1;
    // FLASH->BOOT_MODEKEYR = FLASH_KEY2;
    FLASH_BOOT_MODEKEYR.write(FLASH_KEY1);
    FLASH_BOOT_MODEKEYR.write(FLASH_KEY2);

    // UIAP/ch32fun 例:
    // FLASH->STATR |= (1<<14);
    FLASH_STATR.modify(|r| r | FLASH_BOOT_FLAG);

    // UIAP/ch32fun 例:
    // FLASH->CTLR = CR_LOCK_Set;
    FLASH_CTLR.write(FLASH_CTLR_LOCK);

    // UIAP/ch32fun 例:
    // funPinMode(PD4, GPIO_CFGLR_OUT_10Mhz_PP);
    init_pd4_output_pp_10mhz();
}
