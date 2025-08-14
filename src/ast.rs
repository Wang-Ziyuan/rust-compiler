use koopa::ir::{builder::{BasicBlockBuilder, LocalInstBuilder, ValueBuilder}, FunctionData, Type};

#[derive(Debug)]
pub struct CompUnit {
    pub func_def: FuncDef,
}

#[derive(Debug)]
pub struct FuncDef {
    pub func_type: FuncType,
    pub ident: String,
    pub block: Block,
}

#[derive(Debug)]
pub enum FuncType {
    Int,
    Void,
}

impl FuncType {
    fn get_koopa_type(&self) -> koopa::ir::Type {
        match self {
            FuncType::Int => Type::get_i32(),
            FuncType::Void => Type::get_unit(),
            _ => unreachable!(),
        }
    }
}

#[derive(Debug)]
pub struct Block {
    pub stmt: Stmt,
}

#[derive(Debug)]
pub struct Stmt {
    pub expr: Box<Expr>,
}

#[derive(Debug)]
pub struct Expr {
    pub l_or_expr: Box<LOrExpr>,
}

#[derive(Debug)]
pub enum PrimaryExpr {
    Expr(Box<Expr>),
    Num(i32),
}

#[derive(Debug, PartialEq)]
pub enum UnaryOp {
    Plus,
    Minus,
    Not,
}

#[derive(Debug, PartialEq)]
pub enum BinaryOpLevel1 {
    Mul,
    Div,
    Mod,
}

impl BinaryOpLevel1 {
    fn get_koopa_op_type(&self) -> koopa::ir::BinaryOp {
        match self {
            BinaryOpLevel1::Mul => koopa::ir::BinaryOp::Mul,
            BinaryOpLevel1::Div => koopa::ir::BinaryOp::Div,
            BinaryOpLevel1::Mod => koopa::ir::BinaryOp::Mod,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum BinaryOpLevel2 {
    Add,
    Sub,
}

impl BinaryOpLevel2 {
    fn get_koopa_op_type(&self) -> koopa::ir::BinaryOp {
        match self {
            BinaryOpLevel2::Add => koopa::ir::BinaryOp::Add,
            BinaryOpLevel2::Sub => koopa::ir::BinaryOp::Sub,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum RelOp {
    Less,
    Greater,
    Leq,
    Geq,
}

impl RelOp {
    fn get_koopa_op_type(&self) -> koopa::ir::BinaryOp {
        match self {
            RelOp::Less => koopa::ir::BinaryOp::Lt,
            RelOp::Greater => koopa::ir::BinaryOp::Gt,
            RelOp::Leq => koopa::ir::BinaryOp::Le,
            RelOp::Geq => koopa::ir::BinaryOp::Ge,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum EqOp {
    Eq,
    Neq,
}

impl EqOp {
    fn get_koopa_op_type(&self) -> koopa::ir::BinaryOp {
        match self {
            EqOp::Eq => koopa::ir::BinaryOp::Eq,
            EqOp::Neq => koopa::ir::BinaryOp::NotEq,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug)]
pub enum UnaryExpr {
    PrimaryExpr(Box<PrimaryExpr>),
    UnaryExpr(UnaryOp, Box<UnaryExpr>),
}

#[derive(Debug)]
pub enum MulExpr {
    UnaryExpr(Box<UnaryExpr>),
    MulExpr(Box<MulExpr>, BinaryOpLevel1, Box<UnaryExpr>),
}

#[derive(Debug)]
pub enum AddExpr {
    MulExpr(Box<MulExpr>),
    AddExpr(Box<AddExpr>, BinaryOpLevel2, Box<MulExpr>),
}

#[derive(Debug)]
pub enum RelExpr {
    AddExpr(Box<AddExpr>),
    RelExpr(Box<RelExpr>, RelOp, Box<AddExpr>),
}

#[derive(Debug)]
pub enum EqExpr {
    RelExpr(Box<RelExpr>),
    EqExpr(Box<EqExpr>, EqOp, Box<RelExpr>),
}

#[derive(Debug)]
pub enum LAndExpr {
    EqExpr(Box<EqExpr>),
    LAndExpr(Box<LAndExpr>, Box<EqExpr>),
}

#[derive(Debug)]
pub enum LOrExpr {
    LAndExpr(Box<LAndExpr>),
    LOrExpr(Box<LOrExpr>, Box<LAndExpr>),
}

#[derive(Debug)]
pub enum IRError {
    InvalidFuncType,
}

pub trait GenerateIR {
    fn generate_ir(&self) -> koopa::ir::Program;
}

impl GenerateIR for CompUnit {
    fn generate_ir(&self) -> koopa::ir::Program {
        let mut program = koopa::ir::Program::new();
        generate_ir_func_def(&self.func_def, &mut program);
        program
    }
}

fn add_instr(func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock, value: koopa::ir::Value) {
    let _ = func_data.layout_mut().bb_mut(*basic_block).insts_mut().push_key_back(value);
}

fn generate_ir_func_def(func_def: &FuncDef, program: &mut koopa::ir::Program) {
    let func = program.new_func(FunctionData::new(
        format!("@{}", func_def.ident),
        vec![],
        func_def.func_type.get_koopa_type()));
    let mut func_data = program.func_mut(func);
    generate_ir_block(&func_def.block, &mut func_data);
}

fn generate_ir_block(block: &Block, func_data: &mut FunctionData) -> koopa::ir::BasicBlock {
    let mut entry = func_data.dfg_mut().new_bb().basic_block(Some("%entry".into()));
    let _ = func_data.layout_mut().bbs_mut().push_key_back(entry);
    generate_ir_stmt(&block.stmt, func_data,  &mut entry);
    entry
}

fn generate_ir_stmt(stmt: &Stmt, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock) 
    -> koopa::ir::Value {
    let ans = generate_ir_expr(&stmt.expr, func_data, basic_block);
    let ret = func_data.dfg_mut().new_value().ret(Some(ans));
    add_instr(func_data, basic_block, ret);
    ret
}

fn generate_ir_expr(expr: &Expr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock) 
    -> koopa::ir::Value {
    generate_ir_lor_expr(&expr.l_or_expr, func_data, basic_block)
}

fn generate_ir_mul_expr(mul_expr: &MulExpr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock)
    -> koopa::ir::Value {
    match mul_expr {
        MulExpr::UnaryExpr(unary_expr) => {
            generate_ir_unary_expr(unary_expr, func_data, basic_block)
        }
        MulExpr::MulExpr(mul_expr,binary_op , unary_expr ) => {
            let right_value = generate_ir_unary_expr(unary_expr, func_data, basic_block);
            let left_value = generate_ir_mul_expr(mul_expr, func_data, basic_block);
            let op_value = func_data.dfg_mut().new_value(). 
                binary(binary_op.get_koopa_op_type(), left_value, right_value);
            add_instr(func_data, basic_block, op_value);
            op_value
        }
    }
}

fn generate_ir_add_expr(add_expr: &AddExpr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock)
    -> koopa::ir::Value {
    match add_expr {
        AddExpr::MulExpr(mul_expr) => {
            generate_ir_mul_expr(mul_expr, func_data, basic_block)
        }
        AddExpr::AddExpr(add_expr, binary_op, mul_expr) => {
            let right_value = generate_ir_mul_expr(mul_expr, func_data, basic_block);
            let left_value = generate_ir_add_expr(add_expr, func_data, basic_block);
            let op_value = func_data.dfg_mut().new_value(). 
                binary(binary_op.get_koopa_op_type(), left_value, right_value);
            add_instr(func_data, basic_block, op_value);
            op_value
        }
    }
}

fn generate_ir_rel_expr(rel_expr: &RelExpr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock)
    -> koopa::ir::Value {
    match rel_expr {
        RelExpr::AddExpr(add_expr) => {
            generate_ir_add_expr(add_expr, func_data, basic_block)
        }
        RelExpr::RelExpr(rel_expr, rel_op, add_expr) => {
            let right_value = generate_ir_add_expr(add_expr, func_data, basic_block);
            let left_value = generate_ir_rel_expr(rel_expr, func_data, basic_block);
            let op_value = func_data.dfg_mut().new_value(). 
                binary(rel_op.get_koopa_op_type(), left_value, right_value);
            add_instr(func_data, basic_block, op_value);
            op_value
        }
    }
}

fn generate_ir_eq_expr(eq_expr: &EqExpr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock)
    -> koopa::ir::Value {
    match eq_expr {
        EqExpr::RelExpr(rel_expr) => {
            generate_ir_rel_expr(rel_expr, func_data, basic_block)
        }
        EqExpr::EqExpr(eq_expr, eq_op, rel_expr) => {
            let right_value = generate_ir_rel_expr(rel_expr, func_data, basic_block);
            let left_value = generate_ir_eq_expr(eq_expr, func_data, basic_block);
            let op_value = func_data.dfg_mut().new_value(). 
                binary(eq_op.get_koopa_op_type(), left_value, right_value);
            add_instr(func_data, basic_block, op_value);
            op_value
        }
    }
}

fn generate_ir_land_expr(land_expr: &LAndExpr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock)
    -> koopa::ir::Value {
    match land_expr {
        LAndExpr::EqExpr(eq_expr) => {
            generate_ir_eq_expr(eq_expr, func_data, basic_block)
        }
        LAndExpr::LAndExpr(land_expr, eq_expr) => {
            let zero = func_data.dfg_mut().new_value().integer(0);
            let right_value = generate_ir_eq_expr(eq_expr, func_data, basic_block);
            let right_logit = func_data.dfg_mut().new_value().
                binary(koopa::ir::BinaryOp::NotEq, right_value, zero);
            add_instr(func_data, basic_block, right_logit);
            let left_value = generate_ir_land_expr(land_expr, func_data, basic_block);
            let left_logit = func_data.dfg_mut().new_value().
                binary(koopa::ir::BinaryOp::NotEq, left_value, zero);
            add_instr(func_data, basic_block, left_logit);
            let op_value = func_data.dfg_mut().new_value(). 
                binary(koopa::ir::BinaryOp::And, left_logit, right_logit);
            add_instr(func_data, basic_block, op_value);
            op_value
        }
    }
}

fn generate_ir_lor_expr(lor_expr: &LOrExpr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock)
    -> koopa::ir::Value {
    match lor_expr {
        LOrExpr::LAndExpr(land_expr) => {
            generate_ir_land_expr(land_expr, func_data, basic_block)
        }
        LOrExpr::LOrExpr(lor_expr, land_expr) => {
            let zero = func_data.dfg_mut().new_value().integer(0);
            let right_value = generate_ir_land_expr(land_expr, func_data, basic_block);
            let right_logit = func_data.dfg_mut().new_value().
                binary(koopa::ir::BinaryOp::NotEq, right_value, zero);
            add_instr(func_data, basic_block, right_logit);
            let left_value = generate_ir_lor_expr(lor_expr, func_data, basic_block);
            let left_logit = func_data.dfg_mut().new_value().
                binary(koopa::ir::BinaryOp::NotEq, left_value, zero);
            add_instr(func_data, basic_block, left_logit);
            let op_value = func_data.dfg_mut().new_value(). 
                binary(koopa::ir::BinaryOp::Or, left_logit, right_logit);
            add_instr(func_data, basic_block, op_value);
            op_value
        }
    }
}

fn generate_ir_unary_expr(unary_expr: &UnaryExpr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock)
    -> koopa::ir::Value {
    match unary_expr {
        UnaryExpr::PrimaryExpr(primary_expr) => {
            generate_ir_primary_expr(primary_expr, func_data, basic_block)
        }
        UnaryExpr::UnaryExpr(unary_op, unary_expr) => {
            let right_value = generate_ir_unary_expr(unary_expr, func_data, basic_block);
            let zero = func_data.dfg_mut().new_value().integer(0);
            let op_value = match unary_op {
                UnaryOp::Plus => right_value,
                UnaryOp::Minus => func_data.dfg_mut().new_value().binary(koopa::ir::BinaryOp::Sub, zero, right_value),
                UnaryOp::Not => func_data.dfg_mut().new_value().binary(koopa::ir::BinaryOp::Eq, zero, right_value),
                _ => unreachable!(),
            };
            if (*unary_op) != UnaryOp::Plus {
                add_instr(func_data, basic_block, op_value);
            }
            op_value
        } 
        _ => unreachable!(),
    }
}

fn generate_ir_primary_expr(primary_expr: &PrimaryExpr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock)
    -> koopa::ir::Value {
    match primary_expr { 
        PrimaryExpr::Expr(expr) => {
            generate_ir_expr(expr, func_data, basic_block)
        }
        PrimaryExpr::Num(num) => {
            func_data.dfg_mut().new_value().integer(*num)
        }
    }
}