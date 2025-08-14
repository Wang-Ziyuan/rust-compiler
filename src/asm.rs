use crate::riscv_instr::*;
use koopa::ir::ValueKind;
use std::collections::HashMap;

pub struct AsmVisitor {
    pub instrs: Vec<Box<dyn RiscvInstr>>,
    pub reg_usage: HashMap<RiscvReg, Option<koopa::ir::Value>>,
}

impl AsmVisitor { 
    pub fn new() -> Self {
        let mut reg_usage = HashMap::new();
        for reg in RiscvReg::all_use_regs() {
            reg_usage.insert(reg, None);
        }
        Self { 
           instrs: vec![],
           reg_usage,
        }
    }

    fn add_instr(&mut self, instr: Box<dyn RiscvInstr>) {
        self.instrs.push(instr);
    }

    fn get_a_free_reg(&mut self) -> RiscvReg {
        for (reg, used) in self.reg_usage.iter_mut() {
            if used.is_none() {
                return reg.clone();
            }
        }
        RiscvReg::A0
    }

    fn put_a_result(&mut self, value: koopa::ir::Value, reg: RiscvReg) {
        self.reg_usage.insert(reg, Some(value));
    }

    fn get_a_result(&mut self, value: koopa::ir::Value) -> Option<RiscvReg> {
        for (reg, used) in self.reg_usage.iter_mut() {
            if used.as_ref() == Some(&value) {
                return Some(reg.clone());
            }
        }
        None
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

fn get_riscv_op_type(op: &koopa::ir::BinaryOp) -> RiscvOpType {
    match op {
        koopa::ir::BinaryOp::Add => RiscvOpType::Add,
        koopa::ir::BinaryOp::Sub => RiscvOpType::Sub,
        koopa::ir::BinaryOp::Mul => RiscvOpType::Mul,
        koopa::ir::BinaryOp::Div => RiscvOpType::Div,
        koopa::ir::BinaryOp::Mod => RiscvOpType::Mod,
        koopa::ir::BinaryOp::And => RiscvOpType::And,
        koopa::ir::BinaryOp::Or => RiscvOpType::Or,
        koopa::ir::BinaryOp::Xor => RiscvOpType::Xor,
        koopa::ir::BinaryOp::Lt => RiscvOpType::Slt,
        koopa::ir::BinaryOp::Gt => RiscvOpType::Sgt,
        _ => unreachable!(),    
    }
}

fn generate_asm(inst: koopa::ir::Value, visitor: &mut AsmVisitor, func_data: &koopa::ir::FunctionData) -> Option<RiscvReg> {
    if let Some(reg) = visitor.get_a_result(inst) {
        return Some(reg);
    }
    let value_data = func_data.dfg().value(inst);
    match value_data.kind() {
        ValueKind::Integer(int) => {
            if int.value() == 0 {
                return Some(RiscvReg::X0);
            }
            let result_reg = visitor.get_a_free_reg();
            visitor.add_instr(Box::new(RiscvOpRegImmInstr{
                op_type: RiscvOpType::LoadImm,
                reg: result_reg.clone(),
                imm: int.value() as i32,
            }));
            visitor.put_a_result(inst, result_reg.clone());
            Some(result_reg)
        }
        ValueKind::Return(ret) => {
            if let Some(inst) = ret.value() {
                let result_reg = generate_asm(inst, visitor, func_data).unwrap();
                if result_reg != RiscvReg::A0 {
                    visitor.add_instr(Box::new(RiscvOpRegRegInstr{
                        op_type: RiscvOpType::Move,
                        reg1: RiscvReg::A0,
                        reg2: result_reg.clone(),
                    }));
                }
            }
            visitor.add_instr(Box::new(RiscvRetInstr{}));
            None
        }
        ValueKind::Binary(bin) => {
            match bin.op() {
                koopa::ir::BinaryOp::Eq |
                koopa::ir::BinaryOp::NotEq => {
                    let left_reg = generate_asm(bin.lhs(), visitor, func_data).unwrap();
                    let right_reg = generate_asm(bin.rhs(), visitor, func_data).unwrap();
                    let result_reg = visitor.get_a_free_reg();
                    visitor.add_instr(Box::new(RiscvOpRegRegRegInstr{
                        op_type: RiscvOpType::Xor,
                        rd: result_reg.clone(),
                        rs1: left_reg, 
                        rs2: right_reg,
                    }));
                    if bin.op() == koopa::ir::BinaryOp::Eq {
                        visitor.add_instr(Box::new(RiscvOpRegRegInstr{
                            op_type: RiscvOpType::Seqz,
                            reg1: result_reg.clone(),
                            reg2: result_reg.clone(),
                        }));
                    } else {
                        visitor.add_instr(Box::new(RiscvOpRegRegRegInstr{
                            op_type: RiscvOpType::Sltu,
                            rd: result_reg.clone(),
                            rs1: RiscvReg::X0,
                            rs2: result_reg.clone(),
                        }));
                    }
                    visitor.put_a_result(inst, result_reg.clone());
                    Some(result_reg)
                }
                koopa::ir::BinaryOp::Sub | 
                koopa::ir::BinaryOp::Add |
                koopa::ir::BinaryOp::Mul |
                koopa::ir::BinaryOp::Div |
                koopa::ir::BinaryOp::Mod | 
                koopa::ir::BinaryOp::And |
                koopa::ir::BinaryOp::Or |
                koopa::ir::BinaryOp::Xor |
                koopa::ir::BinaryOp::Lt |
                koopa::ir::BinaryOp::Gt => {
                    let left_reg = generate_asm(bin.lhs(), visitor, func_data).unwrap();
                    let right_reg = generate_asm(bin.rhs(), visitor, func_data).unwrap();
                    let result_reg = visitor.get_a_free_reg();
                    visitor.add_instr(Box::new(RiscvOpRegRegRegInstr{
                        op_type: get_riscv_op_type(&bin.op()),
                        rd: result_reg.clone(),
                        rs1: left_reg, 
                        rs2: right_reg,
                    }));
                    visitor.put_a_result(inst, result_reg.clone());
                    Some(result_reg)
                }
                koopa::ir::BinaryOp::Le |
                koopa::ir::BinaryOp::Ge => {
                    let left_reg = generate_asm(bin.lhs(), visitor, func_data).unwrap();
                    let right_reg = generate_asm(bin.rhs(), visitor, func_data).unwrap();
                    let result_reg = visitor.get_a_free_reg();
                    visitor.add_instr(Box::new(RiscvOpRegRegRegInstr{
                        op_type: if bin.op() == koopa::ir::BinaryOp::Le {
                            RiscvOpType::Sgt
                        } else {
                            RiscvOpType::Slt
                        },
                        rd: result_reg.clone(),
                        rs1: left_reg,
                        rs2: right_reg,
                    }));
                    visitor.add_instr(Box::new(RiscvOpRegRegInstr{
                        op_type: RiscvOpType::Seqz,
                        reg1: result_reg.clone(),
                        reg2: result_reg.clone(),
                    }));
                    visitor.put_a_result(inst, result_reg.clone());
                    Some(result_reg)
                }
                _ => unimplemented!(),
            }
        }
        _ => unreachable!(),
    }
}