#pragma once
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct LarpMetalInfo {
    uint64_t recommended_working_set_bytes;
    uint32_t has_unified_memory;
    uint32_t supports_raytracing;
    char name[128];
} LarpMetalInfo;

typedef struct LarpMetalDevice LarpMetalDevice;
typedef struct LarpMetalBuffer LarpMetalBuffer;
typedef struct LarpMetalArchive LarpMetalArchive;

LarpMetalDevice* larp_metal_device_create(LarpMetalInfo* out_info);
void larp_metal_device_release(LarpMetalDevice* dev);

/* Wraps a page-aligned host allocation without copying (`MTLResourceStorageModeShared`). */
LarpMetalBuffer* larp_metal_buffer_no_copy(LarpMetalDevice* dev, void* ptr, size_t len);
void* larp_metal_buffer_contents(LarpMetalBuffer* buf);
void larp_metal_buffer_release(LarpMetalBuffer* buf);

/* Persistent pipeline binary archive (`MTLBinaryArchive`). */
LarpMetalArchive* larp_metal_archive_open(LarpMetalDevice* dev, const char* path);
int larp_metal_archive_add_noop(LarpMetalDevice* dev, LarpMetalArchive* arch);
int larp_metal_archive_save(LarpMetalArchive* arch, const char* path);
void larp_metal_archive_release(LarpMetalArchive* arch);

#ifdef __cplusplus
}
#endif
