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
        "ret".to_string()
    }
}

pub enum RiscvOpType {
    LoadImm,
}

impl fmt::Display for RiscvOpType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RiscvOpType::LoadImm => write!(f, "li"),
        }
    }
}

pub enum RiscvReg {
    A0,
}

impl fmt::Display for RiscvReg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RiscvReg::A0 => write!(f, "a0"),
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
        format!(" {} {}, {}", self.op_type, self.reg, self.imm)
    }
}