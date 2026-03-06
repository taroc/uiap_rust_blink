use crate::gpio::GPIOC;
use crate::register::Reg32;

const RCC_APB1PCENR: Reg32 = Reg32::new(0x4002_101C);

const I2C_CTLR1: Reg32 = Reg32::new(0x4000_5400);
const I2C_CTLR2: Reg32 = Reg32::new(0x4000_5404);
const I2C_OADDR1: Reg32 = Reg32::new(0x4000_5408);
const I2C_OADDR2: Reg32 = Reg32::new(0x4000_540C);
const I2C_DATAR: Reg32 = Reg32::new(0x4000_5410);
const I2C_STAR1: Reg32 = Reg32::new(0x4000_5414);
const I2C_STAR2: Reg32 = Reg32::new(0x4000_5418);
const I2C_CKCFGR: Reg32 = Reg32::new(0x4000_541C);
const I2C_RTR: Reg32 = Reg32::new(0x4000_5420);

// CTLR1 bits
const PE: u32 = 1 << 0;
const START: u32 = 1 << 8;
const STOP: u32 = 1 << 9;
const SWRST: u32 = 1 << 15;

// STAR1 bits
const SB: u32 = 1 << 0;
const ADDR: u32 = 1 << 1;
const BTF: u32 = 1 << 2;
const TXE: u32 = 1 << 7;
const AF: u32 = 1 << 10;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum I2cError {
    AckFailure,
    Timeout,
}

pub struct I2c1;

impl I2c1 {
    pub fn init() {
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
