use crate::cartridge::MyCartridgeError;
use crate::mapper::MapperError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MyTickError {
    #[error("Unknown Instruction: {0}")]
    UnknownInstruction(String),
}

#[derive(Debug, Error)]
pub enum MyGetCpuError {
    #[error("Cartridge error: {0}")]
    CartridgeError(#[from] MyCartridgeError),
    #[error("Mapper error: {0}")]
    MapperError(#[from] MapperError),
}
