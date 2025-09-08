use koopa::ir::Type;

pub struct SysYDecl {
    pub name: String,
    pub params: Vec<Type>,
    pub ret_type: Type,
}

thread_local!{
    pub static SYSY_FUNCTIONS: [SysYDecl; 8] = [
        SysYDecl {
            name: "getint".to_string(),
            params: vec![],
            ret_type: Type::get_i32(),
        },
        SysYDecl {
            name: "getch".to_string(),
            params: vec![],
            ret_type: Type::get_i32(),
        },
        SysYDecl {
            name: "getarray".to_string(),
            params: vec![Type::get_pointer(Type::get_i32())],
            ret_type: Type::get_i32(),
        },
        SysYDecl {
            name: "putint".to_string(),
            params: vec![Type::get_i32()], 
            ret_type: Type::get_unit(),
        },
        SysYDecl {
            name: "putch".to_string(),
            params: vec![Type::get_i32()],
            ret_type: Type::get_unit(),
        },
        SysYDecl {
            name: "putarray".to_string(),
            params: vec![Type::get_i32(), Type::get_pointer(Type::get_i32())],
            ret_type: Type::get_unit(),
        },
        SysYDecl {
            name: "starttime".to_string(),
            params: vec![], 
            ret_type: Type::get_unit(),
        }, 
        SysYDecl {
            name: "stoptime".to_string(),
            params: vec![],
            ret_type: Type::get_unit(),
        },
    ];
}