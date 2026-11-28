use crate::faker::job::raw::*;
use crate::locales::Data;
use crate::{Dummy, Fake};
use rand::seq::SliceRandom;
use rand::Rng;

impl<L: Data> Dummy<Seniority<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Seniority<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<Seniority<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Seniority<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<Field<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Field<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<Field<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Field<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<Position<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Position<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<Position<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Position<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data + Copy> Dummy<Title<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &Title<L>, rng: &mut R) -> Self { unreachable!() 




}
}
