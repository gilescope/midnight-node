use crate::fees::{min_fee_for_size, LinearFee};
use crate::serialization::map_names::{TxBodyNames, WitnessSetNames};
use crate::*;
use num_traits::ToPrimitive;
use std::collections::HashSet;
use crate::builders::fakes::fake_private_key;

pub(super) struct CborCalculator();

const MAX_INLINE_ENCODING: u64 = 23;

impl CborCalculator {
    // According to the CBOR spec, the maximum size of a inlined CBOR value is 23 bytes.
    // Otherwise, the value is encoded as pair of type and value.
    pub(super) fn get_struct_size(items_count: u64) -> usize { unreachable!() 











}

    pub(super) fn get_wrapped_struct_size(items_count: u64) -> usize { unreachable!() 




}

    pub(super) fn get_tag_size(tag: u64) -> usize { unreachable!() 

}

    pub(super) fn get_coin_size(coin: &Coin) -> usize { unreachable!() 

}

    pub(super) fn get_address_size(address: &Address) -> usize { unreachable!() 

}

    pub(super) fn get_fake_vkey_size() -> usize { unreachable!() 



}

    pub(super) fn get_boostrap_witness_size(address: &ByronAddress) -> usize { unreachable!() 







}

    pub(super) fn get_output_size(address: &Address) -> usize { unreachable!() 





}

    pub(super) fn get_value_struct_size(ada_only: bool) -> usize { unreachable!() 







}

    pub(super) fn get_bare_tx_body_size(body_fields: &HashSet<TxBodyNames>) -> usize { unreachable!() 




























}

    pub(super) fn get_witnesses_set_struct_size(
        witnesses_fields: &HashSet<WitnessSetNames>,
    ) -> usize { unreachable!() 





}

    pub(super) fn get_bare_tx_size(has_auxiliary: bool) -> usize { unreachable!() 







}

    //TODO: extract iterative logic from estimate_output_cost and estimate_fee to separate function
    pub(super) fn estimate_output_cost(
        used_coins: &Coin,
        output_size: usize,
        data_cost: &DataCost,
    ) -> Result<(Coin, usize), JsError> { unreachable!() 




















}

    pub(super) fn estimate_fee(
        tx_size_without_fee: usize,
        min_dependable_amount: Option<Coin>,
        dependable_amount: Option<Coin>,
        fee_algo: &LinearFee,
    ) -> Result<(Coin, usize), JsError> { unreachable!() 






























}

    //if we get ada from somewhere for fee, that means that we reduce size of it can be reduced
    //by this logic we try to track this
    fn recalc_size_with_dependable_value(
        size: usize,
        current_cost: &Coin,
        min_dependable_amount: Option<Coin>,
        dependable_amount: Option<Coin>,
    ) -> Result<usize, JsError> { unreachable!() 













}
}
