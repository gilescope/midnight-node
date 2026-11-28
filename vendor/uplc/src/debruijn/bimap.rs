use std::collections::HashMap;

use crate::ast::Unique;

use super::Level;

#[derive(Debug)]

pub struct BiMap {
    left: HashMap<Unique, Level>,
    right: HashMap<Level, Unique>,
}

impl BiMap {
    pub(super) fn new() -> Self {
        BiMap {
            right: HashMap::new(),
            left: HashMap::new(),
        }
    }

    pub(super) fn insert(&mut self, unique: Unique, level: Level) { unreachable!() 


}

    pub(super) fn remove(&mut self, unique: Unique, level: Level) { unreachable!() 


}

    pub(super) fn get(&self, unique: &Unique) -> Option<&Level> { unreachable!() 

}

    pub(super) fn get_right(&self, level: &Level) -> Option<&Unique> { unreachable!() 

}
}
