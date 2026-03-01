pub mod compiler;
pub mod opcode;
use std::{collections::HashMap, error::Error, fmt::Display, rc::Rc};

use crate::{
    value::{self, Closure, ScmValue},
    vm::opcode::Opcode,
};

type Res<T> = Result<T, Box<dyn Error>>;
#[allow(dead_code)]
pub struct VmCore {
    /// constant map
    constmap: Vec<ScmValue>,

    /// instructions
    insts: Vec<Instruction>,

    /// 全局变量
    globals: HashMap<String, ScmValue>,
    ip: usize,
    sp: usize,
    stack: Vec<ScmValue>,
    frames: Vec<StackFrame>,
    upvalues: Option<Rc<Vec<ScmValue>>>,
}
#[derive(Clone, Copy, Debug)]
pub struct Instruction {
    op: Opcode,
    payload: usize,
}
impl Instruction {
    pub fn new(op: Opcode, payload: usize) -> Self {
        Self { op, payload }
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {})", self.op, self.payload)
    }
}
#[allow(dead_code)]
pub struct StackFrame {
    ip: usize,
    sp: usize,
    upvalues: Option<Rc<Vec<ScmValue>>>,
}
impl VmCore {
    pub fn run(&mut self) -> Res<ScmValue> {
        use Opcode::*;
        loop {
            let inst = &self.insts[self.ip];
            self.ip += 1;
            let payload = inst.payload;
            match inst.op {
                Const => {
                    let v = self.constmap[payload].clone();
                    self.stack.push(v);
                }
                Halt => {
                    return Ok(self.stack.pop().unwrap_or(ScmValue::Void));
                }
                Add => {
                    if let Some(op2) = self.stack.pop()
                        && let Some(op1) = self.stack.pop()
                    {
                        let res = match (&op1, &op2) {
                            (ScmValue::Number(a), ScmValue::Number(b)) => {
                                ScmValue::Number(a.clone() + b.clone())
                            }
                            _ => {
                                let s = format!("wrong add oprand, Op1:{:?},Op2:{:?}", op1, op2);
                                eprintln!("{s}");
                                panic!()
                            }
                        };
                        self.stack.push(res);
                    }
                }
                Pop => {
                    self.stack.pop();
                }
                True => {
                    self.stack.push(ScmValue::Boolean(true));
                }
                False => {
                    self.stack.push(ScmValue::Boolean(false));
                }
                Void => {
                    self.stack.push(ScmValue::Void);
                }
                Jmp => {
                    self.ip = payload;
                }
                JmpIfFalse => {
                    let v = self.stack.pop().expect("Empty stack pop");
                    if let ScmValue::Boolean(false) = v {
                        self.ip = payload;
                    }
                }
                StoreGlobal => {
                    let sym = &self.constmap[payload];
                    let v = self.stack.pop().expect("Stack underflow in StoreGlobal");
                    if let ScmValue::Symbol(s) = sym {
                        self.globals.insert(s.clone(), v);
                    } else {
                        panic!("StoreGlobal payload is not a symbol");
                    }
                }
                LoadGlobal => {
                    if let ScmValue::Symbol(ref s) = self.constmap[payload] {
                        let v = self.globals.get(s).expect("Undefine symbol ").clone();
                        self.stack.push(v);
                    } else {
                        panic!("LoadGlobal payload is not a symbol");
                    }
                }
                Call => {
                    let sp = self.stack.len() - 1 - payload;
                    let v = self.stack.get(sp).expect("Stack Underflow");
                    if let ScmValue::Closure(closure) = v {
                        let value::Closure {
                            arity,
                            ip,
                            upvalues,
                            ..
                        } = closure;
                        assert!(payload == *arity);
                        let frame = StackFrame {
                            ip: self.ip,
                            sp: self.sp,
                            upvalues: self.upvalues.take(),
                        };
                        self.upvalues = upvalues.clone();
                        self.frames.push(frame);
                        self.sp = sp;
                        self.ip = *ip;
                    } else {
                        panic!("Call payload is not a Closure");
                    }
                }
                Return => {
                    let ret_v = self.stack.pop().expect("Stack Underflow");
                    let frame = self.frames.pop().expect("Frame ");
                    self.stack.truncate(self.sp);
                    self.ip = frame.ip;
                    self.sp = frame.sp;
                    self.upvalues = frame.upvalues;
                    self.stack.push(ret_v);
                }
                LoadLocal => {
                    let v = self.stack[self.sp + payload].clone();
                    self.stack.push(v);
                }
                StoreLocal => {
                    let v = self.stack.pop().expect("Satck Underflow");
                    self.stack[self.sp + payload] = v;
                }
                LoadUpValue => {
                    let upvalues = self.upvalues.as_ref().expect("Load up values in closure");
                    let v = upvalues[payload].clone();
                    self.stack.push(v);
                }

                NewClosure => {
                    let v = &self.constmap[payload];
                    if let ScmValue::Closure(Closure {
                        arity,
                        ip,
                        up_counts,
                        ..
                    }) = v
                    {
                        let mut upvalues = vec![];

                        for _ in 0..*up_counts {
                            upvalues.push(self.stack.pop().expect("Stack Undeflow"));
                        }
                        let v = ScmValue::Closure(Closure {
                            arity: *arity,
                            ip: *ip,
                            upvalues: Some(Rc::new(upvalues)),
                            up_counts: *up_counts,
                        });
                        self.stack.push(v);
                    }
                }

                _ => todo!(),
            }
        }
    }
    pub fn new(insts: Vec<Instruction>, constmap: Vec<ScmValue>) -> Self {
        Self {
            constmap,
            insts,
            ip: 0,
            sp: 0,
            stack: vec![],
            frames: vec![],
            globals: HashMap::new(),
            upvalues: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::num::Number;

    use super::*;
    use crate::vm::Opcode::*;

    fn build_insts(pairs: Vec<(Opcode, usize)>) -> Vec<Instruction> {
        pairs
            .into_iter()
            .map(|(op, payload)| Instruction { op, payload })
            .collect()
    }

    fn build_consts(values: Vec<ScmValue>) -> Vec<ScmValue> {
        values
    }

    fn run_vm(insts: Vec<Instruction>, consts: Vec<ScmValue>) -> ScmValue {
        let mut vm = VmCore::new(insts, consts);
        vm.run().unwrap()
    }

    #[test]
    fn test_add_opcode() {
        let insts = vec![
            Instruction {
                op: Opcode::Const,
                payload: 0,
            },
            Instruction {
                op: Opcode::Const,
                payload: 1,
            },
            Instruction {
                op: Opcode::Add,
                payload: 0,
            },
            Instruction {
                op: Opcode::Halt,
                payload: 0,
            },
        ];
        let consts = vec![
            ScmValue::Number(Number::from_inexact(3.0)),
            ScmValue::Number(Number::from_inexact(5.0)),
        ];
        let mut vm = VmCore::new(insts, consts);
        let result = vm.run().unwrap();
        assert_eq!(result, ScmValue::Number(Number::from_inexact(8.0)));
    }

    #[test]
    fn test_define_and_if() {
        let insts = vec![
            Instruction {
                op: Opcode::False,
                payload: 0,
            },
            Instruction {
                op: Opcode::StoreGlobal,
                payload: 0,
            },
            Instruction {
                op: Opcode::LoadGlobal,
                payload: 0,
            },
            Instruction {
                op: Opcode::JmpIfFalse,
                payload: 6,
            },
            Instruction {
                op: Opcode::Const,
                payload: 1,
            },
            Instruction {
                op: Opcode::Jmp,
                payload: 7,
            },
            Instruction {
                op: Opcode::Const,
                payload: 2,
            },
            Instruction {
                op: Opcode::Halt,
                payload: 0,
            },
        ];
        let consts = vec![
            ScmValue::Symbol("x".to_string()),
            ScmValue::Number(Number::from_inexact(1.0)),
            ScmValue::Number(Number::from_inexact(2.0)),
        ];
        let mut vm = VmCore::new(insts, consts);
        let result = vm.run().unwrap();
        assert_eq!(result, ScmValue::Number(Number::from_inexact(2.0)));
    }

    #[test]
    #[allow(unreachable_code, unused_variables)]
    fn test_call_return() {
        let closure = vec![
            Instruction {
                op: LoadLocal,
                payload: 0,
            },
            Instruction {
                op: LoadLocal,
                payload: 1,
            },
            Instruction {
                op: Opcode::Add,
                payload: 0,
            },
            Instruction {
                op: Return,
                payload: 0,
            },
        ];
        let foo = String::from("foo");
        let closure = todo!();
        let closure = ScmValue::Closure(closure);

        let insts = vec![
            Instruction {
                op: Const,
                payload: 1,
            },
            Instruction {
                op: StoreGlobal,
                payload: 0,
            },
            Instruction {
                op: Const,
                payload: 2,
            },
            Instruction {
                op: Const,
                payload: 3,
            },
            Instruction {
                op: LoadGlobal,
                payload: 0,
            },
            Instruction {
                op: Call,
                payload: 2,
            },
            Instruction {
                op: Halt,
                payload: 0,
            },
        ];
        let consts = vec![
            ScmValue::Symbol("f".into()),
            closure,
            ScmValue::Number(Number::from_int(5)),
            ScmValue::Number(Number::from_int(6)),
        ];

        let mut vm = VmCore::new(insts, consts);
        let result = vm.run().unwrap();
        assert_eq!(result, ScmValue::Number(Number::from_int(11)));
    }

    #[test]
    fn test_vm_exec_if_true_branch() {
        let insts = build_insts(vec![
            (True, 0),
            (JmpIfFalse, 6),
            (Const, 0),
            (Const, 1),
            (Add, 2),
            (Jmp, 9),
            (Const, 2),
            (Const, 3),
            (Add, 2),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(10)),
            ScmValue::Number(Number::from_int(20)),
            ScmValue::Number(Number::from_int(100)),
            ScmValue::Number(Number::from_int(200)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(30)));
    }

    #[test]
    fn test_vm_exec_if_false_branch() {
        let insts = build_insts(vec![
            (False, 0),
            (JmpIfFalse, 6),
            (Const, 0),
            (Const, 1),
            (Add, 2),
            (Jmp, 9),
            (Const, 2),
            (Const, 3),
            (Add, 2),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(1)),
            ScmValue::Number(Number::from_int(2)),
            ScmValue::Number(Number::from_int(3)),
            ScmValue::Number(Number::from_int(4)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(7)));
    }

    #[test]
    fn test_vm_exec_if_no_else_false_cond() {
        let insts = build_insts(vec![
            (False, 0),
            (JmpIfFalse, 6),
            (Const, 0),
            (Const, 1),
            (Add, 2),
            (Jmp, 7),
            (Void, 0),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(5)),
            ScmValue::Number(Number::from_int(5)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Void);
    }

    #[test]
    fn test_vm_exec_if_no_else_true_cond() {
        let insts = build_insts(vec![
            (True, 0),
            (JmpIfFalse, 6),
            (Const, 0),
            (Const, 1),
            (Add, 2),
            (Jmp, 7),
            (Void, 0),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(15)),
            ScmValue::Number(Number::from_int(25)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(40)));
    }
}
