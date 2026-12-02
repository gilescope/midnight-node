use crate::faker::lorem::raw::*;
use crate::locales::Data;
use crate::{Dummy, Fake};
use rand::seq::SliceRandom;
use rand::Rng;

impl<L: Data> Dummy<Word<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Word<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<Word<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Word<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data + Copy> Dummy<Words<L>> for Vec<String> {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &Words<L>, rng: &mut R) -> Self { unreachable!() 







}
}

impl<L: Data + Copy> Dummy<Sentence<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &Sentence<L>, rng: &mut R) -> Self { unreachable!() 







}
}

impl<L: Data + Copy> Dummy<Sentences<L>> for Vec<String> {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &Sentences<L>, rng: &mut R) -> Self { unreachable!() 







}
}

impl<L: Data + Copy> Dummy<Paragraph<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &Paragraph<L>, rng: &mut R) -> Self { unreachable!() 







}
}

impl<L: Data + Copy> Dummy<Paragraphs<L>> for Vec<String> {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &Paragraphs<L>, rng: &mut R) -> Self { unreachable!() 







}
}
