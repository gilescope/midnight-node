use std::{collections::HashMap, rc::Rc};

use crate::ast::{Name, Program, Term, Unique};

pub struct Interner {
    identifiers: HashMap<String, Unique>,
    current: Unique,
}

impl Default for Interner {
    fn default() -> Self { unreachable!() 

}
}

impl Interner {
    pub fn new() -> Self { unreachable!() 




}

    pub fn program(&mut self, program: &mut Program<Name>) { unreachable!() 

}

    pub fn term(&mut self, term: &mut Term<Name>) { unreachable!() 



































}

    pub fn intern(&mut self, text: &str) -> Unique { unreachable!() 











}

    pub fn current_unique(&self) -> Unique { unreachable!() 

}
}
