use super::ExtField;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubicExtField<F: ff::Field> {
    pub(crate) c0: F,
    pub(crate) c1: F,
    pub(crate) c2: F,
}

pub trait CubicSparseMul {
    type Base: ExtField;

    fn mul_by_1(lhs: &CubicExtField<Self::Base>, c1: &Self::Base) -> CubicExtField<Self::Base> { unreachable!() 











}

    fn mul_by_01(
        lhs: &CubicExtField<Self::Base>,
        c0: &Self::Base,
        c1: &Self::Base,
    ) -> CubicExtField<Self::Base> { unreachable!() 













}
}

pub trait CubicExtFieldArith {
    type Base: ExtField;

    fn mul_assign(lhs: &mut CubicExtField<Self::Base>, rhs: &CubicExtField<Self::Base>) { unreachable!() 
















}

    fn square_assign(el: &mut CubicExtField<Self::Base>) { unreachable!() 











}
}

impl<F: ff::Field> CubicExtField<F> {
    #[inline]
    pub const fn new(c0: F, c1: F, c2: F) -> Self {
        Self { c0, c1, c2 }
    }

    #[inline]
    pub const fn zero() -> Self {
        Self {
            c0: F::ZERO,
            c1: F::ZERO,
            c2: F::ZERO,
        }
    }

    #[inline]
    pub const fn one() -> Self {
        Self {
            c0: F::ONE,
            c1: F::ZERO,
            c2: F::ZERO,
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
}

impl<F: ff::Field> CubicExtField<F>
where
    Self: CubicExtFieldArith<Base = F>,
{
    pub fn mul(&self, rhs: &Self) -> Self { unreachable!() 



}

    pub fn mul_assign(&mut self, rhs: &Self) { unreachable!() 

}

    pub fn square(el: &Self) -> Self { unreachable!() 



}

    pub fn square_assign(&mut self) { unreachable!() 

}
}

impl<F: ExtField> ff::Field for CubicExtField<F>
where
    CubicExtField<F>: CubicExtFieldArith<Base = F> + ExtField, /* kind of cyclic being
                                                                * `ExtField: Field` but it seems
                                                                * alright */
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

impl<F: ff::Field> subtle::ConditionallySelectable for CubicExtField<F> {
    fn conditional_select(a: &Self, b: &Self, choice: subtle::Choice) -> Self { unreachable!() 





}
}

impl<F: ff::Field> subtle::ConstantTimeEq for CubicExtField<F> {
    fn ct_eq(&self, other: &Self) -> subtle::Choice { unreachable!() 

}
}
