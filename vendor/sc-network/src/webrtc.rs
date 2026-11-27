// This file is part of Substrate.

// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! WebRTC address detection. The DTLS transport went with litep2p; see `NetworkConfiguration::validate_and_complete_webrtc_addresses`.

use sc_network_types::multiaddr::{Multiaddr, Protocol};

/// Whether `address` contains the `webrtc-direct` transport
pub(crate) fn is_webrtc_address(address: &Multiaddr) -> bool {
	address.iter().any(|protocol| matches!(protocol, Protocol::WebRTCDirect))
}
