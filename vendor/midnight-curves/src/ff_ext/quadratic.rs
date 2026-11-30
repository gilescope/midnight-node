use ff::Field;
use subtle::{Choice, CtOption};

use super::{
    cubic::{CubicExtField, CubicSparseMul},
    ExtField,
};

pub trait QuadSparseMul {
    type Base: ExtField;

    fn mul_by_014(
        lhs: &mut QuadExtField<CubicExtField<Self::Base>>,
        c0: &Self::Base,
        c1: &Self::Base,
        c4: &Self::Base,
    ) where
        CubicExtField<Self::Base>: CubicSparseMul<Base = Self::Base> + ExtField,
    { unreachable!() 






}

    fn mul_by_034(
        lhs: &mut QuadExtField<CubicExtField<Self::Base>>,
        c0: &Self::Base,
        c3: &Self::Base,
        c4: &Self::Base,
    ) where
        CubicExtField<Self::Base>: CubicSparseMul<Base = Self::Base> + ExtField,
    { unreachable!() 










}
}

// Algorithm 9 of https://eprint.iacr.org/2012/685.pdf
pub fn sqrt_algo9<F: ExtField, S: AsRef<[u64]>>(
    e: &QuadExtField<F>,
    q_minus_3_over_4: S,
    q_minus_1_over_2: S,
) -> subtle::CtOption<QuadExtField<F>>
where
    QuadExtField<F>: QuadExtFieldArith<Base = F> + ExtField,
{ unreachable!() 



































}

// Algorithm 10 of https://eprint.iacr.org/2012/685.pdf
pub fn sqrt_algo10<F: ExtField, S: AsRef<[u64]>>(
    el: &QuadExtField<F>,
    precompute_e: &QuadExtField<F>,
    precompute_f: &QuadExtField<F>,
    q_minus_1_over_4: S,
) -> subtle::CtOption<QuadExtField<F>>
where
    QuadExtField<F>: QuadExtFieldArith<Base = F> + ExtField,
{ unreachable!() 




























}

pub enum SQRT<F: Field> {
    Algorithm9 {
        q_minus_3_over_4: &'static [u64],
        q_minus_1_over_2: &'static [u64],
    },
    Algorithm10 {
        precompute_e: QuadExtField<F>,
        precompute_f: QuadExtField<F>,
        q_minus_1_over_4: &'static [u64],
    },
    Unimplemented,
}

pub trait QuadExtFieldArith {
    type Base: ExtField;
    const SQRT: SQRT<Self::Base> = SQRT::Unimplemented;

    fn mul_assign(lhs: &mut QuadExtField<Self::Base>, rhs: &QuadExtField<Self::Base>) { unreachable!() 




}

    fn square_assign(el: &mut QuadExtField<Self::Base>) { unreachable!() 





}
}

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct QuadExtField<F: ff::Field> {
    pub(crate) c0: F,
    pub(crate) c1: F,
}

impl<F: ff::Field> QuadExtField<F> {
    #[inline]
    pub const fn new(c0: F, c1: F) -> Self {
        Self { c0, c1 }
    }

    #[inline]
    pub const fn zero() -> Self {
        Self {
            c0: F::ZERO,
            c1: F::ZERO,
        }
    }

    #[inline]
    pub const fn one() -> Self {
        Self {
            c0: F::ONE,
            c1: F::ZERO,
        }
    }

    #[inline]
    pub fn double(&self) -> Self { unreachable!() 




}

    #[inline]
    pub fn add(&self, other: &Self) -> Self { unreachable!() 




}

    #[inline]
    pub fn sub(&self, other: &Self) -> Self { unreachable!() 




}

    #[inline]
    pub fn neg(&self) -> Self { unreachable!() 




}

    #[inline]
    pub fn conjugate(&mut self) { unreachable!() 

}
}

impl<F: ExtField> QuadExtField<F>
where
    Self: QuadExtFieldArith<Base = F>,
{
    pub fn mul(&self, rhs: &Self) -> Self { unreachable!() 



}

    pub fn mul_assign(&mut self, rhs: &Self) { unreachable!() 

}

    pub fn square(el: &Self) -> Self { unreachable!() 



}

    pub fn square_assign(&mut self) { unreachable!() 

}

    pub fn norm(&self) -> F { unreachable!() 

}
}

impl<F: ExtField> Field for QuadExtField<F>
where
    QuadExtField<F>: QuadExtFieldArith<Base = F> + ExtField,
{
    const ZERO: Self = Self::zero();
    const ONE: Self = Self::one();

    fn random(mut rng: impl rand_core::RngCore) -> Self { unreachable!() 

}

    fn is_zero(&self) -> subtle::Choice { unreachable!() 

}

    fn square(&self) -> Self { unreachable!() 

}

    fn double(&self) -> Self { unreachable!() 

}

    fn sqrt(&self) -> subtle::CtOption<Self> { unreachable!() 












}

    fn sqrt_ratio(_: &Self, _: &Self) -> (subtle::Choice, Self) { unreachable!() 

}

    fn invert(&self) -> subtle::CtOption<Self> { unreachable!() 




}
}

impl<F: ff::Field> subtle::ConditionallySelectable for QuadExtField<F> {
    fn conditional_select(a: &Self, b: &Self, choice: subtle::Choice) -> Self { unreachable!() 




}
}

impl<F: ff::Field> subtle::ConstantTimeEq for QuadExtField<F> {
    fn ct_eq(&self, other: &Self) -> subtle::Choice { unreachable!() 

}
}
