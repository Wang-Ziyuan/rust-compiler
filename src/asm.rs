use crate::riscv_instr::*;
use koopa::ir::TypeKind;
use koopa::ir::ValueKind;
use std::collections::HashMap;
use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum FunctionNodeType {
    LeafFunction,
    InternalFunction,
}

pub struct AsmVisitor<'a> {
    pub final_instrs: Vec<Box<dyn RiscvInstr>>,
    pub prologue: Vec<Box<dyn RiscvInstr>>,
    pub instrs: Vec<Box<dyn RiscvInstr>>,
    pub epilogue: Vec<Box<dyn RiscvInstr>>,
    pub reg_usage: HashMap<RiscvReg, Option<koopa::ir::Value>>,
    pub value_location: HashMap<koopa::ir::Value, ValueLocation>,
    pub stack_top: i32,
    pub stack_size: i32,
    pub cycle_id: u32,
    pub function_type: FunctionNodeType,
    pub serve_program: Option<&'a koopa::ir::Program>,
    pub local_param_set: HashSet<koopa::ir::Value>,
    pub global_var_set: HashSet<koopa::ir::Value>,
}

pub struct ValueLocation {
    pub reg : Option<RiscvReg>,
    pub stack_offset: Option<i32>,
}

const IMM_LOWER_BOUND: i32 = -2048;
const IMM_UPPER_BOUND: i32 = 2047;

pub const PTR_SIZE: usize = 4;

impl<'a> AsmVisitor<'a> { 
    pub fn new() -> Self {
        let reg_usage = RiscvReg::all_use_regs().into_iter().map(|reg| (reg, None)).collect();
        Self { 
            final_instrs: vec![],
            instrs: vec![],
            prologue: vec![],
            epilogue: vec![],
            reg_usage,
            value_location: HashMap::new(),
            stack_top: 0,
            stack_size: 0,
            cycle_id: 0,
            function_type: FunctionNodeType::LeafFunction,
            serve_program: None,
            local_param_set: HashSet::new(),
            global_var_set: HashSet::new(),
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
                    ValueKind::Alloc(_) | ValueKind::Load(_) => {
                        spill_regs.insert(reg.clone());
                    }
                    _ => {
                        if self.local_param_set.contains(value) {
                            spill_regs.insert(reg.clone());
                        }
                    }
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

    fn spill_all_caller_reg(&mut self) {
        for reg in RiscvReg::all_use_regs() {
            if reg.get_reg_keeper() == RiscvRegKeeper::Caller {
                self.spill_reg(reg.clone());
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
        } else {
            // 特判，0的情况
            self.add_instr(Box::new(RiscvOpRegRegInstr {
                op_type: RiscvOpType::Move,
                reg1: reg.clone(),
                reg2: RiscvReg::X0,
            }));
        }
    }

    fn store_value_to_stack(&mut self, value: koopa::ir::Value, offset: i32, transfer_reg: RiscvReg) {
        if let Some(location) = self.value_location.get_mut(&value) {
            if let Some(exist_reg) = &location.reg {
                let exist_reg_clone = exist_reg.clone();
                self.store_reg_to_stack(exist_reg_clone, offset);    
            } else {
                let origin_offset = location.stack_offset.unwrap();
                if origin_offset != offset {
                    self.load_stack_value_to_reg(origin_offset, transfer_reg.clone());
                    self.store_reg_to_stack(transfer_reg, offset);
                }
            }
        }
    }

    fn add_instr(&mut self, instr: Box<dyn RiscvInstr>) {
        self.instrs.push(instr);
    }

    fn add_prologue(&mut self, instr: Box<dyn RiscvInstr>) {
        self.prologue.push(instr);
    }

    fn add_epilogue(&mut self, instr: Box<dyn RiscvInstr>) {
        self.epilogue.push(instr);
    }

    fn push_function_to_final_instr(&mut self) {
        self.final_instrs.append(&mut self.prologue);
        self.final_instrs.append(&mut self.instrs);
        self.final_instrs.append(&mut self.epilogue);
        self.prologue.clear();
        self.instrs.clear();
        self.epilogue.clear();
        self.local_param_set.clear();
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

    fn alloc_array(&mut self, value: koopa::ir::Value, stack_size: usize) -> RiscvReg {
        let choose_reg = self.get_a_free_reg(HashSet::new());
        self.reg_usage.insert(choose_reg.clone(), Some(value));
        self.value_location.insert(value, ValueLocation {
            reg: Some(choose_reg.clone()),
            stack_offset: None,
        });
        // 地址赋值
        self.add_instr(Box::new(RiscvOpRegRegImmInstr {
            op_type: RiscvOpType::Addi,
            rd: choose_reg.clone(),
            rs: RiscvReg::SP,
            imm: self.stack_top,
        }));
        self.stack_top += stack_size as i32;
        choose_reg
    }

    pub fn to_string(&self) -> String {
        let mut s = String::new();
        for instr in &self.final_instrs {
            s.push_str(&instr.to_string());
            s.push_str("\n");
        }
        s
    }
}

pub trait GenerateAsm {
    fn generate_asm<'a>(&'a self, visitor: &mut AsmVisitor<'a>);
}

impl GenerateAsm for koopa::ir::Program {
    fn generate_asm<'a>(&'a self, visitor: &mut AsmVisitor<'a>) {
        visitor.serve_program = Some(self);
        // 全局变量
        for global_var in self.borrow_values().iter() {
            match global_var.1.kind() {
                koopa::ir::ValueKind::GlobalAlloc(global_alloc) => {
                    visitor.global_var_set.insert(*global_var.0);
                    let global_name = &global_var.1.name().as_ref().unwrap()[1..];
                    visitor.final_instrs.push(Box::new(RiscvTagInstr {tag: String::from("  .data")}));
                    visitor.final_instrs.push(Box::new(RiscvTagInstr {tag: format!("  .globl {}", global_name)}));
                    visitor.final_instrs.push(Box::new(RiscvTagInstr {tag: format!("{}:", global_name)}));
                    let init_value_data = self.borrow_value(global_alloc.init());
                    match init_value_data.kind() {
                        koopa::ir::ValueKind::Integer(init_num) => {
                            visitor.final_instrs.push(Box::new(RiscvTagInstr {
                                tag: format!("  .word {}\n", init_num.value())
                            }));
                        }
                        koopa::ir::ValueKind::ZeroInit(_) => {
                            let pointer_size = init_value_data.ty().size();
                            visitor.final_instrs.push(Box::new(RiscvTagInstr {tag: format!("  .zero {}\n", pointer_size)}));
                        }
                        koopa::ir::ValueKind::Aggregate(aggregate_value) => {
                            let mut int_vec: Vec<i32> = Vec::new();
                            let mut value_stack: Vec<koopa::ir::Value> = Vec::new();
                            for elem in aggregate_value.elems().iter().rev() {
                                value_stack.push(*elem);
                            }
                            while let Some(top_value) = value_stack.pop() {
                                let elem_data = self.borrow_value(top_value);
                                match elem_data.kind() {
                                    koopa::ir::ValueKind::Integer(int) => {
                                        int_vec.push(int.value());
                                    }
                                    koopa::ir::ValueKind::Aggregate(inner_aggregate) => {
                                        for inner_elem in inner_aggregate.elems().iter().rev() {
                                            value_stack.push(*inner_elem);
                                        }
                                    }
                                    _ => { panic!("not support aggregate value yet") }
                                }
                            }
                            for int in int_vec {
                                visitor.final_instrs.push(Box::new(RiscvTagInstr {
                                    tag: format!("  .word {}", int),
                                }));
                            }
                            visitor.final_instrs.push(Box::new(RiscvTagInstr {tag: String::new()}));
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        for &func in self.func_layout() {
            if let Some(_entry) = (*self.func(func)).layout().entry_bb() {
                self.func(func).generate_asm(visitor);
                visitor.final_instrs.push(Box::new(RiscvTagInstr {
                    tag: String::new(),
                }));
            }
        }
    }
}

impl GenerateAsm for koopa::ir::FunctionData {
    fn generate_asm(&self, visitor: &mut AsmVisitor) {
        // function prologue
        visitor.add_prologue(Box::new(RiscvTagInstr {tag: String::from("  .text")}));
        visitor.add_prologue(Box::new(RiscvTagInstr {tag: format!("  .globl {}", &self.name()[1..])}));
        visitor.function_type = FunctionNodeType::LeafFunction;
        visitor.value_location.clear();
        visitor.stack_size = visitor.global_var_set.len() as i32 * 4;
        visitor.stack_top = 0;
        let mut max_funcall_len = 0;
        for (&_bb, node) in self.layout().bbs() {
            for &inst in node.insts().keys() {
                let value_data = self.dfg().value(inst);
                match value_data.kind() {
                    ValueKind::Call(call) => {
                        if visitor.function_type == FunctionNodeType::LeafFunction {
                            visitor.function_type = FunctionNodeType::InternalFunction;
                        }
                        visitor.stack_size += 4 * call.args().len() as i32;
                        max_funcall_len = max_funcall_len.max(call.args().len());
                    }
                    _ => {}
                }
                visitor.stack_size += value_data.ty().size() as i32;
                match value_data.ty().kind() {
                    koopa::ir::TypeKind::Pointer(pointer_inner) => {
                        visitor.stack_size += pointer_inner.size() as i32;
                    }
                    _ => { }
                }
            }
        }
        visitor.stack_size += if visitor.function_type == FunctionNodeType::InternalFunction { 4 } else { 0 };
        visitor.stack_top = 4 * 0.max(max_funcall_len as i32 - 8);
        visitor.stack_size += visitor.stack_top;
        if visitor.stack_size % 16 != 0 {
            visitor.stack_size += 16 - visitor.stack_size % 16;
        }
        self.params().iter().for_each(|&para| {
            visitor.local_param_set.insert(para);
        });
        for i in 0..8.min(self.params().len()) {
            let para_reg = RiscvReg::get_param_reg_with_idx(i as u32);
            visitor.put_a_result(self.params()[i], para_reg);
        }
        if self.params().len() > 8 {
            for i in 8..self.params().len() {
                let para_offset = visitor.stack_size + (i as i32 - 8) * 4;
                visitor.value_location.insert(self.params()[i], ValueLocation {
                    reg: None,
                    stack_offset: Some(para_offset),
                });
            }
        }
        let mut move_sp = false;
        for (&bb, node) in self.layout().bbs() {
            let bb_tag = get_bb_tag(self, bb);
            visitor.add_instr(Box::new(RiscvTagInstr {tag: format!("{}:", bb_tag)}));
            if !move_sp {
                move_sp = true;
                if visitor.stack_size > 0 {
                    visitor.set_sp_offset(-visitor.stack_size);
                    if visitor.function_type == FunctionNodeType::InternalFunction {
                        visitor.store_reg_to_stack(RiscvReg::RA, visitor.stack_size - 4);
                    }
                }
            }
            for &inst in node.insts().keys() {
                generate_asm(inst, visitor, self);
            }
        }
        visitor.push_function_to_final_instr();
    }
}

fn get_bb_tag(func_data: &koopa::ir::FunctionData ,block_id: koopa::ir::BasicBlock) -> String {
    let bb_name = func_data.dfg().bb(block_id).name().clone().unwrap();
    if bb_name == "%entry" {
        String::from(&func_data.name()[1..])
    } else {
        format!("{}_{}",&func_data.name()[1..], String::from(&bb_name[1..]))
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
    // println!("inst: {:?}, value data: {:?}", inst, value_data);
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
            if visitor.function_type == FunctionNodeType::InternalFunction {
                visitor.load_stack_value_to_reg(-4, RiscvReg::RA);
            }
            visitor.add_instr(Box::new(RiscvRetInstr{}));
            visitor.free_all_reg();
            None
        }
        ValueKind::Call(call) => {
            let callee_name = visitor.serve_program.unwrap().func(call.callee()).name()[1..].to_string();
            let call_func_params = call.args();
            for func_param in call_func_params {
                generate_asm(*func_param, visitor, func_data);
            }
            visitor.spill_all_caller_reg();
            if call_func_params.len() > 8 {
                for i in 8..call_func_params.len() {
                    visitor.store_value_to_stack(call_func_params[i], (i as i32 - 8) * 4, RiscvReg::A1);
                }
            }
            for i in 0..8.min(call_func_params.len()) {
                let para_reg = RiscvReg::get_param_reg_with_idx(i as u32);
                visitor.load_value_to_reg(call_func_params[i], para_reg.clone());
            }
            visitor.add_instr(Box::new(RiscvOpTagInstr {
                op_type: RiscvOpType::Call,
                tag: String::from(callee_name),
            }));
            if visitor.serve_program.unwrap().func(call.callee()).ty().is_unit() {
                None
            } else {
                visitor.put_a_result(inst, RiscvReg::A0);
                Some(RiscvReg::A0)
            }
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
            if let TypeKind::Pointer(pointer_inner) = value_data.ty().kind() {
                match pointer_inner.kind() {
                    TypeKind::Int32 => {
                        // 变量声明
                        let init_reg = visitor.get_a_free_reg(HashSet::new());
                        visitor.put_a_result(inst, init_reg);
                    } 
                    TypeKind::Array(_base_type, _len ) => {
                        // 数组声明
                        let stack_size = pointer_inner.size();
                        visitor.alloc_array(inst, stack_size);
                    }
                    _ => { panic!("alloc type not support yet") }
                }
            }
            None
        }
        ValueKind::GetElemPtr(get_elem_ptr) => {
            let index_reg = generate_asm(get_elem_ptr.index(), visitor, func_data).unwrap(); 
            let is_global_array = visitor.global_var_set.contains(&get_elem_ptr.src());
            let base_reg = if is_global_array {
                let local_reg = visitor.get_a_free_reg(HashSet::from([index_reg.clone()]));
                let global_name = visitor.serve_program.unwrap().borrow_value(get_elem_ptr.src()).name().as_ref().unwrap()[1..].to_string();
                visitor.add_instr(Box::new(RiscvOpRegTagInstr {
                    op_type: RiscvOpType::La, 
                    rs: local_reg.clone(),
                    tag: global_name,
                }));
                local_reg.clone()
            } else {
                generate_asm(get_elem_ptr.src(), visitor, func_data).unwrap()
            }; 
            let src_value_kind = if is_global_array {
                visitor.serve_program.unwrap().borrow_value(get_elem_ptr.src()).ty().kind().clone()
            } else {
                func_data.dfg().value(get_elem_ptr.src()).ty().kind().clone()
            };
            let base_size = match src_value_kind {
                koopa::ir::TypeKind::Pointer(pointer_inner) => {
                    match pointer_inner.kind() {
                        TypeKind::Array(inner_type, _ ) => {
                            inner_type.size()
                        }
                        _ => { panic!("bad element type") }
                    }
                } 
                _ => { panic!("bad GetElemPtr") }
            };
            visitor.add_instr(Box::new(RiscvOpRegImmInstr {
                op_type: RiscvOpType::LoadImm,
                reg: RiscvReg::T0,
                imm: base_size as i32,
            }));
            visitor.add_instr(Box::new(RiscvOpRegRegRegInstr {
                op_type: RiscvOpType::Mul,
                rd: index_reg.clone(),
                rs1: index_reg.clone(),
                rs2: RiscvReg::T0,
            }));
            let result_reg = visitor.get_a_free_reg(HashSet::from([base_reg.clone(), index_reg.clone()]));
            visitor.add_instr(Box::new(RiscvOpRegRegRegInstr {
                op_type: RiscvOpType::Add,
                rd: result_reg.clone(), 
                rs1: base_reg, 
                rs2: index_reg,
            }));
            visitor.put_a_result(inst, result_reg.clone());
            Some(result_reg)
        }
        ValueKind::GetPtr(get_ptr) => {
            let index_reg = generate_asm(get_ptr.index(), visitor, func_data).unwrap(); 
            let base_reg = generate_asm(get_ptr.src(), visitor, func_data).unwrap();
            let base_size = match func_data.dfg().value(get_ptr.src()).ty().kind() {
                koopa::ir::TypeKind::Pointer(pointer_inner) => {
                    pointer_inner.size()
                } 
                _ => { panic!("bad GetPtr") }
            };
            visitor.add_instr(Box::new(RiscvOpRegImmInstr {
                op_type: RiscvOpType::LoadImm,
                reg: RiscvReg::T0,
                imm: base_size as i32,
            }));
            visitor.add_instr(Box::new(RiscvOpRegRegRegInstr {
                op_type: RiscvOpType::Mul,
                rd: index_reg.clone(),
                rs1: index_reg.clone(),
                rs2: RiscvReg::T0,
            }));
            let result_reg = visitor.get_a_free_reg(HashSet::from([base_reg.clone(), index_reg.clone()]));
            visitor.add_instr(Box::new(RiscvOpRegRegRegInstr {
                op_type: RiscvOpType::Add,
                rd: result_reg.clone(), 
                rs1: base_reg, 
                rs2: index_reg,
            }));
            visitor.put_a_result(inst, result_reg.clone());
            Some(result_reg)
        }
        ValueKind::Load(load) => {
            if visitor.global_var_set.contains(&load.src()) {
                // 全局变量加载
                let local_reg = visitor.get_a_free_reg(HashSet::new());
                let global_name = visitor.serve_program.unwrap().borrow_value(load.src()).name().as_ref().unwrap()[1..].to_string();
                visitor.add_instr(Box::new(RiscvOpRegTagInstr {
                    op_type: RiscvOpType::La, 
                    rs: local_reg.clone(),
                    tag: global_name,
                }));
                visitor.add_instr(Box::new(RiscvLoadStoreInstr {
                    op_type: RiscvOpType::LoadWord,
                    rd: local_reg.clone(),
                    rs: local_reg.clone(),
                    imm: 0,
                }));
                visitor.put_a_result(inst, local_reg.clone());
                Some(local_reg)
            } else {
                match func_data.dfg().value(load.src()).kind() {
                    koopa::ir::ValueKind::GetElemPtr(_) | koopa::ir::ValueKind::GetPtr(_) => {
                        // 数组加载
                        let ptr_reg = generate_asm(load.src(), visitor, func_data).unwrap();
                        let result_reg = visitor.get_a_free_reg(HashSet::from([ptr_reg.clone()]));
                        visitor.add_instr(Box::new(RiscvLoadStoreInstr {
                            op_type: RiscvOpType::LoadWord,
                            rd: result_reg.clone(),
                            rs: ptr_reg,
                            imm: 0,
                        }));
                        visitor.put_a_result(inst, result_reg.clone());
                        Some(result_reg)
                    }
                    _ => {
                        let source_reg = generate_asm(load.src(), visitor, func_data).unwrap();
                        visitor.spill_reg(source_reg.clone());
                        visitor.put_a_result(inst, source_reg.clone());
                        Some(source_reg)
                    }
                }
            }
        }
        ValueKind::Store(store) => {
            match func_data.dfg().value(store.value()).kind() {
                koopa::ir::ValueKind::Aggregate(aggregate) => {
                    // 数组初始化
                    let base_reg = generate_asm(store.dest(), visitor, func_data).unwrap();
                    let mut int_vec: Vec<i32> = Vec::new();
                    let mut value_stack: Vec<koopa::ir::Value> = Vec::new();
                    for elem in aggregate.elems().iter().rev() {
                        value_stack.push(*elem);
                    }
                    while let Some(top_value) = value_stack.pop() {
                        match func_data.dfg().value(top_value).kind() {
                            koopa::ir::ValueKind::Integer(int) => {
                                int_vec.push(int.value() as i32);
                            }
                            koopa::ir::ValueKind::Aggregate(inner_aggregate) => {
                                for inner_elem in inner_aggregate.elems().iter().rev() {
                                    value_stack.push(*inner_elem);
                                }
                            }
                            _ => { panic!("not support aggregate value yet") }
                        }
                    }
                    let mut offset = 0;
                    let mut working_base_reg = base_reg.clone();
                    for int in int_vec {
                        visitor.add_instr(Box::new(RiscvOpRegImmInstr{
                            op_type: RiscvOpType::LoadImm,
                            reg: RiscvReg::T0,
                            imm: int,
                        }));
                        visitor.add_instr(Box::new(RiscvLoadStoreInstr{
                            op_type: RiscvOpType::StoreWord,
                            rs: base_reg.clone(),
                            rd: RiscvReg::T0,
                            imm: offset,
                        }));   
                        if offset + PTR_SIZE as i32 >= IMM_UPPER_BOUND {
                            if working_base_reg == base_reg {
                                working_base_reg = visitor.get_a_free_reg(HashSet::from([base_reg.clone()]))
                            }
                            visitor.add_instr(Box::new(RiscvOpRegRegImmInstr {
                                op_type: RiscvOpType::Addi,
                                rd: working_base_reg.clone(),
                                rs: working_base_reg.clone(),
                                imm: offset,
                            }));
                            offset = PTR_SIZE as i32;
                        } else {
                            offset += PTR_SIZE as i32;
                        }
                    }
                    None
                }
                _ => {
                    let source_reg = generate_asm(store.value(), visitor, func_data).unwrap();
                    if visitor.global_var_set.contains(&store.dest()) {
                        // 全局变量保存 
                        let global_name = visitor.serve_program.unwrap().borrow_value(store.dest()).name().as_ref().unwrap()[1..].to_string();
                        visitor.add_instr(Box::new(RiscvOpRegTagInstr {
                            op_type: RiscvOpType::La, 
                            rs: RiscvReg::T0,
                            tag: global_name,
                        }));
                        visitor.add_instr(Box::new(RiscvLoadStoreInstr {
                            op_type: RiscvOpType::StoreWord, 
                            rs: RiscvReg::T0,
                            rd: source_reg,
                            imm: 0,   
                        }));
                        None
                    } else {
                        match func_data.dfg().value(store.dest()).kind() {
                            koopa::ir::ValueKind::GetElemPtr(_) | koopa::ir::ValueKind::GetPtr(_) => {
                                // 数组保存
                                let ptr_reg = generate_asm(store.dest(), visitor, func_data).unwrap();
                                visitor.add_instr(Box::new(RiscvLoadStoreInstr {
                                    op_type: RiscvOpType::StoreWord,
                                    rs: ptr_reg,
                                    rd: source_reg,
                                    imm: 0,
                                }));
                                None
                            }
                            _ => {
                                let dest_reg = generate_asm(store.dest(), visitor, func_data).unwrap();
                                visitor.add_instr(Box::new(RiscvOpRegRegInstr{
                                    op_type: RiscvOpType::Move,
                                    reg1: dest_reg.clone(),
                                    reg2: source_reg.clone(),
                                }));
                                visitor.put_a_result(store.dest(), dest_reg.clone());
                                Some(dest_reg)
                            }
                        }
                        
                    }
                }
            }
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