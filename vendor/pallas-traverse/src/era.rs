use std::fmt::{Display, Formatter};

use crate::{Era, Feature};

impl Era {
    #[allow(clippy::match_like_matches_macro)]
    pub fn has_feature(&self, feature: Feature) -> bool { unreachable!() 










}
}

// for consistency, we use the same tag convention used by the node's cbor
// encoding
impl TryFrom<u16> for Era {
    type Error = crate::Error;

    fn try_from(value: u16) -> Result<Self, Self::Error> { unreachable!() 











}
}

impl From<Era> for u16 {
    fn from(other: Era) -> Self { unreachable!() 









}
}

impl Display for Era {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result { unreachable!() 









}
}
