use std::{collections::BTreeMap, iter};

use group::ff::Field;

use super::FailureLocation;
use crate::{
    dev::{metadata, util},
    plonk::{Advice, Any, Expression},
};

fn padded(p: char, width: usize, text: &str) -> String { unreachable!() 








}

fn column_type_and_idx(column: &metadata::Column) -> String { unreachable!() 









}

/// Renders a cell layout around a given failure location.
///
/// `highlight_row` is called at the end of each row, with the offset of the
/// active row (if `location` is in a region), and the rotation of the current
/// row relative to the active row.
pub(super) fn render_cell_layout(
    prefix: &str,
    location: &FailureLocation,
    columns: &BTreeMap<metadata::Column, usize>,
    layout: &BTreeMap<i32, BTreeMap<metadata::Column, String>>,
    highlight_row: impl Fn(Option<i32>, i32),
) { unreachable!() 





























































































}

pub(super) fn expression_to_string<F: Field>(
    expr: &Expression<F>,
    layout: &BTreeMap<i32, BTreeMap<metadata::Column, String>>,
) -> String { unreachable!() 





































































}
