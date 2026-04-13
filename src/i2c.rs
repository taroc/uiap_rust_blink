use crate::gpio::GPIOC;
use crate::register::Reg32;

// RCC_APB1PCENR (0x4002_101C) 主なビット
// bit21 I2C1EN: I2C1 クロック有効
// bit31..22,20..0: 本実装では未使用
const RCC_APB1PCENR: Reg32 = Reg32::new(0x4002_101C);

// I2C_CTLR1 (0x4000_5400)
// bit0  PE    : I2C有効
// bit8  START : START生成
// bit9  STOP  : STOP生成
// bit15 SWRST : ソフトリセット
// bit31..16,14..10,7..1: 本実装では未使用
const I2C_CTLR1: Reg32 = Reg32::new(0x4000_5400);

// I2C_CTLR2 (0x4000_5404)
// bit5..0 FREQ: APBクロック周波数(MHz)設定
// bit31..6: 本実装では未使用
const I2C_CTLR2: Reg32 = Reg32::new(0x4000_5404);

// I2C_OADDR1 (0x4000_5408)
// bit7..1 ADD7 : own address(7bit)
// bit14..8 ADD10: own address(10bit)
// bit15 ADDMODE: 7bit/10bit モード
// 本実装では own address を使わないので 0 を設定
const I2C_OADDR1: Reg32 = Reg32::new(0x4000_5408);

// I2C_OADDR2 (0x4000_540C)
// bit7..1 ENDUAL/ADD2: dual-address関連
// 本実装では 0 固定
const I2C_OADDR2: Reg32 = Reg32::new(0x4000_540C);

// I2C_DATAR (0x4000_5410)
// bit7..0 DR: 送受信データ
const I2C_DATAR: Reg32 = Reg32::new(0x4000_5410);

// I2C_STAR1 (0x4000_5414)
// bit0  SB   : START送信完了
// bit1  ADDR : アドレス送信完了
// bit2  BTF  : Byte transfer finished
// bit7  TXE  : 送信データレジスタ空
// bit10 AF   : Acknowledge failure
// bit31..11,9..8,6..3: 本実装では未使用
const I2C_STAR1: Reg32 = Reg32::new(0x4000_5414);

// I2C_STAR2 (0x4000_5418)
// ADDR クリア手順で read するために使用
// (STAR1 読み + STAR2 読みで ADDR フラグクリア)
const I2C_STAR2: Reg32 = Reg32::new(0x4000_5418);

// I2C_CKCFGR (0x4000_541C)
// bit11..0 CCR  : クロック制御値
// bit14 DUTY    : Fast mode duty
// bit15 F/S     : Standard/Fast mode
// 本実装では Standard mode 用に CCR=240 を設定
const I2C_CKCFGR: Reg32 = Reg32::new(0x4000_541C);

// I2C_RTR (0x4000_5420)
// bit5..0 TRISE: 最大立上り時間設定
const I2C_RTR: Reg32 = Reg32::new(0x4000_5420);

// CTLR1 bits
// PE    = bit0  : 0000_0000_0000_0000_0000_0000_0000_0001
const PE: u32 = 1 << 0;
// START = bit8  : 0000_0000_0000_0000_0000_0001_0000_0000
const START: u32 = 1 << 8;
// STOP  = bit9  : 0000_0000_0000_0000_0000_0010_0000_0000
const STOP: u32 = 1 << 9;
// SWRST = bit15 : 0000_0000_0000_0000_1000_0000_0000_0000
const SWRST: u32 = 1 << 15;

// STAR1 bits
// SB   = bit0  : 0000_0000_0000_0000_0000_0000_0000_0001
const SB: u32 = 1 << 0;
// ADDR = bit1  : 0000_0000_0000_0000_0000_0000_0000_0010
const ADDR: u32 = 1 << 1;
// BTF  = bit2  : 0000_0000_0000_0000_0000_0000_0000_0100
const BTF: u32 = 1 << 2;
// TXE  = bit7  : 0000_0000_0000_0000_0000_0000_1000_0000
const TXE: u32 = 1 << 7;
// AF   = bit10 : 0000_0000_0000_0000_0000_0100_0000_0000
const AF: u32 = 1 << 10;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum I2cError {
    AckFailure,
    Timeout,
}

pub struct I2c1;

impl I2c1 {
    pub fn init() {
        // APB1 I2C1 clock enable (bit21)
        // 0000_0000_0010_0000_0000_0000_0000_0000
        RCC_APB1PCENR.modify(|r| r | (1 << 21));

        GPIOC::enable();
        GPIOC::init_i2c_pins();

        // software reset
        I2C_CTLR1.write(SWRST);
        I2C_CTLR1.write(0);

        // PCLK1 = 48 MHz
        I2C_CTLR2.write(48);

        // own address unused
        I2C_OADDR1.write(0);
        I2C_OADDR2.write(0);

        // standard mode 100kHz
        I2C_CKCFGR.write(240);

        // TRISE = 49
        I2C_RTR.write(49);

        // peripheral enable
        I2C_CTLR1.write(PE);
    }

    fn clear_addr() {
        let _ = I2C_STAR1.read();
        let _ = I2C_STAR2.read();
    }

    fn clear_af() {
        // AF(bit10) を 0 にクリア
        // 0000_0000_0000_0000_0000_0100_0000_0000
        I2C_STAR1.modify(|r| r & !AF);
    }

    pub fn start() -> Result<(), I2cError> {
        I2C_CTLR1.modify(|r| r | START);

        let mut timeout = 100_000;
        while (I2C_STAR1.read() & SB) == 0 {
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Timeout);
            }
        }

        Ok(())
    }

    pub fn stop() {
        I2C_CTLR1.modify(|r| r | STOP);
    }

    pub fn send_addr_write(addr7: u8) -> Result<(), I2cError> {
        // 7-bit address -> write address byte
        // (addr7 << 1) で LSB(R/W) を 0(write) にした 8bit アドレスを作る
        I2C_DATAR.write((addr7 << 1) as u32);

        let mut timeout = 100_000;
        loop {
            let sr1 = I2C_STAR1.read();

            if (sr1 & ADDR) != 0 {
                Self::clear_addr();
                return Ok(());
            }

            if (sr1 & AF) != 0 {
                Self::clear_af();
                Self::stop();
                return Err(I2cError::AckFailure);
            }

            timeout -= 1;
            if timeout == 0 {
                Self::stop();
                return Err(I2cError::Timeout);
            }
        }
    }

    pub fn write_byte(byte: u8) -> Result<(), I2cError> {
        let mut timeout = 100_000;
        while (I2C_STAR1.read() & TXE) == 0 {
            if (I2C_STAR1.read() & AF) != 0 {
                Self::clear_af();
                Self::stop();
                return Err(I2cError::AckFailure);
            }

            timeout -= 1;
            if timeout == 0 {
                Self::stop();
                return Err(I2cError::Timeout);
            }
        }

        I2C_DATAR.write(byte as u32);
        Ok(())
    }

    pub fn write_bytes(addr7: u8, bytes: &[u8]) -> Result<(), I2cError> {
        Self::start()?;
        Self::send_addr_write(addr7)?;

        for &b in bytes {
            Self::write_byte(b)?;
        }

        // 最後は TXE を軽く待つだけ
        let mut timeout = 100_000;
        while (I2C_STAR1.read() & TXE) == 0 {
            if (I2C_STAR1.read() & AF) != 0 {
                Self::clear_af();
                Self::stop();
                return Err(I2cError::AckFailure);
            }

            timeout -= 1;
            if timeout == 0 {
                Self::stop();
                return Err(I2cError::Timeout);
            }
        }

        Self::stop();
        Ok(())
    }

    pub fn wait_btf() -> Result<(), I2cError> {
        let mut timeout = 100_000;

        while (I2C_STAR1.read() & BTF) == 0 {
            if (I2C_STAR1.read() & AF) != 0 {
                Self::clear_af();
                Self::stop();
                return Err(I2cError::AckFailure);
            }

            timeout -= 1;
            if timeout == 0 {
                Self::stop();
                return Err(I2cError::Timeout);
            }
        }

        Ok(())
    }
}
