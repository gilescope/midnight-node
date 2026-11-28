use super::plumbing::*;

pub(super) struct NoopConsumer;

impl<T> Consumer<T> for NoopConsumer {
    type Folder = NoopConsumer;
    type Reducer = NoopReducer;
    type Result = ();

    fn split_at(self, _index: usize) -> (Self, Self, NoopReducer) { unreachable!() 

}

    fn into_folder(self) -> Self { unreachable!() 

}

    fn full(&self) -> bool { unreachable!() 

}
}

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

impl<T> UnindexedConsumer<T> for NoopConsumer {
    fn split_off_left(&self) -> Self { unreachable!() 

}

    fn to_reducer(&self) -> NoopReducer { unreachable!() 

}
}

pub(super) struct NoopReducer;

impl Reducer<()> for NoopReducer {
    fn reduce(self, _left: (), _right: ()) {}
}
