pub struct Reg32 {
    addr: *mut u32,
}

impl Reg32 {
    pub const fn new(addr: u32) -> Self {
        Self {
            addr: addr as *mut u32,
        }
    }

    pub fn read(&self) -> u32 {
        unsafe { core::ptr::read_volatile(self.addr) }
    }

    pub fn write(&self, value: u32) {
        unsafe { core::ptr::write_volatile(self.addr, value) }
    }

    pub fn modify<F>(&self, f: F)
    where
        F: FnOnce(u32) -> u32,
    {
        let value = self.read();
        self.write(f(value));
    }
}
