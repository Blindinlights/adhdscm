pub mod compiler;
pub mod opcode;
use std::{collections::HashMap, error::Error, fmt::Display, mem::replace};

use crate::{value::ScmValue, vm::opcode::Opcode};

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
    stack: Vec<ScmValue>,
    frames: Vec<StackFrame>,
}
#[derive(Clone, Copy, Debug)]
pub struct Instruction {
    op: Opcode,
    payload: usize,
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
    insts: Vec<Instruction>,
    func: (),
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
                    let sym = &self.constmap[inst.payload];
                    let v = self.stack.pop().expect("Stack underflow in StoreGlobal");
                    if let ScmValue::Symbol(s) = sym {
                        self.globals.insert(s.clone(), v);
                    } else {
                        panic!("StoreGlobal payload is not a symbol");
                    }
                }
                LoadGlobal => {
                    if let ScmValue::Symbol(ref s) = self.constmap[inst.payload] {
                        let v = self.globals.get(s).expect("Undefine symbol ").clone();
                        self.stack.push(v);
                    } else {
                        panic!("LoadGlobal payload not symbol");
                    }
                }
                Call => {
                    let v = self.stack.pop().expect("Satck Underflow");
                    if let ScmValue::Closure(x) = v {
                        assert!(payload == x.params.len());
                        let bc = x.byte_code.clone();
                        let insts = replace(&mut self.insts, bc);
                        let frame = StackFrame {
                            ip: self.ip,
                            sp: self.stack.len() - payload,
                            insts,
                            func: (),
                        };
                        self.frames.push(frame);
                        self.ip = 0;
                    } else {
                        panic!("Call value is not a Closure");
                    }
                }
                Return => {
                    let ret_v = self.stack.pop().expect("Stack Underflow");
                    let frame = self.frames.pop().expect("Frame ");
                    self.stack.truncate(frame.sp);
                    let _ = replace(&mut self.insts, frame.insts);
                    self.ip = frame.ip;
                    self.stack.push(ret_v);
                }
                LoadLocal => {
                    let frame = self.frames.last().expect("Underflow");
                    let v = self.stack[frame.sp + payload].clone();
                    self.stack.push(v);
                }
                StoreLocal => {
                    let frame = self.frames.last().expect("Underflow");
                    let v = self.stack.pop().expect("Satck Underflow");
                    self.stack[frame.sp + payload] = v;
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
            stack: vec![],
            frames: vec![],
            globals: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{env::Env, num::Number, value::Closure};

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
        let closure = Closure {
            params: vec![foo.clone(), foo.clone()],
            body: Box::new(crate::ast::Expr::Nil),
            byte_code: closure,
            env: Env::new(None),
        };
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
