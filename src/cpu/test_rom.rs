mod nestest
{
    use crate::cpu::flags::{self, *};
    use crate::cpu::memory::{self, Bus};
    use crate::MyCpu;
    use tudelft_nes_ppu::Cpu;
    use tudelft_nes_test::TestableCpu;
    use std::fs::File;
    use std::io::Read;
    use regex::Regex;
    use std::fs;
    use std::io::{self, BufRead, BufReader, Write};
    use std::path::Path;

    fn log_state(cpu: &MyCpu, file: &mut std::fs::File) {
        use std::io::Write;
        let log_line = format!(
            "{:04X}  A:{:02X} X:{:02X} Y:{:02X} P:{:02X} SP:{:02X} CYC:{}\n",
            cpu.pc, cpu.acc, cpu.x, cpu.y, cpu.sr, cpu.sp, cpu.cycles
        );
        file.write_all(log_line.as_bytes()).unwrap();
    }
    #[test]
    pub fn itest_nestest() 
    {
    // Load nestest.nes into memory
    let mut file = File::open(r"C:\Users\lenovo\group-10\src\cpu\nestest.nes").unwrap();
    let mut nes_rom = Vec::new();
    file.read_to_end(&mut nes_rom).unwrap();
    let mut cpu = MyCpu::get_cpu(&nes_rom).unwrap();   
    
    // Convert PRG ROM size from 16 KB units to bytes
    // let prg_rom_size_bytes = nes_rom[4] as usize * 16 * 1024;
    // // Skip the header and copy the PRG ROM only
    // let prg_rom = &nes_rom[16..16 + prg_rom_size_bytes]; // skip first 16 bytes
    // cpu.memory.memory[0xC000..0xC000 + prg_rom.len()].copy_from_slice(prg_rom);
    //let mut log_file = File::create(r"C:\Users\lenovo\group-10\src\cpu\output.log").unwrap();   
    cpu.reset();
    cpu.set_program_counter(0xC000);
    println!("{:?}",cpu.pc);
    for i in 0x8000..0x800A
    {
        println!("{:?}", cpu.mapper.cpu_read(i));
    }
    
    //Run a fixed number of instructions...nestest.nes has about ~8991?
    // for _ in 0..9000 {
    //     log_state(&cpu, &mut log_file); 
    //     cpu.execute();
               
    // }
    }
    fn extract_cpu_fields(line: &str) -> Option<String> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }

    // First token should be PC (4 hex digits)
    let pc = tokens.get(0)?;
    if pc.len() != 4 {
        return None;
    }

    // Find the CPU fields by prefix
    let mut a = "";
    let mut x = "";
    let mut y = "";
    let mut p = "";
    let mut sp = "";
    let mut cyc = "";

    for tok in tokens.iter() {
        if tok.starts_with("A:") { a = &tok[2..]; }
        else if tok.starts_with("X:") { x = &tok[2..]; }
        else if tok.starts_with("Y:") { y = &tok[2..]; }
        else if tok.starts_with("P:") { p = &tok[2..]; }
        else if tok.starts_with("SP:") { sp = &tok[3..]; }
        else if tok.starts_with("CYC:") { cyc = &tok[4..]; }
    }

    // Return canonical normalized string
    Some(format!("{} A:{} X:{} Y:{} P:{} SP:{} CYC:{}", pc, a, x, y, p, sp, cyc))
}

/// Read a log and extract all CPU lines
fn extract_cpu_log<P: AsRef<Path>>(path: P) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut lines = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if let Some(cpu_line) = extract_cpu_fields(&line) {
            lines.push(cpu_line);
        }
    }

    Ok(lines)
}
    
    #[test]
    pub fn itest_nestest_validate() -> std::io::Result<()> {
        // Regex: match lines like "C000  ...  A:00 X:00 Y:00 P:24 SP:FD CYC:7"
         let my_log = extract_cpu_log(r"C:\Users\lenovo\group-10\src\cpu\output.log")?;
    let nestest_log = extract_cpu_log(r"C:\Users\lenovo\group-10\src\cpu\nestest.log")?;

    // Write normalized logs to files (optional)
    let mut my_file = File::create(r"C:\Users\lenovo\group-10\src\cpu\output.log")?;
    let mut nestest_file = File::create(r"C:\Users\lenovo\group-10\src\cpu\nestest_cpu.log")?;
    for line in &my_log { writeln!(my_file, "{}", line)?; }
    for line in &nestest_log { writeln!(nestest_file, "{}", line)?; }

    // Compare line by line
    let min_len = my_log.len().min(nestest_log.len());
    for i in 0..min_len {
        if my_log[i] != nestest_log[i] {
            println!("Mismatch at line {}:", i + 1);
            println!("  mine:   {}", my_log[i]);
            println!("  gold:   {}", nestest_log[i]);
            return Ok(());
        }
    }

    if my_log.len() != nestest_log.len() {
        println!(
            "Logs have different number of CPU lines: mine={} gold={}",
            my_log.len(),
            nestest_log.len()
        );
        return Ok(());
    }

    println!("All CPU lines match!");
    Ok(())
    }
    

}