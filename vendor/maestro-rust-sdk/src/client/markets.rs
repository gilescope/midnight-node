use crate::models::markets::{DexPairOHLC, DexPairOHLCParameters};

use super::maestro::Maestro;
use std::{error::Error, fmt::Display};

impl Maestro {
    /// Returns market activity in candlestick OHLC format for a specific DEX and token pair
    pub async fn markets_dex_pair_ohlc(
        &self,
        dex: impl Display,
        pair: impl Display,
        parameters: Option<DexPairOHLCParameters>,
    ) -> Result<Vec<DexPairOHLC>, Box<dyn Error>> { unreachable!() 








}
}
