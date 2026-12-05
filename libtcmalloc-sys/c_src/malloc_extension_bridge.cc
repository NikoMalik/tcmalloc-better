// The internal functions are declared here instead of taken from
// tcmalloc/internal_malloc_extension.h: there they are weak, and a weak
// reference does not pull their object files out of the static archive, so
// the extension would report background actions and per-CPU caches as missing.
extern "C" {
    void MallocExtension_Internal_ProcessBackgroundActions();
    bool MallocExtension_Internal_GetPerCpuCachesActive();

    bool NeedsProcessBackgroundActions() {
        return true;
    }

    void ProcessBackgroundActions() {
        MallocExtension_Internal_ProcessBackgroundActions();
    }

    bool PerCpuCachesActive() {
        return MallocExtension_Internal_GetPerCpuCachesActive();
    }
}
