use tudelft_nes_ppu::{Cpu, Ppu, PpuRegister};
use crate::mapper::Mapper;

pub struct Bus {

}

// MEMORY RANGES
const RAM_START: u16 = 0x0000;
const RAM_END: u16 = 0x1FFF;
const PPU_START: u16 = 0x2000;
const PPU_END: u16 = 0x3FFF;
const OAM_DMA: u16 = 0x4014;
const CARTRIDGE_RAM_START: u16 = 0x6000;
const CARTRIDGE_RAM_END: u16 = 0x7FFF;
const CARTRIDGE_ROM_START: u16 = 0x8000;
const CARTRIDGE_ROM_END: u16 = 0xFFFF;

impl Bus {
    pub fn new(mapper: Box<dyn Mapper>) -> Self {
        Bus {
            ram: [0; 0x800],
            memory: [0; 0x10000],
            mapper,
        }
    }

    pub fn read(&mut self, ppu: &mut Ppu, cpu: &impl Cpu, address: u16) -> u8 {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize],
            PPU_START..=PPU_END => {
                let code = address % PPU_START;
                match code {
                    0x2 => ppu.read_ppu_register(PpuRegister::Status, cpu),
                    0x4 => ppu.read_ppu_register(PpuRegister::OamData, cpu),
                    0x7 => ppu.read_ppu_register(PpuRegister::Data, cpu),
                    _ => {
                        self.memory[(address) as usize]
                    }
                }
            },
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
                // Writing to ROM is usually not allowed, but some mappers use it
                self.mapper.cpu_read(address).unwrap()
            },

            _ => {
                // TODO: this should throw an error
                self.memory[(address) as usize]
            }
        }
    }

    pub fn write(&mut self, ppu: &mut Ppu, address: u16, data: u8) {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize] = data,
            PPU_START..=PPU_END => {
                let code = address % PPU_START;
                match code {
                    0x0 => ppu.write_ppu_register(PpuRegister::Controller, data),
                    0x1 => ppu.write_ppu_register(PpuRegister::Mask, data),
                    0x3 => ppu.write_ppu_register(PpuRegister::OamAddress, data),
                    0x4 => ppu.write_ppu_register(PpuRegister::OamData, data),
                    0x5 => ppu.write_ppu_register(PpuRegister::Scroll, data),
                    0x6 => ppu.write_ppu_register(PpuRegister::Address, data),
                    0x7 => ppu.write_ppu_register(PpuRegister::Data, data),
                    _ => {}
                }
            },
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
                // Writing to ROM is usually not allowed, but some mappers use it
                self.mapper.cpu_write(address, data).unwrap()
            },
            _ => {}
        }

        // TODO: this should throw an error
        self.memory[(address) as usize] = data
    }
}
