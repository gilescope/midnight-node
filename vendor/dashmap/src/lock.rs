use core::sync::atomic::{AtomicUsize, Ordering};
use parking_lot_core::{ParkToken, SpinWait, UnparkToken};

pub type RwLock<T> = lock_api::RwLock<RawRwLock, T>;
pub type RwLockReadGuard<'a, T> = lock_api::RwLockReadGuard<'a, RawRwLock, T>;
pub type RwLockWriteGuard<'a, T> = lock_api::RwLockWriteGuard<'a, RawRwLock, T>;

const READERS_PARKED: usize = 0b0001;
const WRITERS_PARKED: usize = 0b0010;
const ONE_READER: usize = 0b0100;
const ONE_WRITER: usize = !(READERS_PARKED | WRITERS_PARKED);

pub struct RawRwLock {
    state: AtomicUsize,
}

unsafe impl lock_api::RawRwLock for RawRwLock {
    #[allow(clippy::declare_interior_mutable_const)]
    const INIT: Self = Self {
        state: AtomicUsize::new(0),
    };

    type GuardMarker = lock_api::GuardNoSend;

    #[inline]
    fn try_lock_exclusive(&self) -> bool { unreachable!() 



}

    #[inline]
    fn lock_exclusive(&self) { unreachable!() 







}

    #[inline]
    unsafe fn unlock_exclusive(&self) { unreachable!() 







}

    #[inline]
    fn try_lock_shared(&self) -> bool { unreachable!() 

}

    #[inline]
    fn lock_shared(&self) { unreachable!() 



}

    #[inline]
    unsafe fn unlock_shared(&self) { unreachable!() 





}
}

unsafe impl lock_api::RawRwLockDowngrade for RawRwLock {
    #[inline]
    unsafe fn downgrade(&self) { unreachable!() 






}
}

impl RawRwLock {
    #[cold]
    fn lock_exclusive_slow(&self) { unreachable!() 





















































}

    #[cold]
    fn unlock_exclusive_slow(&self) { unreachable!() 































}

    #[inline(always)]
    fn try_lock_shared_fast(&self) -> bool {
        let state = self.state.load(Ordering::Relaxed);

        if let Some(new_state) = state.checked_add(ONE_READER) {
            if new_state & ONE_WRITER != ONE_WRITER {
                return self
                    .state
                    .compare_exchange_weak(state, new_state, Ordering::Acquire, Ordering::Relaxed)
                    .is_ok();
            }
        }

        false
    }

    #[cold]
    fn try_lock_shared_slow(&self) -> bool { unreachable!() 



















}

    #[cold]
    fn lock_shared_slow(&self) { unreachable!() 
































































}

    #[cold]
    fn unlock_shared_slow(&self) { unreachable!() 









}
}
