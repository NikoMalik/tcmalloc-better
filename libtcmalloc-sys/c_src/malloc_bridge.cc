#include "tcmalloc/tcmalloc.cc"

extern "C" {
    ABSL_ATTRIBUTE_UNUSED ABSL_CACHELINE_ALIGNED void* BridgeTCMallocInternalNewAlignedNothrow(
        size_t size, std::align_val_t alignment
    ) {
        return TCMallocInternalNewAlignedNothrow(size, alignment, std::nothrow);
    }

    // Keeps the block when the new size fits it and uses at least half of it,
    // otherwise allocates a new block and leaves copying and freeing to Rust.
    ABSL_ATTRIBUTE_UNUSED ABSL_CACHELINE_ALIGNED void* BridgePrepareReallocAligned(
        void* old_ptr, size_t new_size, std::align_val_t alignment, size_t* old_size_p
    ) {
      TC_ASSERT(absl::has_single_bit(static_cast<size_t>(alignment)));
      if (new_size == 0) {
        // UB in rust, so we return without any reallocation
        return nullptr;
      }
      const size_t old_size = TCMallocInternalMallocSize(old_ptr);
      if (new_size <= old_size && new_size >= old_size / 2) {
        return old_ptr;
      }
      void* new_ptr = TCMallocInternalNewAlignedNothrow(new_size, alignment, std::nothrow);
      if (new_ptr == nullptr) {
        return nullptr;
      }
      *old_size_p = old_size;
      return new_ptr;
    }
}
