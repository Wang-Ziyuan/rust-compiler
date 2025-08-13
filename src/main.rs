use lalrpop_util::lalrpop_mod;
use std::fs::{read_to_string, File};
use std::io::{Result, Write};

use crate::command_line_args::{CommandLineArgs, CompilerMode};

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
  // 输出解析得到的 AST
  // println!("{:#?}", ast);
  let koopa_ir = ast.generate_string_ir().unwrap(); 
  match command_line_args.mode {
    CompilerMode::Koopa => {
      file.write_all(koopa_ir.as_bytes())?;
    }
    CompilerMode::Riscv => {
      let driver = koopa::front::Driver::from(koopa_ir);
      let program = driver.generate_program().unwrap();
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