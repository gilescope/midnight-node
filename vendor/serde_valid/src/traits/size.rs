use std::collections::BTreeMap;
use std::collections::HashMap;

pub trait Size {
    fn size(&self) -> usize;
}

impl<K, V> Size for HashMap<K, V> {
    fn size(&self) -> usize { unreachable!() 

}
}

impl<K, V> Size for BTreeMap<K, V> {
    fn size(&self) -> usize { unreachable!() 

}
}

impl Size for serde_json::Map<String, serde_json::Value> {
    fn size(&self) -> usize { unreachable!() 

}
}
