# NES Emulator - Group 10

## Implemented Features

- Base Requirements
- Unofficial Instructions
- Page and Branching Cycle accuracy
- Support to MMC3 mapper
  - Required changes to PPU

### Tests

- Instructions tested with NESTEST, ALL_INSTRUCTION TESTS from tudelft_nes_test suite
- NROM tested with nrom_test from tudelft_nes_test suite
- MMC1 mapper tested with unit tests
- Parsing, Cartridge tested with Unit testing
- Controllers tested with Unit Testing

#### Games Tested

- **NROM**:
  - [Super Mario Bros](test_files/games/Super_mario_brothers.nes)
  - [Donkey Kong](test_files/games/donkey-kong.nes)
- **MMC1**:
  - [Dr Mario](test_files/games/Dr_Mario.nes)
- **MMC3**:
  - [Batman](test_files/games/batman.nes)
  - [Kirby's Adventure](test_files/games/kirby-adventure.nes)

## Running the Emulator

To run the emulator, use the following command:

```bash
cargo run <path_to_nes_file>
```

Replace `<path_to_nes_file>` with the path to the NES ROM file you want to run.

#### Example:

```bash
cargo run test_files/games/Super_mario_brothers.nes
```
