use koopa::ir::{FunctionData, Type, builder::{BasicBlockBuilder, GlobalInstBuilder, LocalInstBuilder, ValueBuilder}};
use core::panic;
use std::{array, collections::HashMap};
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
    pub is_array_param: bool,
    pub array_size_exprs: Vec<Box<ConstExpr>>,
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
    pub array_size_exprs: Vec<Box<ConstExpr>>,
}

#[derive(Debug)]
pub enum ConstInitVal {
    SingleConstExpr(Box<ConstExpr>),
    ArrayConstInitVals(Vec<Box<ConstInitVal>>),
}

impl ConstInitVal {
    fn get_const_array_num(&self, visitor: &AstVisitor, array_size_num: &[usize]) -> Vec<i32> {
        let total_size = array_size_num.iter().product();
        let mut array_nums: Vec<i32> = vec![0; total_size];
        let mut fill_num: usize = 0;
        match self {
            ConstInitVal::SingleConstExpr(_) => { }
            ConstInitVal::ArrayConstInitVals(outside_nested_array_init_vals) => {
                for init_val in outside_nested_array_init_vals {
                    match &**init_val {
                        ConstInitVal::SingleConstExpr(const_expr) => {
                            let init_val_num = const_expr.compute_expr_val(visitor);
                            array_nums[fill_num] = init_val_num;
                            fill_num += 1;
                        }
                        ConstInitVal::ArrayConstInitVals(_) => {
                            let mut mod_nums = 1;
                            let mut i = array_size_num.len() - 1;
                            while i >= 1 {
                                if fill_num % (mod_nums * array_size_num[i]) != 0 {
                                    break;
                                }
                                mod_nums *= array_size_num[i];
                                i -= 1;
                            }
                            let nested_array_nums = init_val.get_const_array_num(visitor, &array_size_num[i+1..]);
                            for nested_array_num in &nested_array_nums {
                                array_nums[fill_num] = *nested_array_num;
                                fill_num += 1;
                            }
                        }
                    }
                }
            }
        }
        array_nums
    }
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
    Ident(String, Vec<Box<ConstExpr>>),
    IdentWithInit(String, InitVal, Vec<Box<ConstExpr>>), 
}

#[derive(Debug)]
pub enum InitVal {
    SingleExpr(Box<Expr>),
    ArrayInitVals(Vec<Box<InitVal>>),
}

impl InitVal {
    fn get_array_num(&self, visitor: &AstVisitor, array_size_num: &[usize]) -> Vec<i32> {
        let total_size = array_size_num.iter().product();
        let mut array_nums: Vec<i32> = vec![0; total_size];
        let mut fill_num: usize = 0;
        match self {
            InitVal::SingleExpr(_) => { }
            InitVal::ArrayInitVals(outside_nested_array_init_vals) => {
                for init_val in outside_nested_array_init_vals {
                    match &**init_val {
                        InitVal::SingleExpr(const_expr) => {
                            let init_val_num = const_expr.compute_expr_val(visitor);
                            array_nums[fill_num] = init_val_num;
                            fill_num += 1;
                        }
                        InitVal::ArrayInitVals(_) => {
                            let mut mod_nums = 1;
                            let mut i = array_size_num.len() - 1;
                            while i >= 1 {
                                if fill_num % (mod_nums * array_size_num[i]) != 0 {
                                    break;
                                }
                                mod_nums *= array_size_num[i];
                                i -= 1;
                            }
                            let nested_array_nums = init_val.get_array_num(visitor, &array_size_num[i+1..]);
                            for nested_array_num in &nested_array_nums {
                                array_nums[fill_num] = *nested_array_num;
                                fill_num += 1;
                            }
                        }
                    }
                }
            }
        }
        array_nums
    }
}

#[derive(Debug)]
pub enum Stmt {
    ReturnStmt(Option<Box<Expr>>),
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
    pub array_index_exprs: Vec<Box<Expr>>,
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

    fn get_array_type(&self, ident: &str) -> Option<VType> {
        for array_table in self.array_table.iter().rev() {
            match array_table.get(ident) {
                Some(ArrayTableItem { value_type,.. }) => {
                    return Some(value_type.clone());
                }
                _ => {},
            }  
        }
        if let Some(ArrayTableItem { value_type,.. }) = self.global_array_table.get(ident) {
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
        if let Some(VarTableItem { value_type: _, num}) = self.global_var_table.get(ident) {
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

    fn add_array_value(&mut self, ident: &str, array_size: Vec<usize>, value_type: VType, block_tag: Option<usize>) {
        if let Some(block_index) = block_tag {
            self.array_table[block_index].insert(ident.to_string(), ArrayTableItem { value_type, array_size });
        } else {
            self.array_table[self.table_index - 1].insert(ident.to_string(), ArrayTableItem { value_type, array_size });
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

    fn get_array_size(&self, ident: &str) -> Option<(&[usize], usize)> {
        for i in (0..self.table_index).rev() {
            if let Some(ArrayTableItem { array_size, .. }) = self.array_table[i].get(ident) {
                return Some((array_size, i));
            }
        }
        if let Some(ArrayTableItem { array_size, .. }) = self.global_array_table.get(ident) {
            return Some((array_size, self.table_index + 1));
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
    pub array_size: Vec<usize>,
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
                        if const_def.array_size_exprs.is_empty() {
                            match &const_def.const_init_val {
                                ConstInitVal::SingleConstExpr(const_expr) => {
                                    let const_var_value = const_expr.compute_expr_val(&mut visitor);
                                    visitor.global_var_table.insert(const_var_name, VarTableItem { value_type: VType::ConstVal, num: const_var_value });
                                }
                                ConstInitVal::ArrayConstInitVals(_) => {
                                    panic!("use array expr to init global const variable");
                                }
                            }
                        } else {
                            let mut array_size_num: Vec<usize> = vec![];
                            for array_size_expr in &const_def.array_size_exprs {
                                let array_size = array_size_expr.compute_expr_val(&mut visitor) as usize;
                                array_size_num.push(array_size);
                            }
                            match &const_def.const_init_val {
                                ConstInitVal::SingleConstExpr(_) => {
                                    panic!("use expr to init global const array");
                                }
                                ConstInitVal::ArrayConstInitVals(_) => {
                                    let array_nums = const_def.const_init_val.get_const_array_num(&mut visitor, &array_size_num);
                                    visitor.global_array_table.insert(const_var_name.clone(), ArrayTableItem { value_type: VType::ConstVal, array_size: array_size_num.clone() });
                                    let array_elems_value = get_nested_aggregate_value_global(&mut program, &array_nums, &array_size_num);
                                    let const_var_value = program.new_value().global_alloc(array_elems_value);
                                    visitor.global_variable_koopa_table.insert(const_var_name.clone(), const_var_value);
                                    program.set_value_name(const_var_value, Some(format!("@{}", const_var_name)));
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
                            VarDef::Ident(ident, const_expr_vec) => {
                                var_name = ident.clone();
                                if const_expr_vec.is_empty() {
                                    visitor.global_var_table.insert(ident.clone(), VarTableItem { value_type: VType::VarVal, num: 0 });
                                    var_value = program.new_value().zero_init(basic_type.clone());
                                } else {
                                    let mut array_size_num: Vec<usize> = vec![];
                                    for array_size_expr in const_expr_vec {
                                        let array_size = array_size_expr.compute_expr_val(&mut visitor) as usize;
                                        array_size_num.push(array_size);
                                    }
                                    visitor.global_array_table.insert(ident.clone(), ArrayTableItem { value_type: VType::VarVal, array_size: array_size_num.clone() });
                                    let mut inner_type = basic_type.clone();
                                    for i in (0..array_size_num.len()).rev() {
                                        inner_type = Type::get_array(inner_type, array_size_num[i]);
                                    }
                                    var_value = program.new_value().zero_init(inner_type);
                                }
                            }
                            VarDef::IdentWithInit(ident, init_val, const_expr_vec) => {
                                var_name = ident.clone();
                                if const_expr_vec.is_empty() {
                                    if let InitVal::SingleExpr(init_expr) = init_val {
                                        let init_value = init_expr.compute_expr_val(&mut visitor);
                                        visitor.global_var_table.insert(ident.clone(), VarTableItem { value_type: VType::VarVal, num: init_value });
                                        var_value = program.new_value().integer(init_value);
                                    } else {
                                        panic!("use array expr to init global var");
                                    }
                                } else {
                                    let mut array_size_num: Vec<usize> = vec![];
                                    for array_size_expr in const_expr_vec {
                                        let array_size = array_size_expr.compute_expr_val(&mut visitor) as usize;
                                        array_size_num.push(array_size);
                                    }
                                    match &init_val {
                                        InitVal::SingleExpr(_) => {
                                            panic!("use expr to init global const array");
                                        }
                                        InitVal::ArrayInitVals(_) => {
                                            let array_nums = init_val.get_array_num(&mut visitor, &array_size_num);
                                            visitor.global_array_table.insert(var_name.clone(), ArrayTableItem { value_type: VType::VarVal, array_size: array_size_num.clone() });
                                            var_value = get_nested_aggregate_value_global(&mut program, &array_nums, &array_size_num);
                                        }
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

fn get_nested_aggregate_value_global(program: &mut koopa::ir::Program, array_nums: &[i32], array_size_num: &[usize]) -> koopa::ir::Value {
    let mut array_elems: Vec<koopa::ir::Value> = array_nums.iter().map(|num| program.new_value().integer(*num)).collect();
    for i in (1..array_size_num.len()).rev() {
        let mut tmp_array_elems: Vec<koopa::ir::Value> = vec![];
        let mut begin_index = 0;
        while begin_index < array_elems.len() {
            tmp_array_elems.push(program.new_value().aggregate(array_elems[begin_index..begin_index+array_size_num[i]].to_vec()));
            begin_index += array_size_num[i];
        }
        array_elems = tmp_array_elems;
    }
    program.new_value().aggregate(array_elems)
}

fn get_nested_aggregate_value_local(func_data: &mut FunctionData, array_nums: &[i32], array_size_num: &[usize]) -> koopa::ir::Value {
    let mut array_elems: Vec<koopa::ir::Value> = array_nums.iter().map(|num| func_data.dfg_mut().new_value().integer(*num)).collect();
    for i in (1..array_size_num.len()).rev() {
        let mut tmp_array_elems: Vec<koopa::ir::Value> = vec![];
        let mut begin_index = 0;
        while begin_index < array_elems.len() {
            tmp_array_elems.push(func_data.dfg_mut().new_value().aggregate(array_elems[begin_index..begin_index+array_size_num[i]].to_vec()));
            begin_index += array_size_num[i];
        }
        array_elems = tmp_array_elems;
    }
    func_data.dfg_mut().new_value().aggregate(array_elems)
}

fn is_function_param(func_data: &FunctionData, test_value: &koopa::ir::Value) -> bool {
    for param in func_data.params() {
        if *param == *test_value {
            return true;
        }
    }
    false
}

fn generate_ir_func_def(func_def: &FuncDef, program: &mut koopa::ir::Program, visitor: &mut AstVisitor) {
    let params_type: Vec<Type> = func_def.func_params.params.iter().map(|param| 
        if param.is_array_param {
            let mut inner_type = param.base_type.to_koopa_type();
            for i in (0..param.array_size_exprs.len()).rev() {
                let array_size = param.array_size_exprs[i].compute_expr_val(visitor) as usize;
                inner_type = Type::get_array(inner_type, array_size);
            }
            // println!("adding func param {} with type {:?}", param.ident, inner_type);
            Type::get_pointer(inner_type)
        } else {
            param.base_type.to_koopa_type()
        }).collect();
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
        let mut func_param = func_data.params()[i];
        if param.is_array_param {
            visitor.add_array_value(param.ident.as_str(), param.array_size_exprs.iter().map(
                |array_size_expr| array_size_expr.compute_expr_val(visitor) as usize).collect(),
                VType::VarVal, None);
        } else {
            visitor.add_var_value(param.ident.as_str(), i as i32, VType::VarVal, None);
            let param_var_def = func_data.dfg_mut().new_value().alloc(params_type[i].clone());
            add_instr(&mut func_data, &mut entry, param_var_def);
            let store_value = func_data.dfg_mut().new_value().store(func_param, param_var_def);
            add_instr(&mut func_data, &mut entry, store_value);
            func_param = param_var_def;
        }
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
                generate_ir_decl(&decl, func_data, basic_block, visitor);
            }
            BlockItem::Stmt(stmt) => {
                block_value = generate_ir_stmt(&stmt, func_data, basic_block, visitor);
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
    let basic_type = const_decl.base_type.to_koopa_type();
    for const_def in &const_decl.const_defs {
        generate_ir_const_def(const_def, func_data, basic_block, visitor, basic_type.clone());
    }
}

fn generate_ir_const_def(const_def: &ConstDef, func_data: &mut FunctionData,
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor, 
    base_type: koopa::ir::Type) {
    let const_var_name = const_def.ident.clone();
    if const_def.array_size_exprs.is_empty() {
        match &const_def.const_init_val {
            ConstInitVal::SingleConstExpr(const_expr) => {          
                let const_var_value = const_expr.compute_expr_val(visitor);
                visitor.add_var_value(&const_var_name, const_var_value, VType::ConstVal, None);
            }
            ConstInitVal::ArrayConstInitVals(_) => {
                panic!("use array expr to init const variable");
            }
        }
    } else {
        let mut array_size_num: Vec<usize> = vec![];
        for array_size_expr in &const_def.array_size_exprs {
            let array_size = array_size_expr.compute_expr_val(&visitor) as usize;
            array_size_num.push(array_size);
        }
        match &const_def.const_init_val {
            ConstInitVal::SingleConstExpr(_) => {
                panic!("use expr to init global const array");
            }
            ConstInitVal::ArrayConstInitVals(_) => {
                let array_nums = const_def.const_init_val.get_const_array_num(&visitor, &array_size_num);
                visitor.add_array_value(&const_var_name, array_size_num.clone(), VType::ConstVal, None);
                let array_elems_value = get_nested_aggregate_value_local(func_data, &array_nums, &array_size_num);
                let inner_type = func_data.dfg().value(array_elems_value).ty().clone();
                let const_arr_value = func_data.dfg_mut().new_value().alloc(inner_type);
                add_instr(func_data, basic_block, const_arr_value);
                let store_value = func_data.dfg_mut().new_value().store(array_elems_value, const_arr_value);
                add_instr(func_data, basic_block, store_value);
                visitor.combine_var_koopa_value(&const_var_name, const_arr_value);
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
        VarDef::Ident(ident, const_expr_vec) => {
            if const_expr_vec.is_empty() {
                visitor.def_var(ident);
                let def_value = func_data.dfg_mut().new_value().alloc(basic_type);
                add_instr(func_data, basic_block, def_value);
                visitor.combine_var_koopa_value(ident, def_value);
            } else {
                let mut array_size_num: Vec<usize> = vec![];
                for array_size_expr in const_expr_vec {
                    let array_size = array_size_expr.compute_expr_val(visitor) as usize;
                    array_size_num.push(array_size);
                }
                visitor.add_array_value(ident, array_size_num.clone(), VType::VarValUninit, None);
                let mut inner_type = basic_type.clone();
                for i in (0..array_size_num.len()).rev() {
                    inner_type = Type::get_array(inner_type, array_size_num[i]);
                }
                let def_value = func_data.dfg_mut().new_value().alloc(inner_type);
                add_instr(func_data, basic_block, def_value);
                visitor.combine_var_koopa_value(ident, def_value);
            }
        }
        VarDef::IdentWithInit(ident, init_val, const_expr_vec) => {
            if const_expr_vec.is_empty() {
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
            } else {
                let mut array_size_num: Vec<usize> = vec![];
                for array_size_expr in const_expr_vec {
                    let array_size = array_size_expr.compute_expr_val(&visitor) as usize;
                    array_size_num.push(array_size);
                }
                match &init_val {
                    InitVal::SingleExpr(_) => {
                        panic!("use expr to init global const array");
                    }
                    InitVal::ArrayInitVals(_) => {
                        let array_nums = init_val.get_array_num(&visitor, &array_size_num);
                        let array_elems_value = get_nested_aggregate_value_local(func_data, &array_nums, &array_size_num);
                        let inner_type = func_data.dfg().value(array_elems_value).ty().clone();
                        let def_value = func_data.dfg_mut().new_value().alloc(inner_type);
                        add_instr(func_data, basic_block, def_value);
                        let store_value = func_data.dfg_mut().new_value().store(array_elems_value, def_value);
                        add_instr(func_data, basic_block, store_value);
                        visitor.add_array_value(ident, array_size_num, VType::VarVal, None);
                        visitor.combine_var_koopa_value(ident, def_value);
                    }
                }
            }
        }
    }
}

fn generate_ir_stmt(stmt: &Stmt, func_data: &mut FunctionData, basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor) 
    -> Option<koopa::ir::Value> {
    match stmt {
        Stmt::ReturnStmt(expr_option) => {
            let ret = if let Some(expr) = expr_option {
                let ans = generate_ir_expr(expr, func_data, basic_block, visitor).unwrap();
                func_data.dfg_mut().new_value().ret(Some(ans))
            } else {
                func_data.dfg_mut().new_value().ret(None)
            };
            add_instr(func_data, basic_block, ret);
            Some(ret)
        }
        Stmt::AssignStmt(lval, expr) => {
            let expr_value = generate_ir_expr(expr, func_data, basic_block, visitor).unwrap();
            if lval.array_index_exprs.is_empty() {
                let (lval_value, _block_index) = visitor.get_var_koopa_value(lval.ident.as_str()).unwrap();
                let assign = func_data.dfg_mut().new_value().store(expr_value, lval_value);
                add_instr(func_data, basic_block, assign);
            } else {
                let mut index_expr_values: Vec<koopa::ir::Value> = vec![];
                for index_expr in &lval.array_index_exprs {
                    let index_expr_value = generate_ir_expr(index_expr, func_data, basic_block, visitor).unwrap();
                    index_expr_values.push(index_expr_value);
                }
                let (lval_value, block_index) = visitor.get_var_koopa_value(lval.ident.as_str()).unwrap();
                let (arr_size_vec, _block_index) = visitor.get_array_size(lval.ident.as_str()).unwrap();
                let is_array_param = if block_index >= visitor.table_index {
                    false
                } else {
                    is_function_param(func_data, &lval_value)
                };
                if !is_array_param {
                    // 定义的数组
                    let mut array_elem_value = lval_value;
                    for i in 0..index_expr_values.len() {
                        array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(array_elem_value, index_expr_values[i]);
                        add_instr(func_data, basic_block, array_elem_value);
                    }
                    let assign = func_data.dfg_mut().new_value().store(expr_value, array_elem_value);
                    add_instr(func_data, basic_block, assign);
                } else {
                    // 数组参数
                    let ptr_value = func_data.dfg_mut().new_value().get_ptr(lval_value, index_expr_values[0]);
                    add_instr(func_data, basic_block, ptr_value);
                    if index_expr_values.len() > 1 {
                        let mut array_elem_value = ptr_value;
                        for i in 1..index_expr_values.len() {
                            array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(array_elem_value, index_expr_values[i]);
                            add_instr(func_data, basic_block, array_elem_value);
                        }
                        let assign = func_data.dfg_mut().new_value().store(expr_value, array_elem_value);
                        add_instr(func_data, basic_block, assign);
                    } else {
                        let assign = func_data.dfg_mut().new_value().store(expr_value, ptr_value);
                        add_instr(func_data, basic_block, assign);
                    }
                }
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
            // println!("generate l_val: {:?} of function : {}", l_val, func_data.name());
            generate_ir_lval(l_val, func_data, basic_block, visitor)
        }
    }
}

fn generate_ir_lval(l_val: &LVal, func_data: &mut FunctionData,
    basic_block: &mut koopa::ir::BasicBlock, visitor: &mut AstVisitor)
    -> Option<koopa::ir::Value> {
    if let Some(vtype) = visitor.get_var_type(l_val.ident.as_str()) {
        // 变量
        match vtype {
            VType::ConstVal => {
                let l_val_value = visitor.get_var_value(&l_val.ident).unwrap();
                Some(func_data.dfg_mut().new_value().integer(l_val_value))
            }
            VType::VarVal | VType::VarValUninit => {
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
        }
    } else {
        // 数组 
        let mut index_expr_values: Vec<koopa::ir::Value> = vec![];
        for index_expr in &l_val.array_index_exprs {
            let index_expr_value = generate_ir_expr(index_expr, func_data, basic_block, visitor).unwrap();
            index_expr_values.push(index_expr_value);
        }
        let (lval_value, block_index) = visitor.get_var_koopa_value(l_val.ident.as_str()).unwrap();
        let (arr_size_vec, _block_index) = visitor.get_array_size(l_val.ident.as_str()).unwrap();
        let is_array_param = if block_index >= visitor.table_index {
            false
        } else {
            is_function_param(func_data, &lval_value)
        };
        if !is_array_param {
            // 定义的数组
            assert!(index_expr_values.len() <= arr_size_vec.len());
            if index_expr_values.len() == arr_size_vec.len() {
                // 取值
                let mut array_elem_value = lval_value;
                for index_value in &index_expr_values {
                    array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(array_elem_value, *index_value);
                    add_instr(func_data, basic_block, array_elem_value);
                }
                let array_num_value = func_data.dfg_mut().new_value().load(array_elem_value);
                add_instr(func_data, basic_block, array_num_value);
                Some(array_num_value)
            } else {
                // 部分解引用，数组传参
                let mut array_elem_value = lval_value;
                index_expr_values.push(func_data.dfg_mut().new_value().integer(0));
                for index_value in &index_expr_values {
                    array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(array_elem_value, *index_value);
                    add_instr(func_data, basic_block, array_elem_value);
                }
                // println!("partial dereference array elem value type: {:?}", func_data.dfg().value(array_elem_value).ty());
                Some(array_elem_value)
            }
        } else {
            // 数组参数
            let ptr_value = if index_expr_values.len() > 0 {
                func_data.dfg_mut().new_value().get_ptr(lval_value, index_expr_values[0])
            } else {
                let zero_value = func_data.dfg_mut().new_value().integer(0);
                func_data.dfg_mut().new_value().get_ptr(lval_value, zero_value)
            };
            add_instr(func_data, basic_block, ptr_value);
            assert!(index_expr_values.len() <= arr_size_vec.len() + 1);
            if index_expr_values.len() == arr_size_vec.len() + 1 {
                // 取值
                let array_num_value = if arr_size_vec.len() == 0 {
                    func_data.dfg_mut().new_value().load(ptr_value)
                } else {
                    let mut array_elem_value = ptr_value;
                    for index_value in &index_expr_values[1..] {
                        array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(array_elem_value, *index_value);
                        add_instr(func_data, basic_block, array_elem_value);
                    }
                    func_data.dfg_mut().new_value().load(array_elem_value)
                };
                add_instr(func_data, basic_block, array_num_value);
                Some(array_num_value)
            } else {
                // 部分解引用，数组传参
                // if index_expr_values.len() <= 1 {
                //     let zero_value = func_data.dfg_mut().new_value().integer(0);
                //     let array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(ptr_value, zero_value);
                //     add_instr(func_data, basic_block, array_elem_value);
                //     Some(array_elem_value)
                // } else {
                //     let index_value = partial_dereference_array_index_value(func_data, basic_block, &index_expr_values[1..], &arr_size_vec);
                //     let array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(ptr_value, index_value);
                //     add_instr(func_data, basic_block, array_elem_value);
                //     Some(array_elem_value)
                // }
                if index_expr_values.len() == 0 {
                    Some(ptr_value)
                } else {
                    let mut array_elem_value = ptr_value;
                    if index_expr_values.len() == 1 {
                        index_expr_values.push(func_data.dfg_mut().new_value().integer(0));
                    }
                    for index_value in &index_expr_values[1..] {
                        array_elem_value = func_data.dfg_mut().new_value().get_elem_ptr(array_elem_value, *index_value);
                        add_instr(func_data, basic_block, array_elem_value);
                    }
                    Some(array_elem_value)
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
                unreachable!();
                -1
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