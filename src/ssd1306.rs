use crate::i2c::{I2c1, I2cError};

const SSD1306_ADDR: u8 = 0x3C;
const WIDTH: usize = 128;
const HEIGHT: usize = 64;
const BUF_SIZE: usize = WIDTH * HEIGHT / 8;

pub struct SSD1306 {
    buf: [u8; BUF_SIZE],
}

impl SSD1306 {
    pub const fn new() -> Self {
        Self { buf: [0; BUF_SIZE] }
    }

    pub fn cmd1(&self, cmd: u8) -> Result<(), I2cError> {
        I2c1::write_bytes(SSD1306_ADDR, &[0x00, cmd])
    }

    pub fn cmd2(&self, a: u8, b: u8) -> Result<(), I2cError> {
        I2c1::write_bytes(SSD1306_ADDR, &[0x00, a, b])
    }

    pub fn cmd3(&self, a: u8, b: u8, c: u8) -> Result<(), I2cError> {
        I2c1::write_bytes(SSD1306_ADDR, &[0x00, a, b, c])
    }

    pub fn init(&self) -> Result<(), I2cError> {
        self.cmd1(0xAE)?;
        self.cmd2(0xD5, 0x80)?;
        self.cmd2(0xA8, 0x3F)?;
        self.cmd2(0xD3, 0x00)?;
        self.cmd1(0x40)?;
        self.cmd2(0x8D, 0x14)?;
        self.cmd2(0x20, 0x00)?; // horizontal addressing mode
        self.cmd1(0xA1)?;
        self.cmd1(0xC8)?;
        self.cmd2(0xDA, 0x12)?;
        self.cmd2(0x81, 0xCF)?;
        self.cmd2(0xD9, 0xF1)?;
        self.cmd2(0xDB, 0x40)?;
        self.cmd1(0xA4)?;
        self.cmd1(0xA6)?;
        self.cmd1(0x2E)?;
        Ok(())
    }

    pub fn display_on(&self) -> Result<(), I2cError> {
        self.cmd1(0xAF)
    }

    pub fn clear_buf(&mut self) {
        for b in &mut self.buf {
            *b = 0;
        }
    }

    pub fn draw_pixel(&mut self, x: usize, y: usize, on: bool) {
        if x >= WIDTH || y >= HEIGHT {
            return;
        }

        let index = x + (y / 8) * WIDTH;
        // y の下位3bitを使ってページ内のビット位置を作る
        // 1 << (y & 7) なので、mask は次のどれか:
        // 0000_0001 / 0000_0010 / 0000_0100 / 0000_1000 /
        // 0001_0000 / 0010_0000 / 0100_0000 / 1000_0000
        let mask = 1 << (y & 7);

        if on {
            self.buf[index] |= mask;
        } else {
            self.buf[index] &= !mask;
        }
    }

    pub fn flush(&self) -> Result<(), I2cError> {
        self.cmd3(0x21, 0x00, 0x7F)?; // column 0..127
        self.cmd3(0x22, 0x00, 0x07)?; // page 0..7

        I2c1::start()?;
        I2c1::send_addr_write(SSD1306_ADDR)?;
        I2c1::write_byte(0x40)?;

        for &b in &self.buf {
            I2c1::write_byte(b)?;
        }

        I2c1::wait_btf()?;
        I2c1::stop();
        Ok(())
    }
}
