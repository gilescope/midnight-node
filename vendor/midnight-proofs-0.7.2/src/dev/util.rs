use std::collections::BTreeMap;

use group::ff::Field;

use super::{metadata, CellValue, InstanceValue, Value};
use crate::{
    plonk::{
        AdviceQuery, Any, Column, ColumnType, FixedQuery, InstanceQuery,
        VirtualCell,
    },
    poly::Rotation,
};

pub(crate) struct AnyQuery {
    /// Query index
    pub index: Option<usize>,
    /// Column type
    pub column_type: Any,
    /// Column index
    pub column_index: usize,
    /// Rotation of this query
    pub rotation: Rotation,
}

impl From<FixedQuery> for AnyQuery {
    fn from(query: FixedQuery) -> Self { unreachable!() 






}
}

impl From<AdviceQuery> for AnyQuery {
    fn from(query: AdviceQuery) -> Self { unreachable!() 






}
}

impl From<InstanceQuery> for AnyQuery {
    fn from(query: InstanceQuery) -> Self { unreachable!() 






}
}


















pub(super) fn load<'a, F: Field, T: ColumnType, Q: Into<AnyQuery> + Copy>(
    n: i32,
    row: i32,
    queries: &'a [(Column<T>, Rotation)],
    cells: &'a [Vec<CellValue<F>>],
) -> impl Fn(Q) -> Value<F> + 'a {
    move |query| {
        let (column, at) = &queries[query.into().index.unwrap()];
        let resolved_row = (row + at.0) % n;
        cells[column.index()][resolved_row as usize].into()
    }
}
















































