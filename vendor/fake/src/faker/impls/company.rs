use crate::faker::company::raw::*;
use crate::faker::name::raw::LastName;
use crate::locales::Data;
use crate::{Dummy, Fake};
use rand::seq::SliceRandom;
use rand::Rng;

impl<L: Data> Dummy<CompanySuffix<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &CompanySuffix<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<CompanySuffix<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &CompanySuffix<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data + Copy> Dummy<CompanyName<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &CompanyName<L>, rng: &mut R) -> Self { unreachable!() 





}
}

impl<L: Data> Dummy<Buzzword<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Buzzword<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<Buzzword<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Buzzword<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<BuzzwordMiddle<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BuzzwordMiddle<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<BuzzwordMiddle<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BuzzwordMiddle<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<BuzzwordTail<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BuzzwordTail<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<BuzzwordTail<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BuzzwordTail<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data + Copy> Dummy<CatchPhrase<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &CatchPhrase<L>, rng: &mut R) -> Self { unreachable!() 







}
}

impl<L: Data> Dummy<BsVerb<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BsVerb<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<BsVerb<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BsVerb<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<BsAdj<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BsAdj<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<BsAdj<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BsAdj<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<BsNoun<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BsNoun<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<BsNoun<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &BsNoun<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data + Copy> Dummy<Bs<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &Bs<L>, rng: &mut R) -> Self { unreachable!() 




}
}

impl<L: Data> Dummy<Profession<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Profession<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<Profession<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Profession<L>, rng: &mut R) -> Self { unreachable!() 

}
}

impl<L: Data> Dummy<Industry<L>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Industry<L>, rng: &mut R) -> Self { unreachable!() 


}
}

impl<L: Data> Dummy<Industry<L>> for &str {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Industry<L>, rng: &mut R) -> Self { unreachable!() 

}
}
