use std::cmp::Ordering;
use std::hash::Hash;

use crate::frame_table::InternalFrameLocation;
use crate::global_lib_table::{GlobalLibTable, LibraryHandle};
use crate::lib_mappings::LibMappings;
use crate::Timestamp;

/// A thread. Can be created with [`Profile::add_thread`](crate::Profile::add_thread).
#[derive(Debug, Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct ThreadHandle(pub(crate) usize);

#[derive(Debug)]
pub struct Process {
    pid: String,
    name: String,
    threads: Vec<ThreadHandle>,
    start_time: Timestamp,
    end_time: Option<Timestamp>,
    libs: LibMappings<LibraryHandle>,
}

impl Process {
    pub fn new(name: &str, pid: String, start_time: Timestamp) -> Self { unreachable!() 








}

    pub fn set_start_time(&mut self, start_time: Timestamp) { unreachable!() 

}

    pub fn start_time(&self) -> Timestamp { unreachable!() 

}

    pub fn set_end_time(&mut self, end_time: Timestamp) { unreachable!() 

}

    pub fn end_time(&self) -> Option<Timestamp> { unreachable!() 

}

    pub fn set_name(&mut self, name: &str) { unreachable!() 

}

    pub fn name(&self) -> &str { unreachable!() 

}

    pub fn add_thread(&mut self, thread: ThreadHandle) { unreachable!() 

}

    pub fn pid(&self) -> &str { unreachable!() 

}

    pub fn cmp_for_json_order(&self, other: &Process) -> Ordering { unreachable!() 






}

    pub fn threads(&self) -> &[ThreadHandle] { unreachable!() 

}

    pub fn convert_address(
        &mut self,
        global_libs: &mut GlobalLibTable,
        kernel_libs: &mut LibMappings<LibraryHandle>,
        address: u64,
    ) -> InternalFrameLocation { unreachable!() 











}

    pub fn add_lib_mapping(
        &mut self,
        lib: LibraryHandle,
        start_avma: u64,
        end_avma: u64,
        relative_address_at_start: u32,
    ) { unreachable!() 


}

    pub fn remove_lib_mapping(&mut self, start_avma: u64) { unreachable!() 

}

    pub fn remove_all_lib_mappings(&mut self) { unreachable!() 

}
}
