use crate::faker::boolean::raw::*;
use crate::locales::Data;
use crate::{Dummy, Fake};
use rand::Rng;

impl<L: Data> Dummy<Boolean<L>> for bool {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &Boolean<L>, rng: &mut R) -> Self { unreachable!() 


}
}
