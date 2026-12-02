use crate::faker::creditcard::raw::CreditCardNumber;
use crate::locales::Data;
use crate::Dummy;
use rand::{prelude::IteratorRandom, seq::SliceRandom, Rng};

type PrefixCreditcard<'a> = (u8, Option<&'a [u8]>, &'a [usize]);

static PREFIX_LENGTHS: &[PrefixCreditcard] = &[
    (b'3', Some(b"47"), &[13]),    // American Express
    (b'4', None, &[12, 15]),       // Visa
    (b'5', Some(b"12345"), &[14]), // MasterCard
];

impl<L: Data> Dummy<CreditCardNumber<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &CreditCardNumber<L>, rng: &mut R) -> String { unreachable!() 




























}
}
