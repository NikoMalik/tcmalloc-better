use crate::TCMalloc;
use libtcmalloc_sys::{
    NeedsProcessBackgroundActions, PerCpuCachesActive, ProcessBackgroundActions,
};
#[cfg(feature = "std")]
use std::thread;

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "extension")]
#[cfg_attr(docsrs, doc(cfg(feature = "extension")))]
impl TCMalloc {
    /// Return true if `process_background_actions` should be called on this platform.
    #[inline]
    pub fn needs_process_background_actions() -> bool {
        unsafe { NeedsProcessBackgroundActions() }
    }

    /// Runs housekeeping actions for the allocator off of the main allocation path.
    ///
    /// Should be run in the background thread. May return or may not return.
    /// Use `process_background_actions_thread()` if possible.
    #[inline]
    pub fn process_background_actions() {
        unsafe { ProcessBackgroundActions() };
    }

    /// Return true if allocations go through per-CPU caches.
    ///
    /// Per-CPU caches need TCMalloc to register `rseq` for the thread. glibc 2.35 and later
    /// registers it first unless started with `GLIBC_TUNABLES=glibc.pthread.rseq=0`,
    /// then TCMalloc uses per-thread caches instead.
    #[inline]
    pub fn per_cpu_caches_active() -> bool {
        unsafe { PerCpuCachesActive() }
    }

    /// Runs housekeeping actions for the allocator in the background thread.
    #[cfg(feature = "std")]
    #[cfg_attr(docsrs, doc(cfg(feature = "std")))]
    pub fn process_background_actions_thread() -> Option<thread::JoinHandle<()>> {
        if Self::needs_process_background_actions() {
            Some(thread::spawn(|| {
                Self::process_background_actions();
            }))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "linux")]
    fn test_needs_process_background_actions() {
        assert!(TCMalloc::needs_process_background_actions());
    }

    #[test]
    fn test_per_cpu_caches_active() {
        let _ = TCMalloc::per_cpu_caches_active();
    }

    #[test]
    #[cfg(feature = "std")]
    fn test_process_background_actions() {
        TCMalloc::process_background_actions_thread();
    }
}
