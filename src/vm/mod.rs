pub mod compiler;
pub mod opcode;
use std::{collections::HashMap, fmt::Display, rc::Rc};

use crate::{
    error::EvalError,
    value::{self, Closure, ScmValue},
    vm::opcode::Opcode,
};

type Res<T> = Result<T, EvalError>;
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
    fn pop_stack(&mut self, context: &'static str) -> Res<ScmValue> {
        self.stack
            .pop()
            .ok_or_else(|| EvalError::Reason(format!("stack underflow in {}", context)))
    }

    fn pop_n_numbers(&mut self, n: usize, op_name: &'static str) -> Res<Vec<crate::num::Number>> {
        let mut values = Vec::with_capacity(n);
        for _ in 0..n {
            let value = self.pop_stack(op_name)?;
            let ScmValue::Number(number) = value else {
                return Err(EvalError::TypeError {
                    expected: "number",
                    got: value.to_string(),
                });
            };
            values.push(number);
        }
        values.reverse();
        Ok(values)
    }

    pub fn run(&mut self) -> Res<ScmValue> {
        use Opcode::*;
        loop {
            if self.ip >= self.insts.len() {
                return Err(EvalError::Reason(
                    "instruction pointer out of bounds".to_string(),
                ));
            }
            let inst = self.insts[self.ip];
            self.ip += 1;
            let payload = inst.payload;
            match inst.op {
                Const => {
                    let v = self.constmap.get(payload).ok_or_else(|| {
                        EvalError::Reason(format!("const payload out of bounds: {}", payload))
                    })?;
                    let v = v.clone();
                    self.stack.push(v);
                }
                Halt => {
                    return Ok(self.stack.pop().unwrap_or(ScmValue::Void));
                }
                Add => {
                    let mut sum = crate::num::Number::zero();
                    for _ in 0..payload {
                        let v = self.pop_stack("Add")?;
                        match v {
                            ScmValue::Number(n) => {
                                sum = sum + n;
                            }
                            other => {
                                return Err(EvalError::TypeError {
                                    expected: "number",
                                    got: other.to_string(),
                                });
                            }
                        }
                    }
                    self.stack.push(ScmValue::Number(sum));
                }
                Sub => {
                    if payload == 0 {
                        return Err(EvalError::ArityError {
                            expected: "at least 1",
                            got: 0,
                        });
                    }
                    let mut args = self.pop_n_numbers(payload, "Sub")?;
                    let first = args.remove(0);
                    let acc = if args.is_empty() {
                        first.neg()
                    } else {
                        args.into_iter().fold(first, |acc, arg| acc - arg)
                    };
                    self.stack.push(ScmValue::Number(acc));
                }
                Mul => {
                    let args = self.pop_n_numbers(payload, "Mul")?;
                    let acc = args
                        .into_iter()
                        .fold(crate::num::Number::one(), |acc, arg| acc * arg);
                    self.stack.push(ScmValue::Number(acc));
                }
                Div => {
                    if payload == 0 {
                        return Err(EvalError::ArityError {
                            expected: "at least 1",
                            got: 0,
                        });
                    }
                    let mut args = self.pop_n_numbers(payload, "Div")?;
                    let first = args.remove(0);
                    let acc = if args.is_empty() {
                        crate::num::Number::one() / first
                    } else {
                        args.into_iter().fold(first, |acc, arg| acc / arg)
                    };
                    self.stack.push(ScmValue::Number(acc));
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
                Nil => {
                    self.stack.push(ScmValue::Nil);
                }
                Jmp => {
                    self.ip = payload;
                }
                JmpIfFalse => {
                    let v = self.pop_stack("JmpIfFalse")?;
                    if let ScmValue::Boolean(false) = v {
                        self.ip = payload;
                    }
                }
                StoreGlobal => {
                    let sym = self.constmap.get(payload).ok_or_else(|| {
                        EvalError::Reason(format!("const payload out of bounds: {}", payload))
                    })?;
                    let symbol = if let ScmValue::Symbol(s) = sym {
                        s.clone()
                    } else {
                        return Err(EvalError::Reason(
                            "StoreGlobal payload is not a symbol".to_string(),
                        ));
                    };
                    let v = self.pop_stack("StoreGlobal")?;
                    self.globals.insert(symbol, v);
                }
                LoadGlobal => {
                    let sym = self.constmap.get(payload).ok_or_else(|| {
                        EvalError::Reason(format!("const payload out of bounds: {}", payload))
                    })?;
                    if let ScmValue::Symbol(s) = sym {
                        let v = self
                            .globals
                            .get(s)
                            .cloned()
                            .ok_or_else(|| EvalError::UndefinedSymbol(s.clone()))?;
                        self.stack.push(v);
                    } else {
                        return Err(EvalError::Reason(
                            "LoadGlobal payload is not a symbol".to_string(),
                        ));
                    }
                }
                Call => {
                    if self.stack.len() < payload + 1 {
                        return Err(EvalError::Reason("stack underflow in Call".to_string()));
                    }
                    let call_sp = self.stack.len() - 1 - payload;
                    let callee =
                        self.stack.get(call_sp).cloned().ok_or_else(|| {
                            EvalError::Reason("stack underflow in Call".to_string())
                        })?;

                    match callee {
                        ScmValue::Closure(closure) => {
                            let value::Closure {
                                arity,
                                ip,
                                upvalues,
                                ..
                            } = closure;
                            if payload != arity {
                                return Err(EvalError::ArityError {
                                    expected: "closure arity",
                                    got: payload,
                                });
                            }
                            let frame = StackFrame {
                                ip: self.ip,
                                sp: self.sp,
                                upvalues: self.upvalues.take(),
                            };
                            self.upvalues = upvalues.clone();
                            self.frames.push(frame);
                            self.sp = call_sp;
                            self.ip = ip;
                        }
                        ScmValue::Builtin(func) => {
                            let args = self.stack[(call_sp + 1)..].to_vec();
                            self.stack.truncate(call_sp);
                            let ret = func(args)?;
                            self.stack.push(ret);
                        }
                        other => {
                            return Err(EvalError::NotAFunction(other.to_string()));
                        }
                    }
                }
                Return => {
                    let ret_v = self.pop_stack("Return")?;
                    let frame = self
                        .frames
                        .pop()
                        .ok_or_else(|| EvalError::Reason("return without frame".to_string()))?;
                    self.stack.truncate(self.sp);
                    self.ip = frame.ip;
                    self.sp = frame.sp;
                    self.upvalues = frame.upvalues;
                    self.stack.push(ret_v);
                }
                LoadLocal => {
                    let idx = self.sp + payload + 1;
                    let v = self.stack.get(idx).cloned().ok_or_else(|| {
                        EvalError::Reason("local index out of bounds".to_string())
                    })?;
                    self.stack.push(v);
                }
                StoreLocal => {
                    let v = self.pop_stack("StoreLocal")?;
                    let idx = self.sp + payload + 1;
                    let slot = self.stack.get_mut(idx).ok_or_else(|| {
                        EvalError::Reason("local index out of bounds".to_string())
                    })?;
                    *slot = v;
                }
                LoadUpValue => {
                    let upvalues = self.upvalues.as_ref().ok_or_else(|| {
                        EvalError::Reason("no upvalues in current frame".to_string())
                    })?;
                    let v = upvalues.get(payload).cloned().ok_or_else(|| {
                        EvalError::Reason("upvalue index out of bounds".to_string())
                    })?;
                    self.stack.push(v);
                }

                NewClosure => {
                    let v = self
                        .constmap
                        .get(payload)
                        .ok_or_else(|| {
                            EvalError::Reason(format!("const payload out of bounds: {}", payload))
                        })?
                        .clone();
                    if let ScmValue::Closure(Closure {
                        arity,
                        ip,
                        up_counts,
                        ..
                    }) = v
                    {
                        let mut upvalues = vec![];

                        for _ in 0..up_counts {
                            upvalues.push(self.pop_stack("NewClosure")?);
                        }
                        upvalues.reverse();
                        let v = ScmValue::Closure(Closure {
                            arity,
                            ip,
                            upvalues: Some(Rc::new(upvalues)),
                            up_counts,
                        });
                        self.stack.push(v);
                    } else {
                        return Err(EvalError::Reason(
                            "NewClosure payload is not closure".to_string(),
                        ));
                    }
                }
                Cons => {
                    let cdr = self.pop_stack("Cons")?;
                    let car = self.pop_stack("Cons")?;
                    self.stack.push(ScmValue::Pair(Rc::new(car), Rc::new(cdr)));
                }
                Car => {
                    let pair = self.pop_stack("Car")?;
                    match pair {
                        ScmValue::Pair(car, _) => self.stack.push(car.as_ref().clone()),
                        other => {
                            return Err(EvalError::TypeError {
                                expected: "pair",
                                got: other.to_string(),
                            });
                        }
                    }
                }
                Cdr => {
                    let pair = self.pop_stack("Cdr")?;
                    match pair {
                        ScmValue::Pair(_, cdr) => self.stack.push(cdr.as_ref().clone()),
                        other => {
                            return Err(EvalError::TypeError {
                                expected: "pair",
                                got: other.to_string(),
                            });
                        }
                    }
                }

                PushNil => self.stack.push(ScmValue::Nil),
            }
        }
    }
    pub fn new(insts: Vec<Instruction>, constmap: Vec<ScmValue>) -> Self {
        Self::with_state(insts, constmap, HashMap::new(), 0)
    }

    pub fn with_state(
        insts: Vec<Instruction>,
        constmap: Vec<ScmValue>,
        globals: HashMap<String, ScmValue>,
        ip: usize,
    ) -> Self {
        Self {
            constmap,
            insts,
            ip,
            sp: 0,
            stack: vec![],
            frames: vec![],
            globals,
            upvalues: None,
        }
    }

    pub fn into_globals(self) -> HashMap<String, ScmValue> {
        self.globals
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
            .map(|(op, payload)| Instruction::new(op, payload))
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
        let insts = build_insts(vec![
            (Opcode::Const, 0),
            (Opcode::Const, 1),
            (Opcode::Add, 2),
            (Opcode::Halt, 0),
        ]);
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
        let insts = build_insts(vec![
            (Opcode::False, 0),
            (Opcode::StoreGlobal, 0),
            (Opcode::LoadGlobal, 0),
            (Opcode::JmpIfFalse, 6),
            (Opcode::Const, 1),
            (Opcode::Jmp, 7),
            (Opcode::Const, 2),
            (Opcode::Halt, 0),
        ]);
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
        let insts = build_insts(vec![
            (Const, 1),
            (StoreGlobal, 0),
            (LoadGlobal, 0),
            (Const, 2),
            (Const, 3),
            (Call, 2),
            (Halt, 0),
            (LoadLocal, 0),
            (LoadLocal, 1),
            (Opcode::Add, 2),
            (Return, 0),
        ]);
        let closure = Closure {
            arity: 2,
            ip: 7,
            upvalues: None,
            up_counts: 0,
        };
        let consts = vec![
            ScmValue::Symbol("f".into()),
            ScmValue::Closure(closure),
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

    #[test]
    fn test_vm_exec_pop_opcode() {
        let insts = build_insts(vec![(Const, 0), (Pop, 0), (Const, 1), (Halt, 0)]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(1)),
            ScmValue::Number(Number::from_int(2)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(2)));
    }

    #[test]
    fn test_vm_exec_nil_opcode() {
        let insts = build_insts(vec![(Nil, 0), (Halt, 0)]);
        let consts = build_consts(vec![]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Nil);
    }

    #[test]
    fn test_vm_exec_new_closure_with_upvalues() {
        let insts = build_insts(vec![
            (Const, 0),
            (Const, 1),
            (NewClosure, 2),
            (Call, 0),
            (Halt, 0),
            (LoadUpValue, 0),
            (LoadUpValue, 1),
            (Add, 2),
            (Return, 0),
        ]);
        let closure = Closure {
            arity: 0,
            ip: 5,
            upvalues: None,
            up_counts: 2,
        };
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(3)),
            ScmValue::Number(Number::from_int(4)),
            ScmValue::Closure(closure),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(7)));
    }

    #[test]
    fn test_vm_call_local_offsets() {
        let insts = build_insts(vec![
            (Const, 0),
            (Const, 1),
            (Call, 1),
            (Halt, 0),
            (Const, 2),
            (StoreLocal, 0),
            (LoadLocal, 0),
            (Return, 0),
        ]);
        let closure = Closure {
            arity: 1,
            ip: 4,
            upvalues: None,
            up_counts: 0,
        };
        let consts = build_consts(vec![
            ScmValue::Closure(closure),
            ScmValue::Number(Number::from_int(7)),
            ScmValue::Number(Number::from_int(99)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(99)));
    }
}
