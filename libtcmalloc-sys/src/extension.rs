unsafe extern "C" {
    /// Return true if `ProcessBackgroundActions` should be called on this platform.
    pub fn NeedsProcessBackgroundActions() -> bool;

    /// Runs housekeeping actions for the allocator off of the main allocation path.
    ///
    /// Should be run in the background thread. May return or may not return.
    pub fn ProcessBackgroundActions();

    /// Return true if allocations of this process go through per-CPU caches.
    ///
    /// Per-CPU caches need the thread to be registered with `rseq` by TCMalloc itself.
    /// When something else registered `rseq` first (glibc does it by default since 2.35),
    /// TCMalloc falls back to per-thread caches.
    pub fn PerCpuCachesActive() -> bool;
}
