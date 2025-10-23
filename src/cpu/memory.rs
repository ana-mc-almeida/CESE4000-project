use std::cell::RefCell;

use tudelft_nes_ppu::{Cpu, Ppu, PpuRegister};
use crate::mapper::Mapper;
use crate::MyCpu;
// pub struct Bus {
//     ram: [u8; 0x800],
//     memory: [u8; 0x10000], // Remove
//     pub mapper: Box<dyn Mapper>,

// }

// MEMORY RANGES
const RAM_START: u16 = 0x0000;
const RAM_END: u16 = 0x1FFF;
const PPU_START: u16 = 0x2000;
const PPU_END: u16 = 0x3FFF;
const APU_IO_START: u16 = 0x4000;
const APU_IO_END: u16 = 0x4017;
const OAM_DMA: u16 = 0x4014;
const CARTRIDGE_RAM_START: u16 = 0x6000;
const CARTRIDGE_RAM_END: u16 = 0x7FFF;
const CARTRIDGE_ROM_START: u16 = 0x8000;
const CARTRIDGE_ROM_END: u16 = 0xFFFF;

// pub trait Memory {
//     fn read_mem(&self, addr: u16) -> u8;
//     fn read_mem_ppu(&self, ppu: &mut Ppu, addr: u16) -> u8;
//     fn write_mem(&mut self, _address: u16, _value: u8);
//     fn write_mem_ppu(&mut self,ppu: &mut Ppu, _addr: u16, _value: u8);
// }
impl MyCpu {
    // pub fn new(mapper: Box<dyn Mapper>) -> Self {
    //     Bus {
    //         ram: [0; 0x800],
    //         memory: [0; 0x10000],
    //         mapper: mapper,
    //     }
    // }

    // pub fn read_mem(&self, address: u16) -> u8 {
    //     match address {
    //         RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize],
    //         PPU_START..=PPU_END => {
    //             panic!("Read from PPU address {:04X} not supported here", address);
    //         },
    //         OAM_DMA => {
    //             panic!("Read from OAM DMA address {:04X} not supported here", address);
    //         },
    //         APU_IO_START..=APU_IO_END => {
    //             panic!("Read from APU I/O address {:04X} not supported here", address);
    //         },
    //         CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
    //             self.mapper.cpu_read(address).unwrap()
    //         },
    //         _ => {
    //             // TODO: this should throw an error
    //             println!("Read from unhandled address: {:04X}", address);
    //             todo!()
    //         }
    //     }
    // }
    pub fn read_stack(&mut self, address: u16) -> u8 {
        self.ram[(address & 0x7FF) as usize]
    }

    pub fn write_stack(&mut self, address: u16, value:u8)
    {
        self.ram[(address & 0x7FF) as usize] = value;
    }
    pub fn read_mem(&mut self, ppu: &mut Ppu, address: u16) -> u8 {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize],
            PPU_START..=PPU_END => {
                let code = (address - PPU_START) % 8;
                match code {
                    2 => ppu.read_ppu_register(PpuRegister::Status, &*self),
                    4 => ppu.read_ppu_register(PpuRegister::OamData, &*self),
                    7 => ppu.read_ppu_register(PpuRegister::Data, &*self),
                    _ => 0,
                }
            },
            OAM_DMA => {
                self.memory[address as usize]
            },
            APU_IO_START..=APU_IO_END => {
                0
            },
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
                self.mapper.cpu_read(address).unwrap()
            },

            _ => {
                // TODO: this should throw an error
                println!("PPU Read from unhandled address: {:04X}", address);
                todo!()
            }
        }
    }
    pub fn read_mem_wo_ppu(&self, address: u16) -> u8 {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize],
            PPU_START..=PPU_END => {
                panic!("Read from PPU address {:04X} not supported here", address);
            },
            OAM_DMA => {
                self.memory[address as usize]
            },
            APU_IO_START..=APU_IO_END => {
                0
            },
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
                self.mapper.cpu_read(address).unwrap()
            },

            _ => {
                // TODO: this should throw an error
                println!("PPU Read from unhandled address: {:04X}", address);
                todo!()
            }
        }
    }
    // pub fn write_mem(&mut self, address: u16, data: u8) {
    //     match address {
    //         RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize] = data,
    //         CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
    //             // Writing to ROM is usually not allowed, but some mappers use it
    //             //self.mapper.cpu_write(address, data).unwrap()
    //         },
    //         _ => {
    //             println!("Write to unhandled address: {:04X}", address);
    //             todo!();
    //         }
    //     }
    // }

    pub fn write_mem(&mut self, ppu: &mut Ppu, address: u16, data: u8) {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize] = data,
            PPU_START..=PPU_END => {
                let code = (address - PPU_START) % 8;
                match code {
                    0 => ppu.write_ppu_register(PpuRegister::Controller, data),
                    1 => ppu.write_ppu_register(PpuRegister::Mask, data),
                    3 => ppu.write_ppu_register(PpuRegister::OamAddress, data),
                    4 => ppu.write_ppu_register(PpuRegister::OamData, data),
                    5 => ppu.write_ppu_register(PpuRegister::Scroll, data),
                    6 => ppu.write_ppu_register(PpuRegister::Address, data),
                    7 => ppu.write_ppu_register(PpuRegister::Data, data),
                    _ => {}
                }
            },
            APU_IO_START..APU_IO_END => {
                self.memory[address as usize] = data;
            }
            OAM_DMA => {
                // Handle OAM DMA write
                let start_address = (data as u16) << 8;
                let mut buffer = [0u8; 256];
                for i in 0..256 {
                    buffer[i] = self.read_mem(ppu,start_address + i as u16);            
                }
                self.cycles += 513;
                ppu.write_oam_dma(buffer);
            },
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
                // Writing to ROM is usually not allowed, but some mappers use it
                //self.mapper.cpu_write(address, data).unwrap()
            },
            _ => {
                println!("PPU Write to unhandled address: {:04X}", address);
                //todo!();
            }
        }
    }
}
