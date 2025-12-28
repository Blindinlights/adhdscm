use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::value::Value;

#[derive(Debug, Clone)]
pub struct Env {
    pub parent: Option<Rc<RefCell<Env>>>,
    pub vars: HashMap<String, Value>,
}
impl Env {
    pub fn new(parent: Option<Rc<RefCell<Env>>>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            parent,
            vars: HashMap::new(),
        }))
    }
    pub fn get(&self, id: &str) -> Option<Value> {
        self.vars.get(id).cloned().or_else(|| {
            self.parent
                .as_ref()
                .and_then(|parent| parent.borrow().get(id))
        })
    }
    pub fn insert(&mut self, id: String, value: Value) -> Option<Value> {
        self.vars.insert(id.to_owned(), value)
    }
}
