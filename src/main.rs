use log::LevelFilter;
use thiserror::Error;
use tudelft_nes_ppu::{run_cpu, Cpu, Mirroring, Ppu};
use tudelft_nes_test::TestableCpu;

pub struct MyCpu {
    // Registers
    pc: u16,
    acc: u8,
    x: u8,
    y: u8,
    sr: u8,
    sp: u8,
}

impl Default for MyCpu {
    fn default() -> Self {
        Self {
            pc: Default::default(),
            acc: Default::default(),
            x: Default::default(),
            y: Default::default(),
            sr: Default::default(),
            sp: Default::default(),
        }
    }
}

#[derive(Debug, Error)]
pub enum MyCpuError {
    #[error("Uknwown instruction: {0}")]
    UnknownInstruction(String),
}

impl MyCpu {
    pub fn parse_instruction(&self, instruction: u16) -> Result<(), MyCpuError> {
        let instruction_id = instruction >> 8;
        let arguments = instruction & 0x00ff;

        match instruction_id {
            // match the first 8 bits and call the proper function to handle it
            _ => return Err(MyCpuError::UnknownInstruction("....".into())),
        }

        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum MyTickError {
    /// TODO: change this
    #[error("Unknown Error: {0}")]
    Unknown(String),
}

/// See docs of `Cpu` for explanations of each function
impl Cpu for MyCpu {
    type TickError = MyTickError;

    fn tick(&mut self, _ppu: &mut Ppu) -> Result<(), MyTickError> {
        todo!()
    }

    fn ppu_read_chr_rom(&self, _offset: u16) -> u8 {
        todo!()
    }

    fn non_maskable_interrupt(&mut self) {
        todo!()
    }
}

#[derive(Debug, Error)]
pub enum MyGetCpuError {
    /// TODO: change this
    #[error("Unknown Error: {0}")]
    Unknown(String),
}

/// Implementing this trait allows automated tests to be run on your cpu.
/// The crate `tudelft-nes-test` contains all kinds of small and large scale
/// tests to find bugs in your cpu.
impl TestableCpu for MyCpu {
    type GetCpuError = MyGetCpuError;

    fn get_cpu(_rom: &[u8]) -> Result<Self, MyGetCpuError> {
        todo!()
    }

    fn set_program_counter(&mut self, _value: u16) {
        todo!()
    }

    fn memory_read(&self, _address: u16) -> u8 {
        todo!()
    }
}

fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let cpu = MyCpu::default();

    log::info!("running cpu");
    run_cpu(cpu, Mirroring::Horizontal);
}

#[cfg(test)]
mod tests {
    use crate::MyCpu;
    use log::LevelFilter;
    use tudelft_nes_test::{run_tests, TestSelector};

    /// This test fails in the template, since you didn't implement the cpu yet.
    #[test]
    fn test_all() {
        env_logger::builder().filter_level(LevelFilter::Info).init();
        let result = run_tests::<MyCpu>(TestSelector::DEFAULT);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }
}
