use crate::i2c::{I2c1, I2cError};

const SSD1306_ADDR: u8 = 0x3C;

pub struct SSD1306;

impl SSD1306 {
    pub fn cmd1(cmd: u8) -> Result<(), I2cError> {
        I2c1::write_bytes(SSD1306_ADDR, &[0x00, cmd])
    }

    pub fn cmd2(a: u8, b: u8) -> Result<(), I2cError> {
        I2c1::write_bytes(SSD1306_ADDR, &[0x00, a, b])
    }

    pub fn init_128x64() -> Result<(), I2cError> {
        Self::cmd1(0xAE)?; // display off
        Self::cmd2(0xD5, 0x80)?; // clock divide
        Self::cmd2(0xA8, 0x3F)?; // multiplex 1/64
        Self::cmd2(0xD3, 0x00)?; // offset
        Self::cmd1(0x40)?; // start line
        Self::cmd2(0x8D, 0x14)?; // charge pump
        Self::cmd2(0x20, 0x00)?; // horizontal addressing
        Self::cmd1(0xA1)?; // segment remap
        Self::cmd1(0xC8)?; // com scan direction
        Self::cmd2(0xDA, 0x12)?; // com pins
        Self::cmd2(0x81, 0xCF)?; // contrast
        Self::cmd2(0xD9, 0xF1)?; // precharge
        Self::cmd2(0xDB, 0x40)?; // vcom detect
        Self::cmd1(0xA4)?; // resume display
        Self::cmd1(0xA6)?; // normal display
        Self::cmd1(0x2E)?; // scroll off
        Self::cmd1(0xAF)?; // display on
        Ok(())
    }

    pub fn set_page_col(page: u8, col: u8) -> Result<(), I2cError> {
        Self::cmd1(0xB0 | page)?;
        Self::cmd1(0x00 | (col & 0x0F))?;
        Self::cmd1(0x10 | (col >> 4))?;
        Ok(())
    }

    pub fn write_data(data: &[u8]) -> Result<(), I2cError> {
        I2c1::start()?;
        I2c1::send_addr_write(SSD1306_ADDR)?;

        I2c1::write_byte(0x40)?;

        for &b in data {
            I2c1::write_byte(b)?;
        }

        I2c1::wait_btf()?;
        I2c1::stop();
        Ok(())
    }

    pub fn clear() -> Result<(), I2cError> {
        let zeros = [0u8; 128];

        for page in 0..8 {
            Self::set_page_col(page, 0)?;
            Self::write_data(&zeros)?;
        }

        Ok(())
    }

    pub fn test_pattern() -> Result<(), I2cError> {
        let mut buf = [0u8; 128];

        for i in 0..128 {
            buf[i] = if i % 2 == 0 { 0xFF } else { 0x00 };
        }

        for page in 0..8 {
            Self::set_page_col(page, 0)?;
            Self::write_data(&buf)?;
        }

        Ok(())
    }
}
