use whisky_common::{TransactionInfo, UTxO};

use crate::blockfrost::models::{BlockfrostTxInfo, BlockfrostTxUtxoOutputs, BlockfrostUtxo};

pub fn blockfrost_txinfo_to_txinfo(
    blockfrost_tx_info: BlockfrostTxInfo,
    inputs: Vec<UTxO>,
    outputs: Vec<UTxO>,
) -> TransactionInfo { unreachable!() 

















}

pub fn blockfrost_tx_output_utxo_to_blockfrost_utxo(
    utxo: &BlockfrostTxUtxoOutputs,
    tx_hash: &str,
) -> BlockfrostUtxo { unreachable!() 











}
