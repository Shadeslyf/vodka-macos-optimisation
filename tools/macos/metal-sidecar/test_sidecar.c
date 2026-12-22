#include "larp_metal.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

int main(void) {
    LarpMetalInfo info = {0};
    LarpMetalDevice* dev = larp_metal_device_create(&info);
    assert(dev != NULL);
    printf("Metal device: %s | UMA=%u | RT=%u | recWorkingSet=%.2f GiB\n",
           info.name, info.has_unified_memory, info.supports_raytracing,
           (double)info.recommended_working_set_bytes / (1024.0 * 1024.0 * 1024.0));
    assert(info.has_unified_memory == 1);

    size_t page = (size_t)getpagesize();
    size_t len = page * 4; /* 64 KiB on Apple Silicon */
    void* ptr = NULL;
    assert(posix_memalign(&ptr, page, len) == 0 && ptr != NULL);
    memset(ptr, 0xA5, len);

    LarpMetalBuffer* buf = larp_metal_buffer_no_copy(dev, ptr, len);
    assert(buf != NULL);
    void* contents = larp_metal_buffer_contents(buf);
    assert(contents == ptr);
    printf("Zero-copy MTLBuffer verified: ptr=%p contents=%p (%zu bytes)\n", ptr, contents, len);

    const char* arch_path = "/tmp/larp_metal_test.metallib";
    LarpMetalArchive* arch = larp_metal_archive_open(dev, arch_path);
    assert(arch != NULL);
    assert(larp_metal_archive_add_noop(dev, arch) == 1);
    assert(larp_metal_archive_save(arch, arch_path) == 1);
    larp_metal_archive_release(arch);

    LarpMetalArchive* reopened = larp_metal_archive_open(dev, arch_path);
    assert(reopened != NULL);
    larp_metal_archive_release(reopened);
    unlink(arch_path);
    printf("MTLBinaryArchive create/save/reopen verified.\n");

    larp_metal_buffer_release(buf);
    free(ptr);
    larp_metal_device_release(dev);
    return 0;
}
