use crate::riscv_instr::*;
use koopa::ir::ValueKind;
use std::collections::HashMap;
use std::collections::HashSet;

pub struct AsmVisitor {
    pub instrs: Vec<Box<dyn RiscvInstr>>,
    pub reg_usage: HashMap<RiscvReg, Option<koopa::ir::Value>>,
    pub value_location: HashMap<koopa::ir::Value, ValueLocation>,
    pub stack_top: i32,
    pub stack_size: i32,
    pub cycle_id: u32,
}

pub struct ValueLocation {
    pub reg : Option<RiscvReg>,
    pub stack_offset: Option<i32>,
}

const IMM_LOWER_BOUND: i32 = -2048;
const IMM_UPPER_BOUND: i32 = 2047;

impl AsmVisitor { 
    pub fn new() -> Self {
        let mut reg_usage = HashMap::new();
        for reg in RiscvReg::all_use_regs() {
            reg_usage.insert(reg, None);
        }
        Self { 
           instrs: vec![],
           reg_usage,
           value_location: HashMap::new(),
           stack_top: 0,
           stack_size: 0,
           cycle_id: 0,
        }
    }

    fn load_stack_value_to_reg(&mut self, offset: i32, reg: RiscvReg) {
        if IMM_LOWER_BOUND <= offset && offset <= IMM_UPPER_BOUND {
            self.add_instr(Box::new(RiscvLoadStoreInstr {
                op_type: RiscvOpType::LoadWord,
                rd: reg, 
                rs: RiscvReg::SP,
                imm: offset,
            }));
        } else {
            self.add_instr(Box::new(RiscvOpRegImmInstr{
                op_type: RiscvOpType::LoadImm,
                reg: RiscvReg::T0,
                imm: offset,
            }));
            self.add_instr(Box::new(RiscvOpRegRegRegInstr{
                op_type: RiscvOpType::Add,
                rd: RiscvReg::T0,
                rs1: RiscvReg::T0,
                rs2: RiscvReg::SP,
            }));
            self.add_instr(Box::new(RiscvLoadStoreInstr{
                op_type: RiscvOpType::LoadWord,
                rd: reg, 
                rs: RiscvReg::T0,
                imm: 0,
            }));
        }
    }

    fn store_reg_to_stack(&mut self, reg: RiscvReg, offset: i32) {
        if IMM_LOWER_BOUND <= offset && offset <= IMM_UPPER_BOUND {
            self.add_instr(Box::new(RiscvLoadStoreInstr{
                op_type: RiscvOpType::StoreWord,
                rd: reg, 
                rs: RiscvReg::SP,
                imm: offset,
            }));
        } else {
            self.add_instr(Box::new(RiscvOpRegImmInstr{
                op_type: RiscvOpType::LoadImm,
                reg: RiscvReg::T0,
                imm: offset,
            }));
            self.add_instr(Box::new(RiscvOpRegRegRegInstr{
                op_type: RiscvOpType::Add,
                rd: RiscvReg::T0,
                rs1: RiscvReg::T0,
                rs2: RiscvReg::SP,
            }));
            self.add_instr(Box::new(RiscvLoadStoreInstr{
                op_type: RiscvOpType::StoreWord,
                rd: reg, 
                rs: RiscvReg::T0,
                imm: 0,
            }));
        }
    }

    fn set_sp_offset(&mut self, offset: i32) { 
        if IMM_LOWER_BOUND <= offset && offset <= IMM_UPPER_BOUND {
            self.add_instr(Box::new(RiscvOpRegRegImmInstr{
                op_type: RiscvOpType::Addi,
                rd: RiscvReg::SP,
                rs: RiscvReg::SP,
                imm: offset,
            }));
        } else {
            self.add_instr(Box::new(RiscvOpRegImmInstr{
                op_type: RiscvOpType::LoadImm,
                reg: RiscvReg::T0,
                imm: offset,
            })); 
            self.add_instr(Box::new(RiscvOpRegRegRegInstr{
                op_type: RiscvOpType::Add,
                rd: RiscvReg::SP,
                rs1: RiscvReg::SP,
                rs2: RiscvReg::T0,
            }));
        }
    }

    fn spill_all_var_regs(&mut self, func_data: &koopa::ir::FunctionData) {
        let mut spill_regs: HashSet<RiscvReg> = HashSet::new();
        for (reg, value) in self.reg_usage.iter_mut() {
            if let Some(value) = value {
                match func_data.dfg().value(*value).kind() {
                    ValueKind::Alloc(_) => {
                        spill_regs.insert(reg.clone());
                    }
                    _ => {}
                }
            }
        }
        for reg in RiscvReg::all_use_regs() {
            if spill_regs.contains(&reg) {
                self.spill_reg(reg.clone());
            } else {
                self.free_a_reg(reg.clone());
            }
        }
    }

    fn free_all_reg(&mut self) {
        for reg in RiscvReg::all_use_regs() {
            self.free_a_reg(reg.clone());
        }
    }

    fn spill_reg(&mut self, reg: RiscvReg) {
        if let Some(value) = self.reg_usage.get_mut(&reg).unwrap() {
            if let Some(location) = self.value_location.get_mut(value) {
                if let Some(stack_offset) = location.stack_offset {
                    self.store_reg_to_stack(reg.clone(), stack_offset);
                } else {
                    location.stack_offset = Some(self.stack_top);
                    self.store_reg_to_stack(reg.clone(), self.stack_top);
                    self.stack_top += 4;
                }
                self.free_a_reg(reg);
            }
        }
    }

    fn load_value_to_reg(&mut self, value: koopa::ir::Value, reg: RiscvReg) {
        if let Some(location) = self.value_location.get_mut(&value) {
            if let Some(exist_reg) = &location.reg {
                if *exist_reg == reg {
                    return;
                } else {
                    let exist_reg_clone = exist_reg.clone();
                    self.add_instr(Box::new(RiscvOpRegRegInstr{
                        op_type: RiscvOpType::Move,
                        reg1: reg.clone(),
                        reg2: exist_reg_clone,
                    }));
                }
            } else {
                let stack_offset = location.stack_offset.unwrap();
                self.load_stack_value_to_reg(stack_offset, reg.clone());
            }
            self.put_a_result(value, reg.clone());
        }
    }

    fn add_instr(&mut self, instr: Box<dyn RiscvInstr>) {
        self.instrs.push(instr);
    }

    fn get_a_free_reg(&mut self, frozen_regs: HashSet<RiscvReg>) -> RiscvReg {
        for i in 0..self.reg_usage.len() {
            let candidate_reg = RiscvReg::get_reg_with_idx(i as u32);
            if self.reg_usage.get(&candidate_reg).unwrap().is_none() {
                return candidate_reg.clone();
            }
        }
        let mut choose_reg = RiscvReg::get_reg_with_idx(self.cycle_id);
        while frozen_regs.contains(&choose_reg) {
            self.cycle_id = (self.cycle_id + 1) % self.reg_usage.len() as u32;
            choose_reg = RiscvReg::get_reg_with_idx(self.cycle_id);
        }
        self.cycle_id = (self.cycle_id + 1) % self.reg_usage.len() as u32;
        self.spill_reg(choose_reg.clone());
        choose_reg
    }

    fn free_a_reg(&mut self, reg: RiscvReg) { 
        if let Some(old_value) = self.reg_usage.get(&reg).unwrap() {
            if let Some(location) = self.value_location.get_mut(old_value) {
                location.reg = None;
            }
        }
        self.reg_usage.insert(reg.clone(), None);
    }

    fn put_a_result(&mut self, value: koopa::ir::Value, reg: RiscvReg) {
        self.reg_usage.insert(reg.clone(), Some(value));
        if let Some(location) = self.value_location.get_mut(&value) {
            location.reg = Some(reg.clone());
        } else {
            self.value_location.insert(value, ValueLocation {
                reg: Some(reg.clone()),
                stack_offset: None,
            });
        }
    }

    fn get_a_result(&mut self, value: koopa::ir::Value) -> Option<RiscvReg> {
        if let Some(location) = self.value_location.get(&value) {
            if let Some(reg) = &location.reg {
                return Some(reg.clone());
            }
            let choose_reg = self.get_a_free_reg(HashSet::new());
            self.load_value_to_reg(value, choose_reg.clone());
            return Some(choose_reg.clone());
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
        // function prologue
        for (&_bb, node) in self.layout().bbs() {
            for &inst in node.insts().keys() {
                let value_data = self.dfg().value(inst);
                if value_data.ty().is_unit() {
                    continue;
                } else {
                    visitor.stack_size += 4;
                }
            }
        }
        if visitor.stack_size % 16 != 0 {
            visitor.stack_size += 16 - visitor.stack_size % 16;
        }
        let mut move_sp = false;
        for (&bb, node) in self.layout().bbs() {
            let bb_tag = get_bb_tag(self, bb);
            visitor.add_instr(Box::new(RiscvTagInstr {tag: format!("{}:", bb_tag)}));
            if !move_sp {
                move_sp = true;
                if visitor.stack_size > 0 {
                    visitor.set_sp_offset(-visitor.stack_size);
                }
            }
            for &inst in node.insts().keys() {
                generate_asm(inst, visitor, self);
            }
        }
    }
}

fn get_bb_tag(func_data: &koopa::ir::FunctionData ,block_id: koopa::ir::BasicBlock) -> String {
    let bb_name = func_data.dfg().bb(block_id).name().clone().unwrap();
    if bb_name == "%entry" {
        String::from(&func_data.name()[1..])
    } else {
        String::from(&bb_name[1..])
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
            let result_reg = visitor.get_a_free_reg(HashSet::new());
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
            if visitor.stack_size > 0 {
                visitor.set_sp_offset(visitor.stack_size);
            }
            visitor.add_instr(Box::new(RiscvRetInstr{}));
            visitor.free_all_reg();
            None
        }
        ValueKind::Branch(branch) => {
            let cond_reg = generate_asm(branch.cond(), visitor, func_data).unwrap();
            let true_tag = get_bb_tag(func_data, branch.true_bb());
            let false_tag = get_bb_tag(func_data, branch.false_bb());
            visitor.spill_all_var_regs(func_data);
            visitor.add_instr(Box::new(RiscvOpRegTagInstr {
                op_type: RiscvOpType::Bnez,
                rs: cond_reg,
                tag: true_tag,
            }));
            visitor.add_instr(Box::new(RiscvOpTagInstr {
                op_type: RiscvOpType::Jump,
                tag: false_tag,
            }));
            None
        }
        ValueKind::Jump(jump) => {
            let target_tag = get_bb_tag(func_data, jump.target());
            visitor.spill_all_var_regs(func_data);
            visitor.add_instr(Box::new(RiscvOpTagInstr {
                op_type: RiscvOpType::Jump,
                tag: target_tag,
            }));
            None
        }
        ValueKind::Alloc(_alloc) => {
            let init_reg = visitor.get_a_free_reg(HashSet::new());
            visitor.put_a_result(inst, init_reg);
            None
        }
        ValueKind::Load(load) => {
            let source_reg = generate_asm(load.src(), visitor, func_data).unwrap();
            visitor.put_a_result(load.src(), source_reg.clone());
            Some(source_reg)
        }
        ValueKind::Store(store) => {
            let source_reg = generate_asm(store.value(), visitor, func_data).unwrap();
            let dest_reg = generate_asm(store.dest(), visitor, func_data).unwrap();
            visitor.add_instr(Box::new(RiscvOpRegRegInstr{
                op_type: RiscvOpType::Move,
                reg1: dest_reg.clone(),
                reg2: source_reg.clone(),
            }));
            visitor.put_a_result(store.dest(), dest_reg.clone());
            Some(dest_reg)
        }
        ValueKind::Binary(bin) => {
            match bin.op() {
                koopa::ir::BinaryOp::Eq |
                koopa::ir::BinaryOp::NotEq => {
                    let left_reg = generate_asm(bin.lhs(), visitor, func_data).unwrap();
                    let right_reg = generate_asm(bin.rhs(), visitor, func_data).unwrap();
                    let result_reg = visitor.get_a_free_reg(HashSet::from([left_reg.clone(), right_reg.clone()]));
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
                koopa::ir::BinaryOp::Lt => {
                    let left_reg = generate_asm(bin.lhs(), visitor, func_data).unwrap();
                    let right_reg = generate_asm(bin.rhs(), visitor, func_data).unwrap();
                    let result_reg = visitor.get_a_free_reg(HashSet::from([left_reg.clone(), right_reg.clone()]));
                    visitor.add_instr(Box::new(RiscvOpRegRegRegInstr{
                        op_type: get_riscv_op_type(&bin.op()),
                        rd: result_reg.clone(),
                        rs1: left_reg, 
                        rs2: right_reg,
                    }));
                    visitor.put_a_result(inst, result_reg.clone());
                    Some(result_reg)
                }
                koopa::ir::BinaryOp::Gt => {
                    let left_reg = generate_asm(bin.lhs(), visitor, func_data).unwrap();
                    let right_reg = generate_asm(bin.rhs(), visitor, func_data).unwrap();
                    let result_reg = visitor.get_a_free_reg(HashSet::from([left_reg.clone(), right_reg.clone()]));
                    visitor.add_instr(Box::new(RiscvOpRegRegRegInstr{
                        op_type: RiscvOpType::Slt,
                        rd: result_reg.clone(),
                        rs1: right_reg,
                        rs2: left_reg,
                    }));
                    visitor.put_a_result(inst, result_reg.clone());
                    Some(result_reg)
                }
                koopa::ir::BinaryOp::Le |
                koopa::ir::BinaryOp::Ge => {
                    let left_reg = generate_asm(bin.lhs(), visitor, func_data).unwrap();
                    let right_reg = generate_asm(bin.rhs(), visitor, func_data).unwrap();
                    let result_reg = visitor.get_a_free_reg(HashSet::from([left_reg.clone(), right_reg.clone()]));
                    visitor.add_instr(Box::new(RiscvOpRegRegRegInstr{
                        op_type: RiscvOpType::Slt,
                        rd: result_reg.clone(),
                        rs1: if bin.op() == koopa::ir::BinaryOp::Ge { left_reg.clone() } else { right_reg.clone() },
                        rs2: if bin.op() == koopa::ir::BinaryOp::Ge { right_reg.clone() } else { left_reg.clone() },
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