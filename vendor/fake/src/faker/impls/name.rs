use crate::faker::name::raw::*;
use crate::locales::Data;
use crate::{Dummy, Fake};
use rand::seq::SliceRandom;
use rand::Rng;

impl<L: Data> Dummy<FirstName<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &FirstName<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<FirstName<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &FirstName<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<LastName<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &LastName<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<LastName<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &LastName<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<Title<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Title<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<Title<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Title<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<Suffix<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Suffix<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<Suffix<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Suffix<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data + Copy> Dummy<Name<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &Name<L>, rng: &mut R) -> Self { unreachable!() 



}
}

impl<L: Data + Copy> Dummy<NameWithTitle<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &NameWithTitle<L>, rng: &mut R) -> Self { unreachable!() 




}
}
