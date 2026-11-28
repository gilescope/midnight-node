use crate::collections::HashMap;
use crate::executable::Selection;
use crate::executable::SelectionSet;
use crate::request::RequestError;
use crate::validation::Valid;
use crate::ExecutableDocument;
use crate::Name;

const MAX_LISTS_DEPTH: u32 = 3;

pub(super) fn check_selection_set<'doc>(
    document: &'doc Valid<ExecutableDocument>,
    fragment_depths: &mut HashMap<&'doc Name, u32>,
    depth_so_far: u32,
    selection_set: &'doc SelectionSet,
) -> Result<u32, RequestError> { unreachable!() 

































































}
