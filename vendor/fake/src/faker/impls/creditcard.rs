use crate::faker::creditcard::raw::CreditCardNumber;
use crate::locales::Data;
use crate::Dummy;
use rand::Rng;









impl<L: Data> Dummy<CreditCardNumber<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &CreditCardNumber<L>, rng: &mut R) -> String { unreachable!() 




























}
}
