//! An asynchronously awaitable semaphore for synchronization between concurrently
//! executing futures.

use crate::{
    intrusive_double_linked_list::{LinkedList, ListNode},
    utils::update_waker_ref,
    NoopLock,
};
use core::pin::Pin;
use futures_core::{
    future::{FusedFuture, Future},
    task::{Context, Poll, Waker},
};
use lock_api::{Mutex as LockApiMutex, RawMutex};

/// Tracks how the future had interacted with the semaphore
#[derive(PartialEq)]
enum PollState {
    /// The task has never interacted with the semaphore.
    New,
    /// The task was added to the wait queue at the semaphore.
    Waiting,
    /// The task had previously waited on the semaphore, but was notified
    /// that the semaphore was released in the meantime and that the task
    /// thereby could retry.
    Notified,
    /// The task had been polled to completion.
    Done,
}

/// Tracks the SemaphoreAcquireFuture waiting state.
struct WaitQueueEntry {
    /// The task handle of the waiting task
    task: Option<Waker>,
    /// Current polling state
    state: PollState,
    /// The amount of permits that should be obtained
    required_permits: usize,
}

impl WaitQueueEntry {
    /// Creates a new WaitQueueEntry
    fn new(required_permits: usize) -> WaitQueueEntry { unreachable!() 





}
}

/// Internal state of the `Semaphore`
struct SemaphoreState {
    is_fair: bool,
    permits: usize,
    waiters: LinkedList<WaitQueueEntry>,
}

impl SemaphoreState {
    fn new(is_fair: bool, permits: usize) -> Self { unreachable!() 





}

    /// Wakes up the last waiter and removes it from the wait queue
    fn wakeup_waiters(&mut self) { unreachable!() 











































}

    fn permits(&self) -> usize { unreachable!() 

}

    /// Releases a certain amount of permits back to the semaphore
    fn release(&mut self, permits: usize) { unreachable!() 








}

    /// Tries to acquire the given amount of permits synchronously.
    ///
    /// Returns true if the permits were obtained and false otherwise.
    fn try_acquire_sync(&mut self, required_permits: usize) -> bool { unreachable!() 














}

    /// Tries to acquire the Semaphore from a WaitQueueEntry.
    /// If it isn't available, the WaitQueueEntry gets added to the wait
    /// queue at the Semaphore, and will be signalled once ready.
    /// This function is only safe as long as the `wait_node`s address is guaranteed
    /// to be stable until it gets removed from the queue.
    unsafe fn try_acquire(
        &mut self,
        wait_node: &mut ListNode<WaitQueueEntry>,
        cx: &mut Context<'_>,
    ) -> Poll<()> { unreachable!() 




















































































}

    /// Tries to remove a waiter from the wait queue, and panics if the
    /// waiter is no longer valid.
    unsafe fn force_remove_waiter(
        &mut self,
        wait_node: &mut ListNode<WaitQueueEntry>,
    ) { unreachable!() 





}

    /// Removes the waiter from the list.
    /// This function is only safe as long as the reference that is passed here
    /// equals the reference/address under which the waiter was added.
    /// The waiter must not have been moved in between.
    fn remove_waiter(&mut self, wait_node: &mut ListNode<WaitQueueEntry>) { unreachable!() 

























}
}

/// An RAII guard returned by the `acquire` and `try_acquire` methods.
///
/// When this structure is dropped (falls out of scope),
/// the amount of permits that was used in the `acquire()` call will be released
/// back to the Semaphore.
pub struct GenericSemaphoreReleaser<'a, MutexType: RawMutex> {
    /// The Semaphore which is associated with this Releaser
    semaphore: &'a GenericSemaphore<MutexType>,
    /// The amount of permits to release
    permits: usize,
}

impl<MutexType: RawMutex> core::fmt::Debug
    for GenericSemaphoreReleaser<'_, MutexType>
{
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 

}
}

impl<MutexType: RawMutex> GenericSemaphoreReleaser<'_, MutexType> {
    /// Prevents the SemaphoreReleaser from automatically releasing the permits
    /// when it gets dropped.
    /// This is helpful if the permits must be acquired for a longer lifetime
    /// than the one of the SemaphoreReleaser.
    /// If this method is used it is important to release the acquired permits
    /// manually back to the Semaphore.
    pub fn disarm(&mut self) -> usize { unreachable!() 



}
}

impl<MutexType: RawMutex> Drop for GenericSemaphoreReleaser<'_, MutexType> {
    fn drop(&mut self) { unreachable!() 




}
}

/// A future which resolves when the target semaphore has been successfully acquired.
#[must_use = "futures do nothing unless polled"]
pub struct GenericSemaphoreAcquireFuture<'a, MutexType: RawMutex> {
    /// The Semaphore which should get acquired trough this Future
    semaphore: Option<&'a GenericSemaphore<MutexType>>,
    /// Node for waiting at the semaphore
    wait_node: ListNode<WaitQueueEntry>,
    /// Whether the obtained permits should automatically be released back
    /// to the semaphore.
    auto_release: bool,
}

// Safety: Futures can be sent between threads as long as the underlying
// semaphore is thread-safe (Sync), which allows to poll/register/unregister from
// a different thread.
unsafe impl<'a, MutexType: RawMutex + Sync> Send
    for GenericSemaphoreAcquireFuture<'a, MutexType>
{
}

impl<'a, MutexType: RawMutex> core::fmt::Debug
    for GenericSemaphoreAcquireFuture<'a, MutexType>
{
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 

}
}

impl<'a, MutexType: RawMutex> Future
    for GenericSemaphoreAcquireFuture<'a, MutexType>
{
    type Output = GenericSemaphoreReleaser<'a, MutexType>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { unreachable!() 





























}
}

impl<'a, MutexType: RawMutex> FusedFuture
    for GenericSemaphoreAcquireFuture<'a, MutexType>
{
    fn is_terminated(&self) -> bool { unreachable!() 

}
}

impl<'a, MutexType: RawMutex> Drop
    for GenericSemaphoreAcquireFuture<'a, MutexType>
{
    fn drop(&mut self) { unreachable!() 















}
}

/// A futures-aware semaphore.
pub struct GenericSemaphore<MutexType: RawMutex> {
    state: LockApiMutex<MutexType, SemaphoreState>,
}

// It is safe to send semaphores between threads, as long as they are not used and
// thereby borrowed
unsafe impl<MutexType: RawMutex + Send> Send for GenericSemaphore<MutexType> {}
// The Semaphore is thread-safe as long as the utilized Mutex is thread-safe
unsafe impl<MutexType: RawMutex + Sync> Sync for GenericSemaphore<MutexType> {}

impl<MutexType: RawMutex> core::fmt::Debug for GenericSemaphore<MutexType> {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 



}
}

impl<MutexType: RawMutex> GenericSemaphore<MutexType> {
    /// Creates a new futures-aware semaphore.
    ///
    /// `is_fair` defines whether the `Semaphore` should behave be fair regarding the
    /// order of waiters. A fair `Semaphore` will only allow the oldest waiter on
    /// a `Semaphore` to retry acquiring it once it's available again.
    /// Other waiters must wait until either this acquire attempt completes, and
    /// the `Semaphore` has enough permits after that, or until the
    /// [`SemaphoreAcquireFuture`] which tried to acquire the `Semaphore` is dropped.
    ///
    /// If the `Semaphore` isn't fair, waiters that wait for a high amount of
    /// permits might never succeed since the permits might be stolen in between
    /// by other waiters. Therefore use-cases which make use of very different
    /// amount of permits per acquire should use fair semaphores.
    /// For use-cases where each `acquire()` tries to acquire the same amount of
    /// permits an unfair `Semaphore` might provide throughput advantages.
    ///
    /// `permits` is the amount of permits that a semaphore should hold when
    /// created.
    pub fn new(is_fair: bool, permits: usize) -> GenericSemaphore<MutexType> { unreachable!() 



}

    /// Acquire a certain amount of permits on a semaphore asynchronously.
    ///
    /// This method returns a future that will resolve once the given amount of
    /// permits have been acquired.
    /// The Future will resolve to a [`GenericSemaphoreReleaser`], which will
    /// release all acquired permits automatically when dropped.
    pub fn acquire(
        &self,
        nr_permits: usize,
    ) -> GenericSemaphoreAcquireFuture<'_, MutexType> { unreachable!() 





}

    /// Tries to acquire a certain amount of permits on a semaphore.
    ///
    /// If acquiring the permits is successful, a [`GenericSemaphoreReleaser`]
    /// will be returned, which will release all acquired permits automatically
    /// when dropped.
    ///
    /// Otherwise `None` will be returned.
    pub fn try_acquire(
        &self,
        nr_permits: usize,
    ) -> Option<GenericSemaphoreReleaser<'_, MutexType>> { unreachable!() 








}

    /// Releases the given amount of permits back to the semaphore.
    ///
    /// This method should in most cases not be used, since the
    /// [`GenericSemaphoreReleaser`] which is obtained when acquiring a Semaphore
    /// will automatically release the obtained permits again.
    ///
    /// Therefore this method should only be used if the automatic release was
    /// disabled by calling [`GenericSemaphoreReleaser::disarm`],
    /// or when the amount of permits in the Semaphore
    /// should increase from the initial amount.
    pub fn release(&self, nr_permits: usize) { unreachable!() 

}

    /// Returns the amount of permits that are available on the semaphore
    pub fn permits(&self) -> usize { unreachable!() 

}
}

// Export a non thread-safe version using NoopLock

/// A [`GenericSemaphore`] which is not thread-safe.
pub type LocalSemaphore = GenericSemaphore<NoopLock>;
/// A [`GenericSemaphoreReleaser`] for [`LocalSemaphore`].
pub type LocalSemaphoreReleaser<'a> = GenericSemaphoreReleaser<'a, NoopLock>;
/// A [`GenericSemaphoreAcquireFuture`] for [`LocalSemaphore`].
pub type LocalSemaphoreAcquireFuture<'a> =
    GenericSemaphoreAcquireFuture<'a, NoopLock>;

#[cfg(feature = "std")]
mod if_std {
    use super::*;

    // Export a thread-safe version using parking_lot::RawMutex

    /// A [`GenericSemaphore`] backed by [`parking_lot`].
    pub type Semaphore = GenericSemaphore<parking_lot::RawMutex>;
    /// A [`GenericSemaphoreReleaser`] for [`Semaphore`].
    pub type SemaphoreReleaser<'a> =
        GenericSemaphoreReleaser<'a, parking_lot::RawMutex>;
    /// A [`GenericSemaphoreAcquireFuture`] for [`Semaphore`].
    pub type SemaphoreAcquireFuture<'a> =
        GenericSemaphoreAcquireFuture<'a, parking_lot::RawMutex>;
}

#[cfg(feature = "std")]
pub use self::if_std::*;

#[cfg(feature = "alloc")]
mod if_alloc {
    use super::*;

    use alloc::sync::Arc;

    /// An RAII guard returned by the `acquire` and `try_acquire` methods.
    ///
    /// When this structure is dropped (falls out of scope),
    /// the amount of permits that was used in the `acquire()` call will be released
    /// back to the Semaphore.
    pub struct GenericSharedSemaphoreReleaser<MutexType: RawMutex> {
        /// The Semaphore which is associated with this Releaser
        semaphore: GenericSharedSemaphore<MutexType>,
        /// The amount of permits to release
        permits: usize,
    }

    impl<MutexType: RawMutex> core::fmt::Debug
        for GenericSharedSemaphoreReleaser<MutexType>
    {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 

}
    }

    impl<MutexType: RawMutex> GenericSharedSemaphoreReleaser<MutexType> {
        /// Prevents the SharedSemaphoreReleaser from automatically releasing the permits
        /// when it gets dropped.
        ///
        /// This is helpful if the permits must be acquired for a longer lifetime
        /// than the one of the SemaphoreReleaser.
        ///
        /// If this method is used it is important to release the acquired permits
        /// manually back to the Semaphore.
        pub fn disarm(&mut self) -> usize { unreachable!() 



}
    }

    impl<MutexType: RawMutex> Drop for GenericSharedSemaphoreReleaser<MutexType> {
        fn drop(&mut self) { unreachable!() 




}
    }

    /// A future which resolves when the target semaphore has been successfully acquired.
    #[must_use = "futures do nothing unless polled"]
    pub struct GenericSharedSemaphoreAcquireFuture<MutexType: RawMutex> {
        /// The Semaphore which should get acquired trough this Future
        semaphore: Option<GenericSharedSemaphore<MutexType>>,
        /// Node for waiting at the semaphore
        wait_node: ListNode<WaitQueueEntry>,
        /// Whether the obtained permits should automatically be released back
        /// to the semaphore.
        auto_release: bool,
    }

    // Safety: Futures can be sent between threads as long as the underlying
    // semaphore is thread-safe (Sync), which allows to poll/register/unregister from
    // a different thread.
    unsafe impl<MutexType: RawMutex + Sync> Send
        for GenericSharedSemaphoreAcquireFuture<MutexType>
    {
    }

    impl<MutexType: RawMutex> core::fmt::Debug
        for GenericSharedSemaphoreAcquireFuture<MutexType>
    {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 


}
    }

    impl<MutexType: RawMutex> Future
        for GenericSharedSemaphoreAcquireFuture<MutexType>
    {
        type Output = GenericSharedSemaphoreReleaser<MutexType>;

        fn poll(
            self: Pin<&mut Self>,
            cx: &mut Context<'_>,
        ) -> Poll<Self::Output> { unreachable!() 
































}
    }

    impl<MutexType: RawMutex> FusedFuture
        for GenericSharedSemaphoreAcquireFuture<MutexType>
    {
        fn is_terminated(&self) -> bool { unreachable!() 

}
    }

    impl<MutexType: RawMutex> Drop
        for GenericSharedSemaphoreAcquireFuture<MutexType>
    {
        fn drop(&mut self) { unreachable!() 















}
    }

    /// A futures-aware shared semaphore.
    pub struct GenericSharedSemaphore<MutexType: RawMutex> {
        state: Arc<LockApiMutex<MutexType, SemaphoreState>>,
    }

    impl<MutexType: RawMutex> Clone for GenericSharedSemaphore<MutexType> {
        fn clone(&self) -> Self { unreachable!() 



}
    }

    // It is safe to send semaphores between threads, as long as they are not used and
    // thereby borrowed
    unsafe impl<MutexType: RawMutex + Send + Sync> Send
        for GenericSharedSemaphore<MutexType>
    {
    }
    // The Semaphore is thread-safe as long as the utilized Mutex is thread-safe
    unsafe impl<MutexType: RawMutex + Sync> Sync
        for GenericSharedSemaphore<MutexType>
    {
    }

    impl<MutexType: RawMutex> core::fmt::Debug
        for GenericSharedSemaphore<MutexType>
    {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 



}
    }

    impl<MutexType: RawMutex> GenericSharedSemaphore<MutexType> {
        /// Creates a new futures-aware shared semaphore.
        ///
        /// See `GenericSharedSemaphore` for more information.
        pub fn new(
            is_fair: bool,
            permits: usize,
        ) -> GenericSharedSemaphore<MutexType> { unreachable!() 





}

        /// Acquire a certain amount of permits on a semaphore asynchronously.
        ///
        /// This method returns a future that will resolve once the given amount of
        /// permits have been acquired.
        /// The Future will resolve to a [`GenericSharedSemaphoreReleaser`], which will
        /// release all acquired permits automatically when dropped.
        pub fn acquire(
            &self,
            nr_permits: usize,
        ) -> GenericSharedSemaphoreAcquireFuture<MutexType> { unreachable!() 





}

        /// Tries to acquire a certain amount of permits on a semaphore.
        ///
        /// If acquiring the permits is successful, a [`GenericSharedSemaphoreReleaser`]
        /// will be returned, which will release all acquired permits automatically
        /// when dropped.
        ///
        /// Otherwise `None` will be returned.
        pub fn try_acquire(
            &self,
            nr_permits: usize,
        ) -> Option<GenericSharedSemaphoreReleaser<MutexType>> { unreachable!() 








}

        /// Releases the given amount of permits back to the semaphore.
        ///
        /// This method should in most cases not be used, since the
        /// [`GenericSharedSemaphoreReleaser`] which is obtained when acquiring a Semaphore
        /// will automatically release the obtained permits again.
        ///
        /// Therefore this method should only be used if the automatic release was
        /// disabled by calling [`GenericSharedSemaphoreReleaser::disarm`],
        /// or when the amount of permits in the Semaphore
        /// should increase from the initial amount.
        pub fn release(&self, nr_permits: usize) { unreachable!() 

}

        /// Returns the amount of permits that are available on the semaphore
        pub fn permits(&self) -> usize { unreachable!() 

}
    }

    // Export parking_lot based shared semaphores in std mode
    #[cfg(feature = "std")]
    mod if_std {
        use super::*;

        /// A [`GenericSharedSemaphore`] backed by [`parking_lot`].
        pub type SharedSemaphore =
            GenericSharedSemaphore<parking_lot::RawMutex>;
        /// A [`GenericSharedSemaphoreReleaser`] for [`SharedSemaphore`].
        pub type SharedSemaphoreReleaser =
            GenericSharedSemaphoreReleaser<parking_lot::RawMutex>;
        /// A [`GenericSharedSemaphoreAcquireFuture`] for [`SharedSemaphore`].
        pub type SharedSemaphoreAcquireFuture =
            GenericSharedSemaphoreAcquireFuture<parking_lot::RawMutex>;
    }

    #[cfg(feature = "std")]
    pub use self::if_std::*;
}

#[cfg(feature = "alloc")]
pub use self::if_alloc::*;
