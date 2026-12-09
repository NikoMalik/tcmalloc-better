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

    /// Reads a numeric property such as `generic.current_allocated_bytes` into `value`.
    ///
    /// Returns false if the property is unknown.
    pub fn NumericProperty(
        name: *const core::ffi::c_char,
        name_len: libc::size_t,
        value: *mut libc::size_t,
    ) -> bool;

    /// Releases at least `bytes` of free memory to the system if it has that much, returns how many it released.
    pub fn ReleaseMemoryToSystem(bytes: libc::size_t) -> libc::size_t;

    /// Returns the soft (`hard == false`) or hard memory limit, `usize::MAX` if none is set.
    pub fn GetMemoryLimit(hard: bool) -> libc::size_t;

    /// Sets the soft or hard memory limit.
    ///
    /// Near a soft limit TCMalloc returns free memory to the system before it maps more.
    /// Above a hard limit it crashes if it cannot return enough.
    pub fn SetMemoryLimit(limit: libc::size_t, hard: bool);

    /// Copies up to `cap` bytes of the human readable statistics into `buf`, returns their full length.
    pub fn Stats(buf: *mut core::ffi::c_char, cap: libc::size_t) -> libc::size_t;

    /// Returns the largest cache of one CPU in bytes.
    pub fn GetMaxPerCpuCacheSize() -> i32;

    /// Sets the largest cache of one CPU in bytes.
    pub fn SetMaxPerCpuCacheSize(bytes: i32);

    /// Returns how many bytes per second the background actions give back to the system.
    pub fn GetBackgroundReleaseRate() -> libc::size_t;

    /// Sets how many bytes per second the background actions give back to the system, 0 turns it off.
    pub fn SetBackgroundReleaseRate(bytes_per_second: libc::size_t);
}
