// Take a look at the license at the top of the repository in the LICENSE file.

use std::fs::{read, read_to_string};

pub(crate) struct MotherboardInner;

impl MotherboardInner {
    pub(crate) fn new() -> Option<Self> { unreachable!() 

}

    pub(crate) fn asset_tag(&self) -> Option<String> { unreachable!() 



}

    pub(crate) fn name(&self) -> Option<String> { unreachable!() 








}

    pub(crate) fn vendor_name(&self) -> Option<String> { unreachable!() 




}

    pub(crate) fn version(&self) -> Option<String> { unreachable!() 



}

    pub(crate) fn serial_number(&self) -> Option<String> { unreachable!() 



}
}

// Parses the first entry of the file `/proc/device-tree/compatible`, to extract the vendor and
// motherboard name. This file contains several `\0` separated strings; the first one include the
// vendor and the motherboard name, separated by a comma.
//
// According to the specification: https://github.com/devicetree-org/devicetree-specification
// a compatible string must contain only one comma.
fn parse_device_tree_compatible() -> Option<(String, String)> { unreachable!() 






}
