// Take a look at the license at the top of the repository in the LICENSE file.

use std::fs::{read, read_to_string};

pub(crate) struct MotherboardInner;

impl MotherboardInner {
    



    





    










    






    





    




}

// Parses the first entry of the file `/proc/device-tree/compatible`, to extract the vendor and
// motherboard name. This file contains several `\0` separated strings; the first one include the
// vendor and the motherboard name, separated by a comma.
//
// According to the specification: https://github.com/devicetree-org/devicetree-specification
// a compatible string must contain only one comma.








