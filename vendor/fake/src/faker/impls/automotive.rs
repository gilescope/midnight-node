use crate::faker::automotive::raw::*;
use crate::locales::FR_FR;
use crate::Dummy;
use rand::prelude::SliceRandom;
use rand::Rng;
use std::char;

/* ABC without I, O and U
As with the SIV system, The letters I and O were never used because they could be confused with other characters, like 1 and 0.
ref https://en.wikipedia.org/wiki/Vehicle_registration_plates_of_France

The letter U where also not used because it could be confused with V letter.
ref on french wikipedia article https://fr.wikipedia.org/wiki/Plaque_d%27immatriculation_fran%C3%A7aise
*/



















impl Dummy<LicencePlate<FR_FR>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &LicencePlate<FR_FR>, rng: &mut R) -> Self { unreachable!() 


}
}
