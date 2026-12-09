use crate::TCMalloc;
use libtcmalloc_sys::{
    GetBackgroundReleaseRate, GetMaxPerCpuCacheSize, GetMemoryLimit, NeedsProcessBackgroundActions,
    NumericProperty, PerCpuCachesActive, ProcessBackgroundActions, ReleaseMemoryToSystem,
    SetBackgroundReleaseRate, SetMaxPerCpuCacheSize, SetMemoryLimit, Stats,
};
#[cfg(feature = "std")]
use std::thread;

#[cfg(feature = "std")]
extern crate std;

/// Which memory limit to read or set.
#[cfg(feature = "extension")]
#[cfg_attr(docsrs, doc(cfg(feature = "extension")))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitKind {
    /// Near this limit TCMalloc returns free memory to the system before it maps more.
    Soft,
    /// Above this limit TCMalloc crashes if it cannot return enough memory.
    Hard,
}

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

    /// Returns a numeric property of the allocator, `None` if it is unknown.
    ///
    /// Some of the names: `generic.current_allocated_bytes` (bytes the program holds),
    /// `generic.heap_size` (bytes TCMalloc took from the system),
    /// `tcmalloc.pageheap_free_bytes` (free and still mapped),
    /// `tcmalloc.pageheap_unmapped_bytes` (free and given back).
    #[inline]
    pub fn numeric_property(name: &str) -> Option<usize> {
        let mut value = 0;
        unsafe { NumericProperty(name.as_ptr().cast(), name.len(), &mut value) }.then_some(value)
    }

    /// Gives at least `bytes` of free memory back to the system if it has that much,
    /// returns how many bytes it gave back.
    #[inline]
    pub fn release_memory_to_system(bytes: usize) -> usize {
        unsafe { ReleaseMemoryToSystem(bytes) }
    }

    /// Returns the memory limit of this kind, `None` if it is not set.
    #[inline]
    pub fn memory_limit(kind: LimitKind) -> Option<usize> {
        let limit = unsafe { GetMemoryLimit(kind == LimitKind::Hard) };
        (limit != usize::MAX).then_some(limit)
    }

    /// Sets the memory limit of this kind, `usize::MAX` removes it.
    #[inline]
    pub fn set_memory_limit(limit: usize, kind: LimitKind) {
        unsafe { SetMemoryLimit(limit, kind == LimitKind::Hard) };
    }

    /// Returns the largest cache of one CPU in bytes.
    #[inline]
    pub fn max_per_cpu_cache_size() -> i32 {
        unsafe { GetMaxPerCpuCacheSize() }
    }

    /// Sets the largest cache of one CPU in bytes.
    #[inline]
    pub fn set_max_per_cpu_cache_size(bytes: i32) {
        unsafe { SetMaxPerCpuCacheSize(bytes) };
    }

    /// Returns how many bytes per second the background actions give back to the system.
    #[inline]
    pub fn background_release_rate() -> usize {
        unsafe { GetBackgroundReleaseRate() }
    }

    /// Sets how many bytes per second the background actions give back to the system, 0 turns it off.
    #[inline]
    pub fn set_background_release_rate(bytes_per_second: usize) {
        unsafe { SetBackgroundReleaseRate(bytes_per_second) };
    }

    /// Returns the human readable statistics of the allocator.
    #[cfg(feature = "std")]
    #[cfg_attr(docsrs, doc(cfg(feature = "std")))]
    pub fn stats() -> std::string::String {
        let mut buf = std::vec::Vec::<u8>::new();
        loop {
            let len = unsafe { Stats(buf.as_mut_ptr().cast(), buf.len()) };
            if len <= buf.len() {
                buf.truncate(len);
                return std::string::String::from_utf8_lossy(&buf).into_owned();
            }
            buf.resize(len + 4096, 0);
        }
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
    fn test_numeric_property() {
        let held = std::vec![1u8; 1 << 20];
        let allocated = TCMalloc::numeric_property("generic.current_allocated_bytes").unwrap();
        assert!(allocated >= held.len(), "{allocated}");
        assert!(TCMalloc::numeric_property("no.such.property").is_none());
    }

    #[test]
    fn test_settings_read_back() {
        TCMalloc::set_background_release_rate(4 << 20);
        assert_eq!(TCMalloc::background_release_rate(), 4 << 20);
        TCMalloc::set_max_per_cpu_cache_size(1 << 20);
        assert_eq!(TCMalloc::max_per_cpu_cache_size(), 1 << 20);
        TCMalloc::set_memory_limit(64 << 30, LimitKind::Soft);
        assert_eq!(TCMalloc::memory_limit(LimitKind::Soft), Some(64 << 30));
        TCMalloc::set_memory_limit(usize::MAX, LimitKind::Soft);
        assert_eq!(TCMalloc::memory_limit(LimitKind::Soft), None);
        assert_eq!(TCMalloc::memory_limit(LimitKind::Hard), None);
    }

    #[test]
    fn test_stats_and_release() {
        let stats = TCMalloc::stats();
        assert!(stats.contains("MALLOC"), "{stats}");
        drop(std::vec![0u8; 64 << 20]);
        TCMalloc::release_memory_to_system(usize::MAX);
    }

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
