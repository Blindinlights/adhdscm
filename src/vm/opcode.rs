use strum::{AsRefStr, Display};
#[derive(Debug, Clone, Copy, PartialEq, Display, AsRefStr)]
#[non_exhaustive]
pub enum Opcode {
    Const,
    PushNil,
    Pop,

    LoadGlobal,
    StoreGlobal,
    LoadLocal,
    StoreLocal,

    Jmp,
    JmpIfFalse,

    Closure,
    Call,
    Return,

    Cons,
    Car,
    Cdr,

    Halt,

    Add,
    Sub,
    Mul,
    Div,

    True,
    False,
    Void,
    Nil,
}
