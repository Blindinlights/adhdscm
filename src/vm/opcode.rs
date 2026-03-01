#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Opcode {
    Const,
    PushNil,
    Pushture,
    PushFalse,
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
}
