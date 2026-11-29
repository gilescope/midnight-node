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

    




    




    



    


}
