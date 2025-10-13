pub struct Bus {
    ram: [u8; 0x800], // 2KB RAM
    // mapper: Box<dyn Mapper>,
    memory: [u8; 0x10000], // FIXME: only for tests. shuld be removed
}
// pub trait Mapper {
//     fn write(&mut self, address: u16, data: u8);
//     fn read(&self, address: u16) -> u8;
// }

impl Default for Bus {
    fn default() -> Self {
        Self {
            ram: [0; 0x800],
            // mapper: Box::new(NROM {}),
            memory: [0; 0x10000],
        }
    }
}

// MEMORY RANGES
const RAM_START: u16 = 0x0000;
const RAM_END: u16 = 0x1FFF;
const PPU_START: u16 = 0x2000;
const PPU_END: u16 = 0x3FFF;
const CARTRIDGE_RAM_START: u16 = 0x6000;
const CARTRIDGE_RAM_END: u16 = 0x7FFF;
const CARTRIDGE_ROM_START: u16 = 0x8000;
const CARTRIDGE_ROM_END: u16 = 0xFFFF;

impl Bus {
    pub fn read(&self, address: u16) -> u8 {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize],
            _ => {
                // TODO: this should throw an error
                self.memory[(address) as usize]
            }
        }
    }

    pub fn write(&mut self, address: u16, data: u8) {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize] = data,
            // CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
            // Writing to ROM is usually not allowed, but some mappers use it
            // self.mapper.write(address, data);
            // }
            _ => {
                // TODO: this should throw an error
                self.memory[(address) as usize] = data
            }
        }
    }
}
