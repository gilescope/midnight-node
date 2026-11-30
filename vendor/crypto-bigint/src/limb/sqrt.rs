//! Square root implementation for [`Limb`].

use super::Limb;
use crate::{CheckedSquareRoot, CtOption, FloorSquareRoot, U64};

impl CheckedSquareRoot for Limb {
    type Output = Self;

    fn checked_sqrt(&self) -> CtOption<Self::Output> { unreachable!() 

}

    fn checked_sqrt_vartime(&self) -> Option<Self::Output> { unreachable!() 



}
}

impl FloorSquareRoot for Limb {
    fn floor_sqrt(&self) -> Self::Output { unreachable!() 

}

    fn floor_sqrt_vartime(&self) -> Self::Output { unreachable!() 

}
}
