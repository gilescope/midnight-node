use std::{collections::HashMap, rc::Rc};

use crate::ast::{Name, Program, Term, Unique};

#[derive(Eq, Hash, PartialEq, Clone)]
pub struct InternKey {
    name: String,
    previous_unique: Unique,
}

pub struct CodeGenInterner {
    identifiers: HashMap<InternKey, Unique>,
    current: Unique,
}

impl Default for CodeGenInterner {
    fn default() -> Self { unreachable!() 

}
}

/// Interner that uses previous uniques to prevent future unique collisions
/// when performing optimizations
impl CodeGenInterner {
    pub fn new() -> Self { unreachable!() 




}

    pub fn program(&mut self, program: &mut Program<Name>) { unreachable!() 

}

    pub fn term(&mut self, term: &mut Term<Name>) { unreachable!() 




































}

    pub fn intern(&mut self, text: String, previous_unique: Unique) -> Unique { unreachable!() 
















}

    pub fn current_unique(&self) -> Unique { unreachable!() 

}
}
