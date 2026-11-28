//! Internal supporting utilities

use pallas_primitives::{alonzo, babbage, byron, conway};

macro_rules! clone_tx_fn {
    ($fn_name:ident, $era:tt) => {
        fn $fn_name<'b>(block: &'b $era::MintedBlock, index: usize) -> Option<$era::MintedTx<'b>> {
            let transaction_body = block.transaction_bodies.get(index).cloned()?;

            let transaction_witness_set = block.transaction_witness_sets.get(index)?.clone();

            let success = !block
                .invalid_transactions
                .as_ref()
                .map(|x| x.contains(&(index as u32)))
                .unwrap_or(false);

            let auxiliary_data = block
                .auxiliary_data_set
                .iter()
                .find_map(|(idx, val)| {
                    if idx.eq(&(index as u32)) {
                        Some(val)
                    } else {
                        None
                    }
                })
                .cloned()
                .into();

            let x = $era::MintedTx {
                transaction_body,
                transaction_witness_set,
                success,
                auxiliary_data,
            };

            Some(x)
        }
    };
}

clone_tx_fn!(conway_clone_tx_at, conway);
clone_tx_fn!(babbage_clone_tx_at, babbage);
clone_tx_fn!(alonzo_clone_tx_at, alonzo);

























