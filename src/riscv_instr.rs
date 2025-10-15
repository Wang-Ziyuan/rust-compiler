use std::fmt;

pub trait RiscvInstr {
    fn to_string(&self) -> String;
}

pub struct RiscvTagInstr {
    pub tag: String,
}

impl RiscvInstr for RiscvTagInstr {
    fn to_string(&self) -> String {
        self.tag.clone()
    }
}

pub struct RiscvRetInstr { }

impl RiscvInstr for RiscvRetInstr {
    fn to_string(&self) -> String {
        "  ret".to_string()
    }
}

pub enum RiscvOpType {
    Add,
    Addi,
    And,
    Bnez,
    Call,
    Div,
    Jump,
    La,
    LoadImm,
    LoadWord,
    Mod,
    Move,
    Mul,
    Or,
    Seqz,
    Slli,
    Slt,
    Sltu,
    StoreWord,
    Sub,
    Xor,
}

impl fmt::Display for RiscvOpType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RiscvOpType::Add => write!(f, "add"),
            RiscvOpType::Addi => write!(f, "addi"),
            RiscvOpType::And => write!(f, "and"),
            RiscvOpType::Bnez => write!(f, "bnez"),
            RiscvOpType::Call => write!(f, "call"),
            RiscvOpType::Div => write!(f, "div"),
            RiscvOpType::Jump => write!(f, "j"),
            RiscvOpType::La => write!(f, "la"),
            RiscvOpType::LoadImm => write!(f, "li"),
            RiscvOpType::LoadWord => write!(f, "lw"),
            RiscvOpType::Mod => write!(f, "rem"),
            RiscvOpType::Move => write!(f, "mv"),
            RiscvOpType::Mul => write!(f, "mul"),
            RiscvOpType::Or => write!(f, "or"),
            RiscvOpType::Seqz => write!(f, "seqz"),
            RiscvOpType::Slli => write!(f, "slli"),
            RiscvOpType::Slt => write!(f, "slt"),
            RiscvOpType::Sltu => write!(f, "sltu"),
            RiscvOpType::StoreWord => write!(f, "sw"),
            RiscvOpType::Sub => write!(f, "sub"),
            RiscvOpType::Xor => write!(f, "xor"),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum RiscvReg {
    A0 = 0, A1, A2, A3, A4, A5, A6, A7,
    T0, T1, T2, T3, T4, T5, T6,

    X0, SP, RA, FP,
}

#[derive(PartialEq, Eq)]
pub enum RiscvRegKeeper {
    Caller,  // 调用者
    Callee,  // 被调用者
    None,
}

static ALL_USE_REGS: [RiscvReg; 14] = [
    RiscvReg::A0, RiscvReg::A1, RiscvReg::A2, RiscvReg::A3, RiscvReg::A4, RiscvReg::A5, RiscvReg::A6, RiscvReg::A7,
    RiscvReg::T1, RiscvReg::T2, RiscvReg::T3, RiscvReg::T4, RiscvReg::T5, RiscvReg::T6,
];

static PARAM_REGS: [RiscvReg; 8] = [
    RiscvReg::A0, RiscvReg::A1, RiscvReg::A2, RiscvReg::A3, RiscvReg::A4, RiscvReg::A5, RiscvReg::A6, RiscvReg::A7,
];

impl RiscvReg {
    pub fn all_use_regs() -> Vec<RiscvReg> {
        ALL_USE_REGS.to_vec()
    }

    pub fn get_reg_with_idx(idx: u32) -> RiscvReg {
        ALL_USE_REGS[idx as usize].clone()
    }

    pub fn get_param_reg_with_idx(idx: u32) -> RiscvReg {
        PARAM_REGS[idx as usize].clone()
    }

    pub fn get_reg_keeper(&self) -> RiscvRegKeeper { 
        match self {
            RiscvReg::A0 | RiscvReg::A1 | RiscvReg::A2 | RiscvReg::A3 | RiscvReg::A4 | RiscvReg::A5 | RiscvReg::A6 | RiscvReg::A7 => RiscvRegKeeper::Caller,
            RiscvReg::T1 | RiscvReg::T2 | RiscvReg::T3 | RiscvReg::T4 | RiscvReg::T5 | RiscvReg::T6 => RiscvRegKeeper::Caller,
            RiscvReg::T0 => RiscvRegKeeper::Caller,
            RiscvReg::X0 => RiscvRegKeeper::None, 
            RiscvReg::SP => RiscvRegKeeper::Callee,
            RiscvReg::RA => RiscvRegKeeper::Caller,
            RiscvReg::FP => RiscvRegKeeper::Callee,
        }
    }
}

impl fmt::Display for RiscvReg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RiscvReg::A0 => write!(f, "a0"),
            RiscvReg::A1 => write!(f, "a1"),
            RiscvReg::A2 => write!(f, "a2"),
            RiscvReg::A3 => write!(f, "a3"),
            RiscvReg::A4 => write!(f, "a4"),
            RiscvReg::A5 => write!(f, "a5"),
            RiscvReg::A6 => write!(f, "a6"),
            RiscvReg::A7 => write!(f, "a7"),
            RiscvReg::T0 => write!(f, "t0"),
            RiscvReg::T1 => write!(f, "t1"),
            RiscvReg::T2 => write!(f, "t2"),
            RiscvReg::T3 => write!(f, "t3"),
            RiscvReg::T4 => write!(f, "t4"),
            RiscvReg::T5 => write!(f, "t5"),
            RiscvReg::T6 => write!(f, "t6"),
            RiscvReg::X0 => write!(f, "x0"),
            RiscvReg::SP => write!(f, "sp"),
            RiscvReg::RA => write!(f, "ra"),
            RiscvReg::FP => write!(f, "fp"),
        }
    }
}

pub struct RiscvOpRegImmInstr {
    pub op_type: RiscvOpType,
    pub reg: RiscvReg,
    pub imm: i32,
}

impl RiscvInstr for RiscvOpRegImmInstr {
    fn to_string(&self) -> String {
        format!("  {} {}, {}", self.op_type, self.reg, self.imm)
    }
}

pub struct RiscvOpRegRegInstr {
    pub op_type: RiscvOpType,
    pub reg1: RiscvReg,
    pub reg2: RiscvReg,
}

impl RiscvInstr for RiscvOpRegRegInstr {
    fn to_string(&self) -> String {
        format!("  {} {}, {}", self.op_type, self.reg1, self.reg2)
    }
}

pub struct RiscvOpRegRegRegInstr {
    pub op_type: RiscvOpType,
    pub rd: RiscvReg,
    pub rs1: RiscvReg,
    pub rs2: RiscvReg,
} 

impl RiscvInstr for RiscvOpRegRegRegInstr {
    fn to_string(&self) -> String {
        format!("  {} {}, {}, {}", self.op_type, self.rd, self.rs1, self.rs2)
    }
}

pub struct RiscvLoadStoreInstr {
    pub op_type: RiscvOpType,
    pub rd: RiscvReg,
    pub rs: RiscvReg,
    pub imm: i32,
}

impl RiscvInstr for RiscvLoadStoreInstr {
    fn to_string(&self) -> String {
        format!("  {} {}, {}({})", self.op_type, self.rd, self.imm, self.rs)
    }
}

pub struct RiscvOpRegRegImmInstr {
    pub op_type: RiscvOpType,
    pub rd: RiscvReg, 
    pub rs: RiscvReg,
    pub imm: i32,
}

impl RiscvInstr for RiscvOpRegRegImmInstr {
    fn to_string(&self) -> String {
        format!("  {} {}, {}, {}", self.op_type, self.rd, self.rs, self.imm)
    }
}

pub struct RiscvOpRegTagInstr {
    pub op_type: RiscvOpType,
    pub rs: RiscvReg, 
    pub tag: String,
}

impl RiscvInstr for RiscvOpRegTagInstr {
    fn to_string(&self) -> String {
        format!("  {} {}, {}", self.op_type, self.rs, self.tag)
    }
}

pub struct RiscvOpTagInstr {
    pub op_type: RiscvOpType,
    pub tag: String,
}

impl RiscvInstr for RiscvOpTagInstr {
    fn to_string(&self) -> String {
        format!("  {} {}", self.op_type, self.tag)
    }
}