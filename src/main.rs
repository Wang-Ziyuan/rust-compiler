use lalrpop_util::lalrpop_mod;
use std::fs::{read_to_string, File};
use std::io::{Result, Write};

use crate::command_line_args::{CommandLineArgs, CompilerMode};

mod sysy_decl;
pub mod ast;
use crate::ast::GenerateIR;

mod command_line_args;

mod asm;
use crate::asm::GenerateAsm;
mod riscv_instr;

lalrpop_mod!(sysy);


fn main() -> Result<()> {
  let command_line_args = CommandLineArgs::parse().unwrap();

  let input = read_to_string(command_line_args.input_file)?;

  // 调用 lalrpop 生成的 parser 解析输入文件
  let ast = sysy::CompUnitParser::new().parse(&input).unwrap();
  let mut file = File::create(command_line_args.output_file).unwrap();

  // println!("{:#?}", ast);
  let program = ast.generate_ir(); 
  match command_line_args.mode {
    CompilerMode::Koopa => {
      let mut gen = koopa::back::KoopaGenerator::new(Vec::new());
      gen.generate_on(&program).unwrap();
      let text_form_ir = std::str::from_utf8(&gen.writer()).unwrap().to_string();
      file.write_all(text_form_ir.as_bytes())?;
    }
    CompilerMode::Riscv => {
      koopa::ir::Type::set_ptr_size(asm::PTR_SIZE);
      let mut visitor: asm::AsmVisitor = asm::AsmVisitor::new();
      program.generate_asm(&mut visitor);
      let riscv_asm = visitor.to_string();
      file.write_all(riscv_asm.as_bytes())?;
    }
    CompilerMode::Perf => {

    }
  }

  Ok(())
}