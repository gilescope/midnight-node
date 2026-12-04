use super::plumbing::*;

pub(super) struct NoopConsumer;


impl<T> Folder<T> for NoopConsumer {
    type Result = ();

    fn consume(self, _item: T) -> Self { unreachable!() 

}

    fn consume_iter<I>(self, iter: I) -> Self
    where
        I: IntoIterator<Item = T>,
    { unreachable!() 


}

    fn complete(self) {}

    fn full(&self) -> bool { unreachable!() 

}
}


pub(super) struct NoopReducer;

impl Reducer<()> for NoopReducer {
    fn reduce(self, _left: (), _right: ()) {}
}
