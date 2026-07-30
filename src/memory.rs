pub struct Memory {
    cells: [u64; 256],
}

impl Memory {
    pub fn new() -> Self {
        Self { cells: [0; 256] }
    }

    pub fn load(&self, addr: usize) -> u64 {
        self.cells[addr]
    }

    pub fn store(&mut self, addr: usize, value: u64) {
        self.cells[addr] = value;
    }

    pub fn snapshot(&self) -> [u64; 256] {
        self.cells
    }
}
