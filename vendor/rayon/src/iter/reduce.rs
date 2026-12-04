use super::plumbing::*;
use super::ParallelIterator;


struct ReduceConsumer<'r, R, ID> {
    identity: &'r ID,
    reduce_op: &'r R,
}

impl<'r, R, ID> Copy for ReduceConsumer<'r, R, ID> {}

impl<'r, R, ID> Clone for ReduceConsumer<'r, R, ID> {
    fn clone(&self) -> Self { unreachable!() 

}
}




struct ReduceFolder<'r, R, T> {
    reduce_op: &'r R,
    item: T,
}

