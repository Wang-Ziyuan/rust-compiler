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

#[derive(Debug)]
pub struct Block {
    pub stmt: Stmt,
}

#[derive(Debug)]
pub struct Stmt {
    pub num: i32,
}

#[derive(Debug)]
pub enum IRError {
    InvalidFuncType,
}

pub trait GenerateIR {
    fn generate_string_ir(&self) -> Result<String, IRError>;
}

impl GenerateIR for CompUnit {
    fn generate_string_ir(&self) -> Result<String, IRError> {
        self.func_def.generate_string_ir()
    }
}

impl GenerateIR for FuncDef {
    fn generate_string_ir(&self) -> Result<String, IRError> {
        Ok(
            format!("fun @{}(): {} {{\n %entry:\n {}\n}}",
                self.ident,
                self.func_type.generate_string_ir()?,
                self.block.generate_string_ir()?
            )
        )
    }
}

impl GenerateIR for Block {
    fn generate_string_ir(&self) -> Result<String, IRError> {
        Ok(self.stmt.generate_string_ir()?)
    }
}

impl GenerateIR for Stmt {
    fn generate_string_ir(&self) -> Result<String, IRError> {
        Ok(format!("  ret {}", self.num))
    }
}

impl GenerateIR for FuncType {
    fn generate_string_ir(&self) -> Result<String, IRError> {
        match self {
            FuncType::Int => Ok("i32".to_string()),
            FuncType::Void => Ok("void".to_string()),
        }
    }
}