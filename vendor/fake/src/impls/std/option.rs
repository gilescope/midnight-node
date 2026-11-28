use crate::{faker::boolean::en::Boolean, Dummy, Fake, Faker};
use rand::Rng;

impl<T, U> Dummy<U> for Option<T>
where
    T: Dummy<U>,
{
    fn dummy_with_rng<R: Rng + ?Sized>(config: &U, rng: &mut R) -> Self { unreachable!() 





}
}

#[derive(Debug)]
pub struct Optional<T>(pub Option<T>);

impl<T> From<Optional<T>> for Option<T> {
    fn from(opt: Optional<T>) -> Self { unreachable!() 

}
}

#[derive(Debug)]
pub struct Opt<T>(pub T, pub u8);

impl<T, U> Dummy<Opt<U>> for Optional<T>
where
    T: Dummy<U>,
{
    fn dummy_with_rng<R: Rng + ?Sized>(config: &Opt<U>, rng: &mut R) -> Self { unreachable!() 





}
}
