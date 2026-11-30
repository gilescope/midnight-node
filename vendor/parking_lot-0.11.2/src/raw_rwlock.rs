// Copyright 2016 Amanieu d'Antras
//
// Licensed under the Apache License, Version 2.0, <LICENSE-APACHE or
// http://apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
// http://opensource.org/licenses/MIT>, at your option. This file may not be
// copied, modified, or distributed except according to those terms.

use crate::elision::{have_elision, AtomicElisionExt};
use crate::raw_mutex::{TOKEN_HANDOFF, TOKEN_NORMAL};
use crate::util;
use core::{
    cell::Cell,
    sync::atomic::{AtomicUsize, Ordering},
};
use instant::Instant;
use lock_api::{RawRwLock as RawRwLock_, RawRwLockUpgrade};
use parking_lot_core::{
    self, deadlock, FilterOp, ParkResult, ParkToken, SpinWait, UnparkResult, UnparkToken,
};
use std::time::Duration;

// This reader-writer lock implementation is based on Boost's upgrade_mutex:
// https://github.com/boostorg/thread/blob/fc08c1fe2840baeeee143440fba31ef9e9a813c8/include/boost/thread/v2/shared_mutex.hpp#L432
//
// This implementation uses 2 wait queues, one at key [addr] and one at key
// [addr + 1]. The primary queue is used for all new waiting threads, and the
// secondary queue is used by the thread which has acquired WRITER_BIT but is
// waiting for the remaining readers to exit the lock.
//
// This implementation is fair between readers and writers since it uses the
// order in which threads first started queuing to alternate between read phases
// and write phases. In particular is it not vulnerable to write starvation
// since readers will block if there is a pending writer.

// There is at least one thread in the main queue.
const PARKED_BIT: usize = 0b0001;
// There is a parked thread holding WRITER_BIT. WRITER_BIT must be set.
const WRITER_PARKED_BIT: usize = 0b0010;
// A reader is holding an upgradable lock. The reader count must be non-zero and
// WRITER_BIT must not be set.
const UPGRADABLE_BIT: usize = 0b0100;
// If the reader count is zero: a writer is currently holding an exclusive lock.
// Otherwise: a writer is waiting for the remaining readers to exit the lock.
const WRITER_BIT: usize = 0b1000;
// Mask of bits used to count readers.
const READERS_MASK: usize = !0b1111;
// Base unit for counting readers.
const ONE_READER: usize = 0b10000;

// Token indicating what type of lock a queued thread is trying to acquire
const TOKEN_SHARED: ParkToken = ParkToken(ONE_READER);
const TOKEN_EXCLUSIVE: ParkToken = ParkToken(WRITER_BIT);
const TOKEN_UPGRADABLE: ParkToken = ParkToken(ONE_READER | UPGRADABLE_BIT);

/// Raw reader-writer lock type backed by the parking lot.
pub struct RawRwLock {
    state: AtomicUsize,
}

unsafe impl lock_api::RawRwLock for RawRwLock {
    const INIT: RawRwLock = RawRwLock {
        state: AtomicUsize::new(0),
    };

    type GuardMarker = crate::GuardMarker;

    #[inline]
    fn lock_exclusive(&self) { unreachable!() 









}

    #[inline]
    fn try_lock_exclusive(&self) -> bool { unreachable!() 










}

    #[inline]
    unsafe fn unlock_exclusive(&self) { unreachable!() 









}

    #[inline]
    fn lock_shared(&self) { unreachable!() 





}

    #[inline]
    fn try_lock_shared(&self) -> bool { unreachable!() 









}

    #[inline]
    unsafe fn unlock_shared(&self) { unreachable!() 









}

    #[inline]
    fn is_locked(&self) -> bool { unreachable!() 


}
}

unsafe impl lock_api::RawRwLockFair for RawRwLock {
    #[inline]
    unsafe fn unlock_shared_fair(&self) { unreachable!() 


}

    #[inline]
    unsafe fn unlock_exclusive_fair(&self) { unreachable!() 









}

    #[inline]
    unsafe fn bump_shared(&self) { unreachable!() 





}

    #[inline]
    unsafe fn bump_exclusive(&self) { unreachable!() 



}
}

unsafe impl lock_api::RawRwLockDowngrade for RawRwLock {
    #[inline]
    unsafe fn downgrade(&self) { unreachable!() 








}
}

unsafe impl lock_api::RawRwLockTimed for RawRwLock {
    type Duration = Duration;
    type Instant = Instant;

    #[inline]
    fn try_lock_shared_for(&self, timeout: Self::Duration) -> bool { unreachable!() 









}

    #[inline]
    fn try_lock_shared_until(&self, timeout: Self::Instant) -> bool { unreachable!() 









}

    #[inline]
    fn try_lock_exclusive_for(&self, timeout: Duration) -> bool { unreachable!() 













}

    #[inline]
    fn try_lock_exclusive_until(&self, timeout: Instant) -> bool { unreachable!() 













}
}

unsafe impl lock_api::RawRwLockRecursive for RawRwLock {
    #[inline]
    fn lock_shared_recursive(&self) { unreachable!() 





}

    #[inline]
    fn try_lock_shared_recursive(&self) -> bool { unreachable!() 









}
}

unsafe impl lock_api::RawRwLockRecursiveTimed for RawRwLock {
    #[inline]
    fn try_lock_shared_recursive_for(&self, timeout: Self::Duration) -> bool { unreachable!() 









}

    #[inline]
    fn try_lock_shared_recursive_until(&self, timeout: Self::Instant) -> bool { unreachable!() 









}
}

unsafe impl lock_api::RawRwLockUpgrade for RawRwLock {
    #[inline]
    fn lock_upgradable(&self) { unreachable!() 





}

    #[inline]
    fn try_lock_upgradable(&self) -> bool { unreachable!() 









}

    #[inline]
    unsafe fn unlock_upgradable(&self) { unreachable!() 

















}

    #[inline]
    unsafe fn upgrade(&self) { unreachable!() 








}

    #[inline]
    unsafe fn try_upgrade(&self) -> bool { unreachable!() 














}
}

unsafe impl lock_api::RawRwLockUpgradeFair for RawRwLock {
    #[inline]
    unsafe fn unlock_upgradable_fair(&self) { unreachable!() 

















}

    #[inline]
    unsafe fn bump_upgradable(&self) { unreachable!() 



}
}

unsafe impl lock_api::RawRwLockUpgradeDowngrade for RawRwLock {
    #[inline]
    unsafe fn downgrade_upgradable(&self) { unreachable!() 






}

    #[inline]
    unsafe fn downgrade_to_upgradable(&self) { unreachable!() 









}
}

unsafe impl lock_api::RawRwLockUpgradeTimed for RawRwLock {
    #[inline]
    fn try_lock_upgradable_until(&self, timeout: Instant) -> bool { unreachable!() 









}

    #[inline]
    fn try_lock_upgradable_for(&self, timeout: Duration) -> bool { unreachable!() 









}

    #[inline]
    unsafe fn try_upgrade_until(&self, timeout: Instant) -> bool { unreachable!() 









}

    #[inline]
    unsafe fn try_upgrade_for(&self, timeout: Duration) -> bool { unreachable!() 









}
}

impl RawRwLock {
    #[inline(always)]
    fn try_lock_shared_fast(&self, recursive: bool) -> bool {
        let state = self.state.load(Ordering::Relaxed);

        // We can't allow grabbing a shared lock if there is a writer, even if
        // the writer is still waiting for the remaining readers to exit.
        if state & WRITER_BIT != 0 {
            // To allow recursive locks, we make an exception and allow readers
            // to skip ahead of a pending writer to avoid deadlocking, at the
            // cost of breaking the fairness guarantees.
            if !recursive || state & READERS_MASK == 0 {
                return false;
            }
        }

        // Use hardware lock elision to avoid cache conflicts when multiple
        // readers try to acquire the lock. We only do this if the lock is
        // completely empty since elision handles conflicts poorly.
        if have_elision() && state == 0 {
            self.state
                .elision_compare_exchange_acquire(0, ONE_READER)
                .is_ok()
        } else if let Some(new_state) = state.checked_add(ONE_READER) {
            self.state
                .compare_exchange_weak(state, new_state, Ordering::Acquire, Ordering::Relaxed)
                .is_ok()
        } else {
            false
        }
    }

    #[cold]
    fn try_lock_shared_slow(&self, recursive: bool) -> bool { unreachable!() 



























}

    #[inline(always)]
    fn try_lock_upgradable_fast(&self) -> bool {
        let state = self.state.load(Ordering::Relaxed);

        // We can't grab an upgradable lock if there is already a writer or
        // upgradable reader.
        if state & (WRITER_BIT | UPGRADABLE_BIT) != 0 {
            return false;
        }

        if let Some(new_state) = state.checked_add(ONE_READER | UPGRADABLE_BIT) {
            self.state
                .compare_exchange_weak(state, new_state, Ordering::Acquire, Ordering::Relaxed)
                .is_ok()
        } else {
            false
        }
    }

    #[cold]
    fn try_lock_upgradable_slow(&self) -> bool { unreachable!() 



















}

    #[cold]
    fn lock_exclusive_slow(&self, timeout: Option<Instant>) -> bool { unreachable!() 
































}

    #[cold]
    fn unlock_exclusive_slow(&self, force_fair: bool) { unreachable!() 
























}

    #[cold]
    fn lock_shared_slow(&self, recursive: bool, timeout: Option<Instant>) -> bool { unreachable!() 











































}

    #[cold]
    fn unlock_shared_slow(&self) { unreachable!() 
















}

    #[cold]
    fn lock_upgradable_slow(&self, timeout: Option<Instant>) -> bool { unreachable!() 



































}

    #[cold]
    fn unlock_upgradable_slow(&self, force_fair: bool) { unreachable!() 

































































}

    #[cold]
    fn try_upgrade_slow(&self) -> bool { unreachable!() 















}

    #[cold]
    fn upgrade_slow(&self, timeout: Option<Instant>) -> bool { unreachable!() 

}

    #[cold]
    fn downgrade_slow(&self) { unreachable!() 












}

    #[cold]
    fn downgrade_to_upgradable_slow(&self) { unreachable!() 












}

    #[cold]
    unsafe fn bump_shared_slow(&self) { unreachable!() 


}

    #[cold]
    fn bump_exclusive_slow(&self) { unreachable!() 



}

    #[cold]
    fn bump_upgradable_slow(&self) { unreachable!() 



}

    /// Common code for waking up parked threads after releasing WRITER_BIT or
    /// UPGRADABLE_BIT.
    ///
    /// # Safety
    ///
    /// `callback` must uphold the requirements of the `callback` parameter to
    /// `parking_lot_core::unpark_filter`. Meaning no panics or calls into any function in
    /// `parking_lot`.
    #[inline]
    unsafe fn wake_parked_threads(
        &self,
        new_state: usize,
        callback: impl FnOnce(usize, UnparkResult) -> UnparkToken,
    ) { unreachable!() 





























}

    // Common code for waiting for readers to exit the lock after acquiring
    // WRITER_BIT.
    #[inline]
    fn wait_for_readers(&self, timeout: Option<Instant>, prev_value: usize) -> bool { unreachable!() 



















































































}

    /// Common code for acquiring a lock
    #[inline]
    fn lock_common(
        &self,
        timeout: Option<Instant>,
        token: ParkToken,
        mut try_lock: impl FnMut(&mut usize) -> bool,
        validate_flags: usize,
    ) -> bool { unreachable!() 



































































}

    #[inline]
    fn deadlock_acquire(&self) { unreachable!() 


}

    #[inline]
    fn deadlock_release(&self) { unreachable!() 


}
}
