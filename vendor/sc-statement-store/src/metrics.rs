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

//! Statement store Prometheus metrics.

use std::sync::Arc;

use prometheus_endpoint::{
	prometheus::HistogramTimer, register, Counter, CounterVec, Gauge, Histogram, HistogramOpts,
	Opts, PrometheusError, Registry, U64,
};

#[derive(Clone, Default)]
pub struct MetricsLink(Arc<Option<Metrics>>);

impl MetricsLink {
	pub fn new(registry: Option<&Registry>) -> Self { unreachable!() 







}

	pub fn report(&self, do_this: impl FnOnce(&Metrics)) { unreachable!() 



}

	pub fn start_submit_timer(&self) -> Option<HistogramTimer> { unreachable!() 

}

	pub fn start_check_expiration_timer(&self) -> Option<HistogramTimer> { unreachable!() 




}
}

/// Statement store Prometheus metrics.
pub struct Metrics {
	pub submitted_statements: Counter<U64>,
	pub validations_invalid: CounterVec<U64>,
	pub statements_pruned: Counter<U64>,
	pub statements_total: Gauge<U64>,
	pub bytes_total: Gauge<U64>,
	pub accounts_total: Gauge<U64>,
	pub expired_total: Gauge<U64>,
	pub capacity_statements: Gauge<U64>,
	pub capacity_bytes: Gauge<U64>,
	pub rejections: CounterVec<U64>,
	pub internal_errors: CounterVec<U64>,
	pub known_statements: CounterVec<U64>,
	pub submit_duration_seconds: Histogram,
	pub check_expiration_duration_seconds: Histogram,
	pub statements_expired_total: Counter<U64>,
}

impl Metrics {
	pub fn register(registry: &Registry) -> Result<Self, PrometheusError> { unreachable!() 






























































































































}
}
