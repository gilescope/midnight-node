use crate::faker::administrative::raw::*;
use crate::locales::FR_FR;
use crate::Dummy;
use rand::seq::SliceRandom;
use rand::Rng;

// ref https://fr.wikipedia.org/wiki/Num%C3%A9rotation_des_d%C3%A9partements_fran%C3%A7ais










impl Dummy<HealthInsuranceCode<FR_FR>> for String {
    fn dummy_with_rng<R: Rng + ?Sized>(_: &HealthInsuranceCode<FR_FR>, rng: &mut R) -> Self { unreachable!() 
























}
}
