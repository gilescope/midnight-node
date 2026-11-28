// Copyright 2017-2021 Parity Technologies (UK) Ltd.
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

#[cfg(feature = "async_channel")]
use async_channel::{
	bounded as bounded_channel, Receiver, Sender, TryRecvError, TrySendError as ChannelTrySendError,
};

#[cfg(feature = "futures_channel")]
use futures::{
	channel::mpsc::channel as bounded_channel,
	channel::mpsc::{Receiver, Sender, TryRecvError, TrySendError as FuturesTrySendError},
	sink::SinkExt,
};

use futures::{
	stream::Stream,
	task::{Context, Poll},
};
use std::{pin::Pin, result};

use super::{prepare_with_tof, MaybeTimeOfFlight, Meter};

/// Create a pair of `MeteredSender` and `MeteredReceiver`. No priorities are provided
pub fn channel<T>(capacity: usize) -> (MeteredSender<T>, MeteredReceiver<T>) { unreachable!() 







}

/// Create a pair of `MeteredSender` and `MeteredReceiver`. Priority channel is provided
pub fn channel_with_priority<T>(
	capacity_bulk: usize,
	capacity_priority: usize,
) -> (MeteredSender<T>, MeteredReceiver<T>) { unreachable!() 












}

/// A receiver tracking the messages consumed by itself.
#[derive(Debug)]
pub struct MeteredReceiver<T> {
	// count currently contained messages
	meter: Meter,
	bulk_channel: Receiver<MaybeTimeOfFlight<T>>,
	priority_channel: Option<Receiver<MaybeTimeOfFlight<T>>>,
}

/// A bounded channel error
#[derive(thiserror::Error, Debug)]
pub enum SendError<T> {
	#[error("Bounded channel has been closed")]
	Closed(T),
	#[error("Bounded channel has been closed and the original message is lost")]
	Terminated,
}

impl<T> SendError<T> {
	/// Returns the inner value.
	pub fn into_inner(self) -> Option<T> { unreachable!() 




}
}

/// A bounded channel error when trying to send a message (transparently wraps the inner error type)
#[derive(thiserror::Error, Debug)]
pub enum TrySendError<T> {
	#[error("Bounded channel has been closed")]
	Closed(T),
	#[error("Bounded channel is full")]
	Full(T),
}

#[cfg(feature = "async_channel")]
impl<T> From<ChannelTrySendError<MaybeTimeOfFlight<T>>> for TrySendError<T> {
	fn from(error: ChannelTrySendError<MaybeTimeOfFlight<T>>) -> Self { unreachable!() 




}
}

#[cfg(feature = "async_channel")]
impl<T> From<ChannelTrySendError<T>> for TrySendError<T> {
	fn from(error: ChannelTrySendError<T>) -> Self { unreachable!() 




}
}

#[cfg(feature = "futures_channel")]
impl<T> From<FuturesTrySendError<MaybeTimeOfFlight<T>>> for TrySendError<T> {
	fn from(error: FuturesTrySendError<MaybeTimeOfFlight<T>>) -> Self { unreachable!() 








}
}

#[cfg(feature = "futures_channel")]
impl<T> From<FuturesTrySendError<T>> for TrySendError<T> {
	fn from(error: FuturesTrySendError<T>) -> Self { unreachable!() 







}
}

impl<T> TrySendError<T> {
	/// Returns the inner value.
	pub fn into_inner(self) -> T { unreachable!() 




}

	/// Returns `true` if we could not send to channel as it was full
	pub fn is_full(&self) -> bool { unreachable!() 




}

	/// Returns `true` if we could not send to channel as it was disconnected
	pub fn is_disconnected(&self) -> bool { unreachable!() 




}

	/// Transform the inner value.
	pub fn transform_inner<U, F>(self, f: F) -> TrySendError<U>
	where
		F: FnOnce(T) -> U,
	{ unreachable!() 




}

	/// Transform the inner value, fail-able version.
	pub fn try_transform_inner<U, F, E>(self, f: F) -> std::result::Result<TrySendError<U>, E>
	where
		F: FnOnce(T) -> std::result::Result<U, E>,
		E: std::fmt::Debug + std::error::Error + Send + Sync + 'static,
	{ unreachable!() 




}
}

/// Error when receiving from a closed bounded channel
#[derive(thiserror::Error, PartialEq, Eq, Clone, Copy, Debug)]
pub struct RecvError {}

impl std::fmt::Display for RecvError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unreachable!() 

}
}

#[cfg(feature = "async_channel")]
impl From<async_channel::RecvError> for RecvError {
	fn from(_: async_channel::RecvError) -> Self { unreachable!() 

}
}

impl<T> std::ops::Deref for MeteredReceiver<T> {
	type Target = Receiver<MaybeTimeOfFlight<T>>;
	fn deref(&self) -> &Self::Target { unreachable!() 

}
}

impl<T> std::ops::DerefMut for MeteredReceiver<T> {
	fn deref_mut(&mut self) -> &mut Self::Target { unreachable!() 

}
}

impl<T> Stream for MeteredReceiver<T> {
	type Item = T;
	fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> { unreachable!() 










}

	/// Don't rely on the unreliable size hint.
	fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
}

impl<T> MeteredReceiver<T> {
	fn maybe_meter_tof(&mut self, maybe_value: Option<MaybeTimeOfFlight<T>>) -> Option<T> { unreachable!() 















}

	/// Get an updated accessor object for all metrics collected.
	pub fn meter(&self) -> &Meter { unreachable!() 






}

	/// Attempt to receive the next item.
	/// This function returns:
	///
	///    `Ok(Some(t))` when message is fetched
	///    `Ok(None)` when channel is closed and no messages left in the queue
	///    `Err(e)` when there are no messages available, but channel is not yet closed
	#[cfg(feature = "futures_channel")]
	pub fn try_next(&mut self) -> Result<Option<T>, TryRecvError> { unreachable!() 











}

	/// Attempt to receive the next item.
	/// This function returns:
	///
	///    `Ok(Some(t))` when message is fetched
	///    `Ok(None)` when channel is closed and no messages left in the queue
	///    `Err(e)` when there are no messages available, but channel is not yet closed
	#[cfg(feature = "async_channel")]
	pub fn try_next(&mut self) -> Result<Option<T>, TryRecvError> { unreachable!() 












}

	/// Receive the next item.
	#[cfg(feature = "async_channel")]
	pub async fn recv(&mut self) -> Result<T, RecvError> { unreachable!() 

















}

	/// Attempt to receive the next item without blocking
	#[cfg(feature = "async_channel")]
	pub fn try_recv(&mut self) -> Result<T, TryRecvError> { unreachable!() 

















}

	#[cfg(feature = "async_channel")]
	/// Returns the current number of messages in the channel
	pub fn len(&self) -> usize { unreachable!() 

}

	#[cfg(feature = "futures_channel")]
	/// Returns the current number of messages in the channel based on meter approximation
	pub fn len(&self) -> usize { unreachable!() 

}
}

impl<T> futures::stream::FusedStream for MeteredReceiver<T> {
	fn is_terminated(&self) -> bool { unreachable!() 


}
}

/// The sender component, tracking the number of items
/// sent across it.
#[derive(Debug)]
pub struct MeteredSender<T> {
	meter: Meter,
	bulk_channel: Sender<MaybeTimeOfFlight<T>>,
	priority_channel: Option<Sender<MaybeTimeOfFlight<T>>>,
}

impl<T> Clone for MeteredSender<T> {
	fn clone(&self) -> Self { unreachable!() 





}
}

impl<T> std::ops::Deref for MeteredSender<T> {
	type Target = Sender<MaybeTimeOfFlight<T>>;
	fn deref(&self) -> &Self::Target { unreachable!() 

}
}

impl<T> std::ops::DerefMut for MeteredSender<T> {
	fn deref_mut(&mut self) -> &mut Self::Target { unreachable!() 

}
}

impl<T> MeteredSender<T> {
	/// Get an updated accessor object for all metrics collected.
	pub fn meter(&self) -> &Meter { unreachable!() 





}

	/// Send message in bulk channel, wait until capacity is available.
	pub async fn send(&mut self, msg: T) -> result::Result<(), SendError<T>>
	where
		Self: Unpin,
	{ unreachable!() 

}

	/// Send message in priority channel (if configured), wait until capacity is available.
	pub async fn priority_send(&mut self, msg: T) -> result::Result<(), SendError<T>>
	where
		Self: Unpin,
	{ unreachable!() 

}

	async fn send_inner(
		&mut self,
		msg: T,
		use_priority_channel: bool,
	) -> result::Result<(), SendError<T>>
	where
		Self: Unpin,
	{ unreachable!() 
















}

	// A helper routine to send a message to the channel after `try_send` returned that a channel is full
	#[cfg(feature = "async_channel")]
	async fn send_to_channel(
		&mut self,
		msg: MaybeTimeOfFlight<T>,
		use_priority_channel: bool,
	) -> result::Result<(), SendError<T>> { unreachable!() 














}

	#[cfg(feature = "futures_channel")]
	async fn send_to_channel(
		&mut self,
		msg: MaybeTimeOfFlight<T>,
		use_priority_channel: bool,
	) -> result::Result<(), SendError<T>> { unreachable!() 













}

	/// Attempt to send message or fail immediately.
	pub fn try_send(&mut self, msg: T) -> result::Result<(), TrySendError<T>> { unreachable!() 





}

	/// Attempt to send message or fail immediately.
	pub fn try_priority_send(&mut self, msg: T) -> result::Result<(), TrySendError<T>> { unreachable!() 










}

	#[cfg(feature = "async_channel")]
	/// Returns the current number of messages in the channel
	pub fn len(&self) -> usize { unreachable!() 

}

	#[cfg(feature = "futures_channel")]
	/// Returns the current number of messages in the channel based on meter approximation
	pub fn len(&self) -> usize { unreachable!() 

}
}
