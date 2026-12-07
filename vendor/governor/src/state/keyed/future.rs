use std::prelude::v1::*;

use crate::{
    clock, errors::InsufficientCapacity, middleware::RateLimitingMiddleware,
    state::keyed::KeyedStateStore, Jitter, NotUntil, RateLimiter,
};
use futures_timer::Delay;
use std::{hash::Hash, num::NonZeroU32};

#[cfg(feature = "std")]
/// # Keyed rate limiters - `async`/`await`
impl<K, S, C, MW> RateLimiter<K, S, C, MW>
where
    K: Hash + Eq + Clone,
    S: KeyedStateStore<K>,
    C: clock::ReasonablyRealtime,
    MW: RateLimitingMiddleware<C::Instant, NegativeOutcome = NotUntil<C::Instant>>,
{
    












    




























    















    

























}
