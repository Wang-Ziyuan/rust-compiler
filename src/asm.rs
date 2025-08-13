use crate::riscv_instr::*;
use koopa::ir::ValueKind;

pub struct AsmVisitor {
    pub instrs: Vec<Box<dyn RiscvInstr>>,
}

impl AsmVisitor { 
    pub fn new() -> Self {
        Self { instrs: vec![], }
    }

    fn add_instr(&mut self, instr: Box<dyn RiscvInstr>) {
        self.instrs.push(instr);
    }

    pub fn to_string(&self) -> String {
        let mut s = String::new();
        for instr in &self.instrs {
            s.push_str(&instr.to_string());
            s.push_str("\n");
        }
        s
    }
}

pub trait GenerateAsm {
    fn generate_asm(&self, visitor: &mut AsmVisitor);
}

impl GenerateAsm for koopa::ir::Program {
    fn generate_asm(&self, visitor: &mut AsmVisitor) {
        visitor.add_instr(Box::new(RiscvTagInstr {tag: String::from("  .text")}));
        visitor.add_instr(Box::new(RiscvTagInstr {tag: String::from("  .globl main")}));
        for &func in self.func_layout() {
            self.func(func).generate_asm(visitor);
        }
    }
}

impl GenerateAsm for koopa::ir::FunctionData {
    fn generate_asm(&self, visitor: &mut AsmVisitor) {
        visitor.add_instr(Box::new(RiscvTagInstr {tag: format!("{}:",String::from(&self.name()[1..]))}));
        for (&_bb, node) in self.layout().bbs() {

            for &inst in node.insts().keys() {
                generate_asm(inst, visitor, self);
            }
        }
    }
}

fn generate_asm(inst: koopa::ir::Value, visitor: &mut AsmVisitor, func_data: &koopa::ir::FunctionData) {
    let value_data = func_data.dfg().value(inst);
    match value_data.kind() {
        ValueKind::Integer(int) => {
            visitor.add_instr(Box::new(RiscvOpRegImmInstr{
                op_type: RiscvOpType::LoadImm,
                reg: RiscvReg::A0,
                imm: int.value() as i32,
            }));
        }
        ValueKind::Return(ret) => {
            if let Some(inst) = ret.value() {
                generate_asm(inst, visitor, func_data);
            }
            visitor.add_instr(Box::new(RiscvRetInstr{}));
        }
        _ => unreachable!(),
    }
}