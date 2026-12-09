// The internal functions are declared here instead of taken from
// tcmalloc/internal_malloc_extension.h: there they are weak, and a weak
// reference does not pull their object files out of the static archive, so
// the extension would report background actions and per-CPU caches as missing.
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <string>

#include "tcmalloc/malloc_extension.h"

using tcmalloc::MallocExtension;

extern "C" {
    void MallocExtension_Internal_ProcessBackgroundActions();
    bool MallocExtension_Internal_GetPerCpuCachesActive();
    bool MallocExtension_Internal_GetNumericProperty(const char* name_data, size_t name_size, size_t* value);
    size_t MallocExtension_Internal_ReleaseMemoryToSystem(size_t bytes);
    size_t MallocExtension_Internal_GetMemoryLimit(MallocExtension::LimitKind limit_kind);
    void MallocExtension_Internal_SetMemoryLimit(size_t limit, MallocExtension::LimitKind limit_kind);
    void MallocExtension_Internal_GetStats(std::string* ret);
    int32_t MallocExtension_Internal_GetMaxPerCpuCacheSize();
    void MallocExtension_Internal_SetMaxPerCpuCacheSize(int32_t value);
    MallocExtension::BytesPerSecond MallocExtension_Internal_GetBackgroundReleaseRate();
    void MallocExtension_Internal_SetBackgroundReleaseRate(MallocExtension::BytesPerSecond rate);

    bool NeedsProcessBackgroundActions() {
        return true;
    }

    void ProcessBackgroundActions() {
        MallocExtension_Internal_ProcessBackgroundActions();
    }

    bool PerCpuCachesActive() {
        return MallocExtension_Internal_GetPerCpuCachesActive();
    }

    bool NumericProperty(const char* name, size_t name_len, size_t* value) {
        return MallocExtension_Internal_GetNumericProperty(name, name_len, value);
    }

    size_t ReleaseMemoryToSystem(size_t bytes) {
        return MallocExtension_Internal_ReleaseMemoryToSystem(bytes);
    }

    static MallocExtension::LimitKind limit_kind(bool hard) {
        return hard ? MallocExtension::LimitKind::kHard : MallocExtension::LimitKind::kSoft;
    }

    size_t GetMemoryLimit(bool hard) {
        return MallocExtension_Internal_GetMemoryLimit(limit_kind(hard));
    }

    void SetMemoryLimit(size_t limit, bool hard) {
        MallocExtension_Internal_SetMemoryLimit(limit, limit_kind(hard));
    }

    size_t Stats(char* buf, size_t cap) {
        std::string stats;
        MallocExtension_Internal_GetStats(&stats);
        if (buf != nullptr && cap > 0) {
            std::memcpy(buf, stats.data(), stats.size() < cap ? stats.size() : cap);
        }
        return stats.size();
    }

    int32_t GetMaxPerCpuCacheSize() {
        return MallocExtension_Internal_GetMaxPerCpuCacheSize();
    }

    void SetMaxPerCpuCacheSize(int32_t bytes) {
        MallocExtension_Internal_SetMaxPerCpuCacheSize(bytes);
    }

    size_t GetBackgroundReleaseRate() {
        return static_cast<size_t>(MallocExtension_Internal_GetBackgroundReleaseRate());
    }

    void SetBackgroundReleaseRate(size_t bytes_per_second) {
        MallocExtension_Internal_SetBackgroundReleaseRate(static_cast<MallocExtension::BytesPerSecond>(bytes_per_second));
    }
}
