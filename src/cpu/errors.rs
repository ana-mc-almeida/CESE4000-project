use crate::cartridge::MyCartridgeError;
use crate::mapper::MapperError;
use thiserror::Error;

#[derive(Debug, Error)]
#[allow(dead_code)] // Needed as tick function expects tickerror.
pub enum MyTickError {
    #[error("Unknown Instruction: {0}")]
    UnknownInstruction(String),
}
/// Combined Error type for CPU related errors
/// Errors available - Cartridge Error, Mapper Error
#[derive(Debug, Error)]
pub enum MyGetCpuError {
    #[error("Cartridge error: {0}")]
    CartridgeError(#[from] MyCartridgeError),
    #[error("Mapper error: {0}")]
    MapperError(#[from] MapperError),
}
