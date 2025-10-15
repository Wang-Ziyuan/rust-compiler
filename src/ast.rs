use koopa::ir::{FunctionData, Type, builder::{BasicBlockBuilder, GlobalInstBuilder, LocalInstBuilder, ValueBuilder}};
use std::collections::HashMap;
use crate::sysy_decl::*;

#[derive(Debug)]
pub struct CompUnit {
    pub func_defs: Vec<FuncDef>,
    pub global_var_defs: Vec<Decl>,
}

pub enum CompUnitItem {
    FuncDef(FuncDef),
    Decl(Decl),
}

#[derive(Debug)]
pub struct FuncDef {
    pub func_type: AstType,
    pub ident: String,
    pub func_params: FuncFParams,
    pub block: Block,
}

#[derive(Debug)]
pub struct FuncFParams {
    pub params: Vec<FuncFParam>,
}

#[derive(Debug)]
pub struct FuncFParam {
    pub base_type: AstType,
    pub ident: String,
}

#[derive(Debug, PartialEq)]
pub enum AstType {
    Int,
    Void,
}

impl AstType {
    fn to_koopa_type(&self) -> koopa::ir::Type {
        match self {
            AstType::Int => Type::get_i32(),
            AstType::Void => Type::get_unit(),
            _ => unreachable!(),
        }
    }
}

#[derive(Debug)]
pub struct Block {
    pub block_items: Vec<BlockItem>,
}

#[derive(Debug)]
pub enum BlockItem {
    Decl(Decl),
    Stmt(Stmt),
}

#[derive(Debug)]
pub enum Decl {
    ConstDecl(ConstDecl),
    VarDecl(VarDecl),
}

#[derive(Debug)]
pub struct ConstDecl {
    pub base_type: AstType,
    pub const_defs: Vec<ConstDef>,
}

#[derive(Debug)]
pub struct ConstDef {
    pub ident: String,
    pub const_init_val: ConstInitVal,
    pub array_size_expr: Option<Box<ConstExpr>>,
}

#[derive(Debug)]
pub enum ConstInitVal {
    SingleConstExpr(Box<ConstExpr>),
    ArrayConstExpr(Vec<Box<ConstExpr>>),
}

#[derive(Debug)]
pub struct ConstExpr {
    pub expr: Box<Expr>,
}

#[derive(Debug)]
pub struct VarDecl {
    pub base_type: AstType,
    pub var_defs: Vec<VarDef>,
}

#[derive(Debug)]
pub enum VarDef {
    Ident(String, Option<Box<ConstExpr>>),
    IdentWithInit(String, InitVal, Option<Box<ConstExpr>>), 
}

#[derive(Debug)]
pub enum InitVal {
    SingleExpr(Box<Expr>),
    ArrayExpr(Vec<Box<Expr>>),
}

#[derive(Debug)]
pub enum Stmt {
    ReturnStmt(Box<Expr>),
    AssignStmt(LVal, Box<Expr>),
    BlockStmt(Box<Block>),
    ExprStmt(Box<Expr>),
    EmptyStmt,
    IfStmt(Box<Expr>, Box<Stmt>, Option<Box<Stmt>>),
    WhileStmt(Box<Expr>, Box<Stmt>),
    BreakStmt,
    ContinueStmt,
}

#[derive(Debug)]
pub struct Expr {
    pub l_or_expr: Box<LOrExpr>,
}

#[derive(Debug)]
pub struct LVal {
    pub ident: String,
    pub array_index_expr: Option<Box<Expr>>,
}

#[derive(Debug)]
pub enum PrimaryExpr {
    Expr(Box<Expr>),
    Num(i32),
    LVal(LVal),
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
    FuncCallExpr(String, FuncRParams),
}

#[derive(Debug)]
pub struct FuncRParams {
    pub params: Vec<Box<Expr>>,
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

#[derive(Debug, Clone)]
struct FunctionInfo {
    function: koopa::ir::Function,
    ret_type: koopa::ir::Type,
}

struct AstVisitor {
    pub var_table: Vec<HashMap<String, VarTableItem>>,
    pub variable_koopa_table: Vec<HashMap<String, koopa::ir::Value>>,
    pub array_table: Vec<HashMap<String, ArrayTableItem>>,
    pub table_index: usize,
    pub basic_block_cnt: u32,
    pub loop_table: Vec<LoopInfo>,
    pub global_func_table: HashMap<String, FunctionInfo>,
    pub global_var_table: HashMap<String, VarTableItem>,
    pub global_array_table: HashMap<String, ArrayTableItem>,
    pub global_variable_koopa_table: HashMap<String, koopa::ir::Value>,
}

impl AstVisitor { 
    fn new() -> Self {
        AstVisitor {
            var_table: Vec::new(),
            variable_koopa_table: Vec::new(),
            array_table: Vec::new(),
            table_index: 0,
            basic_block_cnt: 0,
            loop_table: Vec::new(),
            global_func_table: HashMap::new(),
            global_var_table: HashMap::new(),
            global_array_table: HashMap::new(),
            global_variable_koopa_table: HashMap::new(),
        }
    }

    fn local_clear(&mut self) {
        self.var_table.clear();
        self.variable_koopa_table.clear();
        self.array_table.clear();
        self.table_index = 0;
        self.basic_block_cnt = 0;
        self.loop_table.clear();
    }

    fn get_basic_block_name(&mut self, name: Option<&str>) -> String {
        self.basic_block_cnt += 1;
        if self.basic_block_cnt == 1 {
            "%entry".to_string()
        } else {
            if let Some(name) = name {
                format!("%{}{}", name, self.basic_block_cnt)
            } else {
                format!("%bb{}", self.basic_block_cnt)
            }
        }
    }

    fn enter_block(&mut self) {
        self.table_index += 1;
        self.var_table.push(HashMap::new());
        self.array_table.push(HashMap::new());
        self.variable_koopa_table.push(HashMap::new());
    }

    fn exit_block(&mut self) {
        self.table_index -= 1;
        self.var_table.pop();
        self.array_table.pop();
        self.variable_koopa_table.pop();
    }

    fn enter_while(&mut self, loop_entry: koopa::ir::BasicBlock, loop_exit: koopa::ir::BasicBlock) {
        self.loop_table.push(LoopInfo { loop_entry, loop_exit });
    }

    fn exit_while(&mut self) {
        self.loop_table.pop();
    }

    fn get_function(&self, name: &str) -> Option<FunctionInfo> {
        self.global_func_table.get(name).cloned()
    }

    fn get_var_type(&self, ident: &str) -> Option<VType> {
        for var_table in self.var_table.iter().rev() {
            match var_table.get(ident) {
                Some(VarTableItem { value_type,.. }) => {
                    return Some(value_type.clone());
                }
                _ => {},
            }
        }  
        if let Some(VarTableItem { value_type,..}) = self.global_var_table.get(ident) {
            return Some(value_type.clone());
        }
        None
    }

    fn get_var_value(&self, ident: &str) -> Option<i32> {
        for var_table in self.var_table.iter().rev() {
            match var_table.get(ident) {
                Some(VarTableItem { value_type: VType::ConstVal, num }) => {
                    return Some(*num);
                }
                Some(VarTableItem { value_type: VType::VarVal, num }) => {
                    return Some(*num);
                }
                Some(VarTableItem { value_type: VType::VarValUninit,.. }) => {
                    return None;
                }
                _ => {},
            }
        }
        if let Some(VarTableItem { value_type, num}) = self.global_var_table.get(ident) {
            return Some(*num);
        }
        None
    }

    fn add_var_value(&mut self, ident: &str, value: i32, value_type: VType, block_tag: Option<usize>) {
        if let Some(block_index) = block_tag {
            self.var_table[block_index].insert(ident.to_string(), VarTableItem { value_type, num: value });
        } else {
            self.var_table[self.table_index - 1].insert(ident.to_string(), VarTableItem { value_type, num: value });
        }
    }

    fn add_array_value(&mut self, ident: &str, array_nums: Vec<i32>, value_type: VType, block_tag: Option<usize>) {
        if let Some(block_index) = block_tag {
            self.array_table[block_index].insert(ident.to_string(), ArrayTableItem { value_type, array_nums });
        } else {
            self.array_table[self.table_index - 1].insert(ident.to_string(), ArrayTableItem { value_type, array_nums });
        }
    }

    fn def_var(&mut self, ident: &str) {
        self.add_var_value(ident, -1, VType::VarValUninit, None);
    }

    fn def_function(&mut self, name: &str, function: koopa::ir::Function, ret_type: koopa::ir::Type) {
        self.global_func_table.insert(name.to_string(), FunctionInfo { function, ret_type });
    }

    fn combine_var_koopa_value(&mut self, ident:&str, koopa_value: koopa::ir::Value) {
        self.variable_koopa_table[self.table_index - 1].insert(ident.to_string(), koopa_value);
    }

    fn get_var_koopa_value(&self, ident: &str) -> Option<(koopa::ir::Value, usize)> {
        for i in (0..self.table_index).rev() {
            if let Some(v) = self.variable_koopa_table[i].get(ident) {
                return Some((v.clone(), i));
            }
        }
        if let Some(v) = self.global_variable_koopa_table.get(ident) {
            return Some((v.clone(), self.table_index + 1));
        }
        None
    }
}

struct VarTableItem {
    pub value_type: VType,
    pub num: i32,
}

struct ArrayTableItem {
    pub value_type: VType,
    pub array_nums: Vec<i32>,
}

#[derive(Debug, Clone)]
enum VType {
    ConstVal,
    VarVal,
    VarValUninit,
}

struct LoopInfo {
    pub loop_entry: koopa::ir::BasicBlock,
    pub loop_exit: koopa::ir::BasicBlock,
}

impl GenerateIR for CompUnit {
    fn generate_ir(&self) -> koopa::ir::Program {
        let mut program = koopa::ir::Program::new();
        let mut visitor = AstVisitor::new();
        // 预先声明所有SysY库函数
        SYSY_FUNCTIONS.with(|sysy_functions| {
            for sysy_decl in sysy_functions.iter() {
                let sysy_func = program.new_func(FunctionData::new_decl(
                    format!("@{}", sysy_decl.name.clone()),
                    sysy_decl.params.clone(),
                    sysy_decl.ret_type.clone()
                ));
                visitor.def_function(sysy_decl.name.as_str(), sysy_func, sysy_decl.ret_type.clone());
            }
        });
        for global_decl in &self.global_var_defs {
            match global_decl {
                Decl::ConstDecl(const_decl) => {
                    for const_def in &const_decl.const_defs {
                        let const_var_name = const_def.ident.clone();
                        if let Some(array_size_expr) = &const_def.array_size_expr {
                            let array_size = array_size_expr.compute_expr_val(&mut visitor) as usize;
                            match &const_def.const_init_val {
                                ConstInitVal::SingleConstExpr(_) => {
                                    panic!("use expr to init global const array");
                                }
                                ConstInitVal::ArrayConstExpr(array_expr_vec) => {
                                    let mut array_nums = vec![0; array_size];
                                    for (i, expr) in array_expr_vec.iter().enumerate() {
                                        array_nums[i] = expr.compute_expr_val(&mut visitor);
                                    }
                                    visitor.global_array_table.insert(const_var_name.clone(), ArrayTableItem { value_type: VType::ConstVal, array_nums: array_nums.clone() });
                                    let array_elems: Vec<koopa::ir::Value> = array_nums.iter().map(|num| program.new_value().integer(*num)).collect();
                                    let array_elems_value = program.new_value().aggregate(array_elems);
                                    let const_var_value = program.new_value().global_alloc(array_elems_value);
                                    visitor.global_variable_koopa_table.insert(const_var_name.clone(), const_var_value);
                                    program.set_value_name(const_var_value, Some(format!("@{}", const_var_name)));
                                }
                            }
                        } else {
                            match &const_def.const_init_val {
                                ConstInitVal::SingleConstExpr(const_expr) => {
                                    let const_var_value = const_expr.compute_expr_val(&mut visitor);
                                    visitor.global_var_table.insert(const_var_name, VarTableItem { value_type: VType::ConstVal, num: const_var_value });
                                }
                                ConstInitVal::ArrayConstExpr(_) => {
                                    panic!("use array expr to init global const variable");
                                }
                            }
                            
                        }
                    }
                }
                Decl::VarDecl(var_decl) => {
                    let basic_type = var_decl.base_type.to_koopa_type();
                    for var_def in &var_decl.var_defs {
                        let var_value;
                        let var_name;
                        match var_def {
                            VarDef::Ident(ident, const_expr_option) => {
                                var_name = ident.clone();
                                if let Some(const_expr) = const_expr_option {
                                    let array_size = const_expr.compute_expr_val(&mut visitor) as usize;            
                                    visitor.global_array_table.insert(ident.clone(), ArrayTableItem { value_type: VType::VarVal, array_nums: vec![0; array_size] });
                                    var_value = program.new_value().zero_init(Type::get_array(basic_type.clone(), array_size));
                                } else {
                                    visitor.global_var_table.insert(ident.clone(), VarTableItem { value_type: VType::VarVal, num: 0 });
                                    var_value = program.new_value().zero_init(basic_type.clone());
                                }
                            }
                            VarDef::IdentWithInit(ident, init_val, const_expr_option) => {
                                var_name = ident.clone();
                                if let Some(const_expr) = const_expr_option {
                                    if let InitVal::ArrayExpr(array_expr_vec) = init_val {
                                        let array_size = const_expr.compute_expr_val(&mut visitor) as usize;
                                        let mut array_nums = vec![0; array_size];
                                        for (i, expr) in array_expr_vec.iter().enumerate() {
                                            array_nums[i] = expr.compute_expr_val(&mut visitor);
                                        }
                                        visitor.global_array_table.insert(ident.clone(), ArrayTableItem { value_type: VType::VarVal, array_nums: array_nums.clone() });
                                        let array_elems: Vec<koopa::ir::Value> = array_nums.iter().map(|num| program.new_value().integer(*num)).collect();
                                        var_value = program.new_value().aggregate(array_elems);
                                    } else {
                                        panic!("use expr to init global array");
                                    }
                                } else {
                                    if let InitVal::SingleExpr(init_expr) = init_val {
                                        let init_value = init_expr.compute_expr_val(&mut visitor);
                                        visitor.global_var_table.insert(ident.clone(), VarTableItem { value_type: VType::VarVal, num: init_value });
                                        var_value = program.new_value().integer(init_value);
                                    } else {
                                        panic!("use array expr to init global var");
                                    }
                                }
                            }
                        }
                        let global_value = program.new_value().global_alloc(var_value);
                        visitor.global_variable_koopa_table.insert(var_name.clone(), global_value);
                        program.set_value_name(global_value, Some(format!("@{}", var_name)));
                    }           
                }
            }
        }
        for func_def in &self.func_defs {
            generate_ir_func_def(func_def, &mut program, &mut visitor);
            visitor.local_clear();
        }
        program
    }
}

fn add_instr(func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock, value: koopa::ir::Value) {
    let _ = func_data.layout_mut().bb_mut(*basic_block).insts_mut().push_key_back(value);
}

fn add_basic_block(func_data: &mut FunctionData, basic_block: &koopa::ir::BasicBlock) {
    let _ = func_data.layout_mut().bbs_mut().push_key_back(*basic_block);
}

fn generate_ir_func_def(func_def: &FuncDef, program: &mut koopa::ir::Program, visitor: &mut AstVisitor) {
    let params_type: Vec<Type> = func_def.func_params.params.iter().map(|param| param.base_type.to_koopa_type()).collect();
    let func = program.new_func(FunctionData::new(
        format!("@{}", func_def.ident),
        params_type.clone(),
        func_def.func_type.to_koopa_type()));
    visitor.def_function(func_def.ident.as_str(), func.clone(), func_def.func_type.to_koopa_type());
    let mut func_data = program.func_mut(func);
    let mut entry = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(None)));
    add_basic_block(&mut func_data, &mut entry);
    visitor.enter_block();
    for i in 0..params_type.len() {
        let param = &func_def.func_params.params[i];
        visitor.add_var_value(param.ident.as_str(), i as i32, VType::VarVal, None);
        let func_param = func_data.params()[i];
        visitor.combine_var_koopa_value(param.ident.as_str(), func_param);
    }
    let func_value = generate_ir_block(&func_def.block, &mut func_data, &mut entry, visitor);
    if func_value.is_none() {
        let ret_value = func_data.dfg_mut().new_value().ret(None);
        add_instr(&mut func_data, &mut entry, ret_value);
    }
    visitor.exit_block();
}

fn generate_ir_block(block: &Block, func_data: &mut FunctionData,
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor) -> Option<koopa::ir::Value> {
    let mut block_value = None;
    for block_item in &block.block_items {
        match block_item {
            BlockItem::Decl(decl) => {
                generate_ir_decl(decl, func_data, basic_block, visitor);
            }
            BlockItem::Stmt(stmt) => {
                block_value = generate_ir_stmt(stmt, func_data, basic_block, visitor);
                match stmt {
                    Stmt::ReturnStmt(_) | Stmt::BreakStmt | Stmt::ContinueStmt => { break; }
                    _ => {},
                }
            }
        }
    }
    block_value
}

fn generate_ir_decl(decl: &Decl, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor) {
    match decl {
        Decl::ConstDecl(const_decl) => {
            generate_ir_const_decl(const_decl, func_data, basic_block, visitor)
        }
        Decl::VarDecl(var_decl) => {
            generate_ir_var_decl(var_decl, func_data, basic_block, visitor)
        }
    }
}

fn generate_ir_const_decl(const_decl: &ConstDecl, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor) {
    for const_def in &const_decl.const_defs {
        generate_ir_const_def(const_def, func_data, basic_block, visitor);
    }
}

fn generate_ir_const_def(const_def: &ConstDef, _func_data: &mut FunctionData, _basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor) {
    let const_var_name = const_def.ident.clone();
    if let Some(array_size_expr) = &const_def.array_size_expr {
        match &const_def.const_init_val {
            ConstInitVal::SingleConstExpr(_) => {
                panic!("use expr to init const array");
            }
            ConstInitVal::ArrayConstExpr(array_expr_vec) => {
                let array_size = array_size_expr.compute_expr_val(visitor) as usize;
                let mut array_nums = vec![0; array_size];
                for (i, expr) in array_expr_vec.iter().enumerate() {
                    array_nums[i] = expr.compute_expr_val(visitor);
                }
                visitor.add_array_value(&const_var_name, array_nums, VType::ConstVal, None);
            }
        }
    } else {
        match &const_def.const_init_val {
            ConstInitVal::SingleConstExpr(const_expr) => {          
                let const_var_value = const_expr.compute_expr_val(visitor);
                visitor.add_var_value(&const_var_name, const_var_value, VType::ConstVal, None);
            }
            ConstInitVal::ArrayConstExpr(_) => {
                panic!("use array expr to init const variable");
            }
        }
        
    }
}

fn generate_ir_var_decl(var_decl: &VarDecl, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor) {
    let basic_type = var_decl.base_type.to_koopa_type();
    for var_def in &var_decl.var_defs {
        generate_ir_var_def(var_def, func_data, basic_block, visitor, basic_type.clone());
    }
}

fn generate_ir_var_def(var_def: &VarDef, func_data: &mut FunctionData, 
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor,
    basic_type: koopa::ir::Type) {
    match var_def {
        VarDef::Ident(ident, const_expr_option) => {
            if let Some(const_expr) = const_expr_option {
                let array_size = const_expr.compute_expr_val(visitor) as usize;
                visitor.add_array_value(ident, vec![0; array_size], VType::VarValUninit, None);
                let def_value = func_data.dfg_mut().new_value().alloc(Type::get_array(basic_type.clone(), array_size));
                add_instr(func_data, basic_block, def_value);
                visitor.combine_var_koopa_value(ident, def_value);
            } else {
                visitor.def_var(ident);
                let def_value = func_data.dfg_mut().new_value().alloc(basic_type);
                add_instr(func_data, basic_block, def_value);
                visitor.combine_var_koopa_value(ident, def_value);
            }
        }
        VarDef::IdentWithInit(ident, init_val, const_expr_option) => {
            if let Some(const_expr) = const_expr_option {
                if let InitVal::ArrayExpr(array_expr_vec) = init_val {
                    let array_size = const_expr.compute_expr_val(visitor) as usize;
                    let mut array_elems: Vec<koopa::ir::Value> = array_expr_vec.iter().map(|expr| generate_ir_expr(expr, func_data, basic_block, visitor).unwrap()).collect();
                    if array_elems.len() < array_size {
                        array_elems.resize(array_size, func_data.dfg_mut().new_value().integer(0));
                    }
                    let array_elems_value = func_data.dfg_mut().new_value().aggregate(array_elems);
                    let def_value = func_data.dfg_mut().new_value().alloc(Type::get_array(basic_type.clone(), array_size));
                    add_instr(func_data, basic_block, def_value);
                    let store_value = func_data.dfg_mut().new_value().store(array_elems_value, def_value);
                    add_instr(func_data, basic_block, store_value);
                    visitor.add_array_value(ident, vec![0; array_size], VType::VarVal, None);
                    visitor.combine_var_koopa_value(ident, def_value);
                } else {
                    panic!("use expr to init array");
                }
            } else {
                if let InitVal::SingleExpr(init_expr) = init_val {
                    let def_value = func_data.dfg_mut().new_value().alloc(basic_type);
                    add_instr(func_data, basic_block, def_value);
                    let init_value = generate_ir_expr(&init_expr, func_data, basic_block, visitor).unwrap();
                    let store_value = func_data.dfg_mut().new_value().store(init_value, def_value);
                    add_instr(func_data, basic_block, store_value);
                    visitor.add_var_value(ident, -1, VType::VarVal, None);
                    visitor.combine_var_koopa_value(ident, def_value);
                } else {
                    panic!("use array expr to init var");
                }
            }
        }
    }
}

fn generate_ir_stmt(stmt: &Stmt, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor) 
    -> Option<koopa::ir::Value> {
    match stmt {
        Stmt::ReturnStmt(expr) => {
            let ans = generate_ir_expr(expr, func_data, basic_block, visitor).unwrap();
            let ret = func_data.dfg_mut().new_value().ret(Some(ans));
            add_instr(func_data, basic_block, ret);
            Some(ret)
        }
        Stmt::AssignStmt(lval, expr) => {
            let expr_value = generate_ir_expr(expr, func_data, basic_block, visitor).unwrap();
            if let Some(index_expr) = &lval.array_index_expr {
                let index_expr_value = generate_ir_expr(index_expr, func_data, basic_block, visitor).unwrap();
                let (lval_value, _block_index) = visitor.get_var_koopa_value(lval.ident.as_str()).unwrap();
                let array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(lval_value, index_expr_value);
                add_instr(func_data, basic_block, array_elem_value);
                let assign = func_data.dfg_mut().new_value().store(expr_value, array_elem_value);
                add_instr(func_data, basic_block, assign);
            } else {
                let (lval_value, _block_index) = visitor.get_var_koopa_value(lval.ident.as_str()).unwrap();
                let assign = func_data.dfg_mut().new_value().store(expr_value, lval_value);
                add_instr(func_data, basic_block, assign);
            }
            None
        }
        Stmt::EmptyStmt => { None }
        Stmt::BlockStmt(block) => {
            visitor.enter_block();
            let ret_value = generate_ir_block(block, func_data, basic_block, visitor);
            visitor.exit_block();
            ret_value
        }
        Stmt::ExprStmt(expr) => {
            generate_ir_expr(expr, func_data, basic_block, visitor)
        }
        Stmt::IfStmt(expr, then_stmt, else_stmt_adapter) => {
            let expr_value = generate_ir_expr(expr, func_data, basic_block, visitor).unwrap();
            let mut then_bb = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("then"))));
            let finish_bb = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("endif"))));
            add_basic_block(func_data, &then_bb);
            add_basic_block(func_data, &finish_bb);
            if let Some(else_stmt) = else_stmt_adapter {
                let mut else_bb = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("else"))));
                let if_br = func_data.dfg_mut().new_value().branch(expr_value, then_bb, else_bb);
                add_instr(func_data, basic_block, if_br);
                add_basic_block(func_data, &else_bb);   
                if generate_ir_stmt(else_stmt, func_data, &mut else_bb, visitor).is_none() {        
                    let else_jump = func_data.dfg_mut().new_value().jump(finish_bb);      
                    add_instr(func_data, &mut else_bb, else_jump);
                }    
            } else {
                let if_br = func_data.dfg_mut().new_value().branch(expr_value, then_bb, finish_bb);
                add_instr(func_data, basic_block, if_br);
            }
            if generate_ir_stmt(then_stmt, func_data, &mut then_bb, visitor).is_none() {
                let then_jump = func_data.dfg_mut().new_value().jump(finish_bb);
                add_instr(func_data, &mut then_bb, then_jump);
            }
            *basic_block = finish_bb;
            None
        }
        Stmt::WhileStmt(expr, while_stmt) => {
            let mut while_entry = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("while_entry"))));
            let mut while_body = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("while_body"))));
            let while_finish = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("while_finish"))));
            add_basic_block(func_data, &while_entry);
            add_basic_block(func_data, &while_body);
            add_basic_block(func_data, &while_finish);
            visitor.enter_while(while_entry, while_finish);
            let jump_to_entry = func_data.dfg_mut().new_value().jump(while_entry);
            add_instr(func_data, basic_block, jump_to_entry);
            let expr_value = generate_ir_expr(expr, func_data, &mut while_entry, visitor).unwrap();
            let while_br = func_data.dfg_mut().new_value().branch(expr_value, while_body, while_finish);
            add_instr(func_data, &mut while_entry, while_br);
            let while_body_value = generate_ir_stmt(while_stmt, func_data, &mut while_body, visitor);
            if while_body_value.is_none() {
                let while_body_jump = func_data.dfg_mut().new_value().jump(visitor.loop_table.last().unwrap().loop_entry);
                add_instr(func_data, &mut while_body, while_body_jump);
            }
            visitor.exit_while();
            *basic_block = while_finish;
            None
        }
        Stmt::BreakStmt => {
            let jump_target = visitor.loop_table.last().unwrap().loop_exit;
            let jump_value = func_data.dfg_mut().new_value().jump(jump_target);
            add_instr(func_data, basic_block, jump_value);
            Some(jump_value)
        }
        Stmt::ContinueStmt => {
            let jump_target = visitor.loop_table.last().unwrap().loop_entry;
            let jump_value = func_data.dfg_mut().new_value().jump(jump_target);
            add_instr(func_data, basic_block, jump_value);
            Some(jump_value)
        }
    }
   
}

fn generate_ir_expr(expr: &Expr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor) 
    -> Option<koopa::ir::Value> {
    generate_ir_lor_expr(&expr.l_or_expr, func_data, basic_block, visitor)
}

fn generate_ir_mul_expr(mul_expr: &MulExpr, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor)
    -> Option<koopa::ir::Value> {
    match mul_expr {
        MulExpr::UnaryExpr(unary_expr) => {
            generate_ir_unary_expr(unary_expr, func_data, basic_block, visitor)
        }
        MulExpr::MulExpr(mul_expr,binary_op , unary_expr ) => {
            let right_value = generate_ir_unary_expr(unary_expr, func_data, basic_block, visitor).unwrap();
            let left_value = generate_ir_mul_expr(mul_expr, func_data, basic_block, visitor).unwrap();
            let op_value = func_data.dfg_mut().new_value(). 
                binary(binary_op.get_koopa_op_type(), left_value, right_value);
            add_instr(func_data, basic_block, op_value);
            Some(op_value)
        }
    }
}

fn generate_ir_add_expr(add_expr: &AddExpr, func_data: &mut FunctionData, 
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor)
    -> Option<koopa::ir::Value> {
    match add_expr {
        AddExpr::MulExpr(mul_expr) => {
            generate_ir_mul_expr(mul_expr, func_data, basic_block, visitor)
        }
        AddExpr::AddExpr(add_expr, binary_op, mul_expr) => {
            let right_value = generate_ir_mul_expr(mul_expr, func_data, basic_block, visitor).unwrap();
            let left_value = generate_ir_add_expr(add_expr, func_data, basic_block, visitor).unwrap();
            let op_value = func_data.dfg_mut().new_value(). 
                binary(binary_op.get_koopa_op_type(), left_value, right_value);
            add_instr(func_data, basic_block, op_value);
            Some(op_value)
        }
    }
}

fn generate_ir_rel_expr(rel_expr: &RelExpr, func_data: &mut FunctionData,
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor)
    -> Option<koopa::ir::Value> {
    match rel_expr {
        RelExpr::AddExpr(add_expr) => {
            generate_ir_add_expr(add_expr, func_data, basic_block, visitor)
        }
        RelExpr::RelExpr(rel_expr, rel_op, add_expr) => {
            let right_value = generate_ir_add_expr(add_expr, func_data, basic_block, visitor).unwrap();
            let left_value = generate_ir_rel_expr(rel_expr, func_data, basic_block, visitor).unwrap();
            let op_value = func_data.dfg_mut().new_value(). 
                binary(rel_op.get_koopa_op_type(), left_value, right_value);
            add_instr(func_data, basic_block, op_value);
            Some(op_value)
        }
    }
}

fn generate_ir_eq_expr(eq_expr: &EqExpr, func_data: &mut FunctionData,
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor)
    -> Option<koopa::ir::Value> {
    match eq_expr {
        EqExpr::RelExpr(rel_expr) => {
            generate_ir_rel_expr(rel_expr, func_data, basic_block, visitor)
        }
        EqExpr::EqExpr(eq_expr, eq_op, rel_expr) => {
            let right_value = generate_ir_rel_expr(rel_expr, func_data, basic_block, visitor).unwrap();
            let left_value = generate_ir_eq_expr(eq_expr, func_data, basic_block, visitor).unwrap();
            let op_value = func_data.dfg_mut().new_value(). 
                binary(eq_op.get_koopa_op_type(), left_value, right_value);
            add_instr(func_data, basic_block, op_value);
            Some(op_value)
        }
    }
}

fn generate_ir_land_expr(land_expr: &LAndExpr, func_data: &mut FunctionData,
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor)
    -> Option<koopa::ir::Value> {
    match land_expr {
        LAndExpr::EqExpr(eq_expr) => {
            generate_ir_eq_expr(eq_expr, func_data, basic_block, visitor)
        }
        LAndExpr::LAndExpr(land_expr, eq_expr) => {
            let zero = func_data.dfg_mut().new_value().integer(0);
            let result_value = func_data.dfg_mut().new_value().alloc(koopa::ir::Type::get_i32());
            add_instr(func_data, basic_block, result_value);
            let init_result_value = func_data.dfg_mut().new_value().store(zero, result_value);
            add_instr(func_data, basic_block, init_result_value);
            let left_value = generate_ir_land_expr(land_expr, func_data, basic_block, visitor).unwrap();
            let left_expr = func_data.dfg_mut().new_value(). 
                binary(koopa::ir::BinaryOp::NotEq, left_value, zero);
            add_instr(func_data, basic_block, left_expr);
            let mut then_bb = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("left_true"))));
            let finish_bb = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("end_and"))));
            add_basic_block(func_data, &then_bb);
            add_basic_block(func_data, &finish_bb);
            let if_br = func_data.dfg_mut().new_value().branch(left_expr, then_bb, finish_bb);
            add_instr(func_data, basic_block, if_br);
            let right_value = generate_ir_eq_expr(eq_expr, func_data, &mut then_bb, visitor).unwrap();
            let right_expr = func_data.dfg_mut().new_value(). 
                binary(koopa::ir::BinaryOp::NotEq, right_value, zero);
            add_instr(func_data, &mut then_bb, right_expr);
            let assign_result = func_data.dfg_mut().new_value().
                store(right_expr, result_value);
            add_instr(func_data, &mut then_bb, assign_result);
            let then_jump = func_data.dfg_mut().new_value().jump(finish_bb);
            add_instr(func_data, &mut then_bb, then_jump);
            *basic_block = finish_bb;
            let result_value = func_data.dfg_mut().new_value().load(result_value);
            add_instr(func_data, basic_block, result_value);
            Some(result_value)
        }
    }
}

fn generate_ir_lor_expr(lor_expr: &LOrExpr, func_data: &mut FunctionData, 
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor)
    -> Option<koopa::ir::Value> {
    match lor_expr {
        LOrExpr::LAndExpr(land_expr) => {
            generate_ir_land_expr(land_expr, func_data, basic_block, visitor)
        }
        LOrExpr::LOrExpr(lor_expr, land_expr) => {
            let zero = func_data.dfg_mut().new_value().integer(0);
            let one = func_data.dfg_mut().new_value().integer(1);
            let result_value = func_data.dfg_mut().new_value().alloc(koopa::ir::Type::get_i32());
            add_instr(func_data, basic_block, result_value);
            let init_result_value = func_data.dfg_mut().new_value().store(one, result_value);
            add_instr(func_data, basic_block, init_result_value);
            let left_value = generate_ir_lor_expr(lor_expr, func_data, basic_block, visitor).unwrap();
            let left_expr = func_data.dfg_mut().new_value(). 
                binary(koopa::ir::BinaryOp::Eq, left_value, zero);
            add_instr(func_data, basic_block, left_expr);
            let mut then_bb = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("left_false"))));
            let finish_bb = func_data.dfg_mut().new_bb().basic_block(Some(visitor.get_basic_block_name(Some("end_or"))));
            add_basic_block(func_data, &then_bb);
            add_basic_block(func_data, &finish_bb);
            let if_br = func_data.dfg_mut().new_value().branch(left_expr, then_bb, finish_bb);
            add_instr(func_data, basic_block, if_br);
            let right_value = generate_ir_land_expr(land_expr, func_data, &mut then_bb, visitor).unwrap();
            let right_expr = func_data.dfg_mut().new_value(). 
                binary(koopa::ir::BinaryOp::NotEq, right_value, zero);
            add_instr(func_data, &mut then_bb, right_expr);
            let assign_result = func_data.dfg_mut().new_value().
                store(right_expr, result_value);
            add_instr(func_data, &mut then_bb, assign_result);
            let then_jump = func_data.dfg_mut().new_value().jump(finish_bb);
            add_instr(func_data, &mut then_bb, then_jump);
            *basic_block = finish_bb;
            let result_value = func_data.dfg_mut().new_value().load(result_value);
            add_instr(func_data, basic_block, result_value);
            Some(result_value)
        }
    }
}

fn generate_ir_unary_expr(unary_expr: &UnaryExpr, func_data: &mut FunctionData,
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor)
    -> Option<koopa::ir::Value> {
    match unary_expr {
        UnaryExpr::PrimaryExpr(primary_expr) => {
            generate_ir_primary_expr(primary_expr, func_data, basic_block, visitor)
        }
        UnaryExpr::UnaryExpr(unary_op, unary_expr) => {
            let right_value = generate_ir_unary_expr(unary_expr, func_data, basic_block, visitor).unwrap();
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
            Some(op_value)
        } 
        UnaryExpr::FuncCallExpr(func_name, func_params) => {
            let FunctionInfo { function: callee, ret_type } = visitor.get_function(func_name).unwrap();
            let mut args = vec![];
            for param in &func_params.params {
                args.push(generate_ir_expr(&param, func_data, basic_block, visitor).unwrap());
            }
            let call_value = func_data.dfg_mut().new_value().call(callee, args);
            add_instr(func_data, basic_block, call_value);
            if ret_type.is_unit() {
                None
            } else {
                Some(call_value)
            }
        }
        _ => unreachable!(),
    }
}

fn generate_ir_primary_expr(primary_expr: &PrimaryExpr, func_data: &mut FunctionData,
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor)
    -> Option<koopa::ir::Value> {
    match primary_expr { 
        PrimaryExpr::Expr(expr) => {
            generate_ir_expr(expr, func_data, basic_block, visitor)
        }
        PrimaryExpr::Num(num) => {
            Some(func_data.dfg_mut().new_value().integer(*num))
        }
        PrimaryExpr::LVal(l_val) => {
            if let Some(array_index_expr) = &l_val.array_index_expr {
                // 数组
                let array_index_value = generate_ir_expr(&array_index_expr, func_data, basic_block, visitor).unwrap();
                let (l_val, _block_index) = visitor.get_var_koopa_value(l_val.ident.as_str()).unwrap();
                let array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(l_val, array_index_value);
                add_instr(func_data, basic_block, array_elem_value);  
                let array_num_value = func_data.dfg_mut().new_value().load(array_elem_value);
                add_instr(func_data, basic_block, array_num_value);
                Some(array_num_value)
            } else {
                // 变量
                match visitor.get_var_type(l_val.ident.as_str()) {
                    Some(VType::ConstVal) => {
                        let l_val_value = visitor.get_var_value(&l_val.ident).unwrap();
                        Some(func_data.dfg_mut().new_value().integer(l_val_value))
                    }
                    Some(VType::VarVal) | Some(VType::VarValUninit) => {
                        let (source_value, block_index) = visitor.get_var_koopa_value(l_val.ident.as_str()).unwrap();
                        if block_index >= visitor.table_index {
                            // 全局变量
                            let load_value = func_data.dfg_mut().new_value().load(source_value);
                            add_instr(func_data, basic_block, load_value);
                            Some(load_value)
                        } else {
                            match func_data.dfg().value(source_value).ty().kind() {
                                koopa::ir::TypeKind::Pointer(_) => {
                                    let load_value = func_data.dfg_mut().new_value().load(source_value);
                                    add_instr(func_data, basic_block, load_value);
                                    Some(load_value)
                                } 
                                _ => Some(source_value)
                            }
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}

trait ComputeExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32;
}

impl ComputeExpr for ConstExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        self.expr.compute_expr_val(visitor)
    }
}

impl ComputeExpr for Expr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        self.l_or_expr.compute_expr_val(visitor)
    }
}

impl ComputeExpr for LOrExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        match self {
            LOrExpr::LAndExpr(land_expr) => {
                land_expr.compute_expr_val(visitor)
            }
            LOrExpr::LOrExpr(lor_expr, land_expr) => {
                let left_value = lor_expr.compute_expr_val(visitor);
                let right_value = land_expr.compute_expr_val(visitor);
                (left_value !=0 || right_value !=0) as i32
            }
        }
    }
}

impl ComputeExpr for LAndExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        match self {
            LAndExpr::EqExpr(eq_expr) => {
                eq_expr.compute_expr_val(visitor)
            }
            LAndExpr::LAndExpr(land_expr, eq_expr) => {
                let left_value = land_expr.compute_expr_val(visitor);
                let right_value = eq_expr.compute_expr_val(visitor);
                (left_value !=0 && right_value !=0) as i32
            }
        }
    }
}

impl ComputeExpr for EqExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        match self {
            EqExpr::RelExpr(rel_expr) => {
                rel_expr.compute_expr_val(visitor)
            }
            EqExpr::EqExpr(eq_expr, eq_op, rel_expr) => {
                let left_value = eq_expr.compute_expr_val(visitor);
                let right_value = rel_expr.compute_expr_val(visitor);
                match eq_op {
                    EqOp::Eq => (left_value == right_value) as i32,
                    EqOp::Neq => (left_value != right_value) as i32,
                }
            }
        }
    }
}

impl ComputeExpr for RelExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        match self {
            RelExpr::AddExpr(add_expr) => {
                add_expr.compute_expr_val(visitor)
            }
            RelExpr::RelExpr(rel_expr, rel_op, add_expr) => {
                let left_value = rel_expr.compute_expr_val(visitor);
                let right_value = add_expr.compute_expr_val(visitor);
                match rel_op {
                    RelOp::Less => (left_value < right_value) as i32,
                    RelOp::Leq => (left_value <= right_value) as i32,
                    RelOp::Greater => (left_value > right_value) as i32,
                    RelOp::Geq => (left_value >= right_value) as i32,
                }
            }
        }
    }
}

impl ComputeExpr for AddExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        match self {
            AddExpr::MulExpr(mul_expr) => {
                mul_expr.compute_expr_val(visitor)
            }
            AddExpr::AddExpr(add_expr, binary_op, mul_expr) => {
                let left_value = add_expr.compute_expr_val(visitor);
                let right_value = mul_expr.compute_expr_val(visitor);
                match binary_op {
                    BinaryOpLevel2::Add => left_value + right_value,
                    BinaryOpLevel2::Sub => left_value - right_value,
                }
            }
        }
    }
}

impl ComputeExpr for MulExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        match self {
            MulExpr::UnaryExpr(unary_expr) => {
                unary_expr.compute_expr_val(visitor)
            }
            MulExpr::MulExpr(mul_expr, binary_op, unary_expr) => {
                let left_value = mul_expr.compute_expr_val(visitor);
                let right_value = unary_expr.compute_expr_val(visitor);
                match binary_op {
                    BinaryOpLevel1::Mul => left_value * right_value,
                    BinaryOpLevel1::Div => left_value / right_value,
                    BinaryOpLevel1::Mod => left_value % right_value,
                }
            }
        }
    }
}

impl ComputeExpr for UnaryExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        match self {
            UnaryExpr::PrimaryExpr(primary_expr) => {
                primary_expr.compute_expr_val(visitor)
            }
            UnaryExpr::UnaryExpr(unary_op, unary_expr) => {
                let value = unary_expr.compute_expr_val(visitor);
                match unary_op {
                    UnaryOp::Plus => value,
                    UnaryOp::Minus => -value,
                    UnaryOp::Not => !value,
                }
            }
            UnaryExpr::FuncCallExpr(_, _) => { 
                unreachable!()
            }
        }
    }
}

impl ComputeExpr for PrimaryExpr {
    fn compute_expr_val(&self, visitor: &AstVisitor) -> i32 {
        match self {
            PrimaryExpr::Expr(expr) => {
                expr.compute_expr_val(visitor)
            }
            PrimaryExpr::Num(num) => {
                *num
            }
            PrimaryExpr::LVal(l_val) => {
                visitor.get_var_value(&l_val.ident).unwrap()
            }
        }
    }
}