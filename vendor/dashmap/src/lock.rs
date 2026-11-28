use core::sync::atomic::{AtomicUsize, Ordering};
use parking_lot_core::{ParkToken, SpinWait, UnparkToken};

pub type RwLock<T> = lock_api::RwLock<RawRwLock, T>;
pub type RwLockReadGuard<'a, T> = lock_api::RwLockReadGuard<'a, RawRwLock, T>;
pub type RwLockWriteGuard<'a, T> = lock_api::RwLockWriteGuard<'a, RawRwLock, T>;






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
    
























































    


































    















    






















    



































































    











}
