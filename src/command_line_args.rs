pub struct CommandLineArgs {
    pub mode: CompilerMode,
    pub input_file: String,
    pub output_file: String,
}

pub enum CompilerMode {
    Koopa,
    Riscv,
    Perf,
}

impl CommandLineArgs {
    pub fn parse() -> Result<Self, String> {
        let mut args = std::env::args();
        args.next();
        match (args.next(), args.next(), args.next(), args.next()) {
            (Some(mode), Some(input_file), Some(o), Some(output_file)) if o == "-o" => {
                let compiler_mode = match mode.as_str() {
                    "-koopa" => CompilerMode::Koopa,
                    "-riscv" => CompilerMode::Riscv,
                    "-perf" => CompilerMode::Perf,
                    _ => return Err("Invalid compiler mode".to_string()),
                };
                Ok(CommandLineArgs {
                    mode: compiler_mode,
                    input_file,
                    output_file,
                })
            }
            _ => Err("Invalid command line arguments".to_string())
        }
    }
}
