#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include "larp_metal.h"
#include <string.h>

struct LarpMetalDevice {
    id<MTLDevice> device;
};

struct LarpMetalBuffer {
    id<MTLBuffer> buffer;
};

struct LarpMetalArchive {
    id<MTLBinaryArchive> archive;
};

extern "C" LarpMetalDevice* larp_metal_device_create(LarpMetalInfo* out_info) {
    @autoreleasepool {
        id<MTLDevice> dev = MTLCreateSystemDefaultDevice();
        if (!dev) return nullptr;
        if (out_info) {
            memset(out_info, 0, sizeof(*out_info));
            out_info->recommended_working_set_bytes = dev.recommendedMaxWorkingSetSize;
            out_info->has_unified_memory = dev.hasUnifiedMemory ? 1 : 0;
            out_info->supports_raytracing = dev.supportsRaytracing ? 1 : 0;
            const char* cname = dev.name.UTF8String;
            if (cname) strncpy(out_info->name, cname, sizeof(out_info->name) - 1);
        }
        LarpMetalDevice* handle = new LarpMetalDevice();
        handle->device = dev;
        return handle;
    }
}

extern "C" void larp_metal_device_release(LarpMetalDevice* dev) {
    if (!dev) return;
    @autoreleasepool {
        dev->device = nil;
        delete dev;
    }
}

extern "C" LarpMetalBuffer* larp_metal_buffer_no_copy(LarpMetalDevice* dev, void* ptr, size_t len) {
    if (!dev || !dev->device || !ptr || len == 0) return nullptr;
    @autoreleasepool {
        id<MTLBuffer> buf = [dev->device newBufferWithBytesNoCopy:ptr
                                                            length:len
                                                           options:MTLResourceStorageModeShared
                                                       deallocator:nil];
        if (!buf) return nullptr;
        LarpMetalBuffer* handle = new LarpMetalBuffer();
        handle->buffer = buf;
        return handle;
    }
}

extern "C" void* larp_metal_buffer_contents(LarpMetalBuffer* buf) {
    if (!buf || !buf->buffer) return nullptr;
    return buf->buffer.contents;
}

extern "C" void larp_metal_buffer_release(LarpMetalBuffer* buf) {
    if (!buf) return;
    @autoreleasepool {
        buf->buffer = nil;
        delete buf;
    }
}

extern "C" LarpMetalArchive* larp_metal_archive_open(LarpMetalDevice* dev, const char* path) {
    if (!dev || !dev->device) return nullptr;
    @autoreleasepool {
        MTLBinaryArchiveDescriptor* desc = [[MTLBinaryArchiveDescriptor alloc] init];
        if (path && [[NSFileManager defaultManager] fileExistsAtPath:[NSString stringWithUTF8String:path]]) {
            desc.url = [NSURL fileURLWithPath:[NSString stringWithUTF8String:path]];
        }
        NSError* err = nil;
        id<MTLBinaryArchive> arch = [dev->device newBinaryArchiveWithDescriptor:desc error:&err];
        if (!arch) return nullptr;
        LarpMetalArchive* handle = new LarpMetalArchive();
        handle->archive = arch;
        return handle;
    }
}

extern "C" int larp_metal_archive_save(LarpMetalArchive* arch, const char* path) {
    if (!arch || !arch->archive || !path) return 0;
    @autoreleasepool {
        NSError* err = nil;
        NSURL* url = [NSURL fileURLWithPath:[NSString stringWithUTF8String:path]];
        if (![arch->archive serializeToURL:url error:&err]) {
            if (err) NSLog(@"larp_metal_archive_save error: %@", err.localizedDescription);
            return 0;
        }
        return 1;
    }
}

extern "C" int larp_metal_archive_add_noop(LarpMetalDevice* dev, LarpMetalArchive* arch) {
    if (!dev || !dev->device || !arch || !arch->archive) return 0;
    @autoreleasepool {
        NSError* err = nil;
        id<MTLLibrary> lib = [dev->device newLibraryWithSource:@"kernel void larp_noop() {}" options:nil error:&err];
        if (!lib) return 0;
        id<MTLFunction> fn = [lib newFunctionWithName:@"larp_noop"];
        if (!fn) return 0;
        MTLComputePipelineDescriptor* desc = [[MTLComputePipelineDescriptor alloc] init];
        desc.computeFunction = fn;
        return [arch->archive addComputePipelineFunctionsWithDescriptor:desc error:&err] ? 1 : 0;
    }
}

extern "C" void larp_metal_archive_release(LarpMetalArchive* arch) {
    if (!arch) return;
    @autoreleasepool {
        arch->archive = nil;
        delete arch;
    }
}
