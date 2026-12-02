use crate::{
    ecmult::ECMultContext,
    group::{Affine, Jacobian},
    scalar::Scalar,
};
use digest::{generic_array::GenericArray, Digest};

impl ECMultContext {
    pub fn ecdh_raw<D: Digest + Default>(
        &self,
        point: &Affine,
        scalar: &Scalar,
    ) -> Option<GenericArray<u8, D::OutputSize>> { unreachable!() 






















}
}
