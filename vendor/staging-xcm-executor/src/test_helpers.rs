// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Polkadot.

// Polkadot is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// Polkadot is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with Polkadot.  If not, see <http://www.gnu.org/licenses/>.

//! Helper datatypes for XCM.

use super::*;
use alloc::boxed::Box;
use frame_support::traits::tokens::imbalance::{
	ImbalanceAccounting, UnsafeConstructorDestructor, UnsafeManualAccounting,
};

/// Mock credit for tests
pub struct MockCredit(pub u128);

impl UnsafeConstructorDestructor<u128> for MockCredit {
	fn unsafe_clone(&self) -> Box<dyn ImbalanceAccounting<u128>> { unreachable!() 

}
	fn forget_imbalance(&mut self) -> u128 { unreachable!() 



}
}

impl UnsafeManualAccounting<u128> for MockCredit {
	fn saturating_subsume(&mut self, mut other: Box<dyn ImbalanceAccounting<u128>>) { unreachable!() 

}
}

impl ImbalanceAccounting<u128> for MockCredit {
	fn amount(&self) -> u128 { unreachable!() 

}
	fn saturating_take(&mut self, amount: u128) -> Box<dyn ImbalanceAccounting<u128>> { unreachable!() 



}
}

pub fn mock_asset_to_holding(asset: Asset) -> AssetsInHolding { unreachable!() 










}
