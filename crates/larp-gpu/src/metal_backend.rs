//! Phase 3 GPU backend abstraction (`D3D12` vs. native `Metal` sidecar).
//!
//! Decouples high-level host memory/pipeline decisions from raw Windows
//! `ID3D12*` calls so macOS can incrementally route linear buffers through
//! `MTLDevice.newBufferWithBytesNoCopy` and pipelines through `MTLBinaryArchive`.

/// Narrow backend capability trait for Phase 3 migration.
pub(crate) trait GpuBackend: Send + Sync {
    fn name(&self) -> &'static str;
    fn is_unified_memory(&self) -> bool;
    fn supports_zero_copy_linear(&self) -> bool;
    fn supports_binary_archive(&self) -> bool;
}

/// Active D3D12 (Windows / D3DMetal on macOS) backend.
pub(crate) struct D3d12Backend {
    pub(crate) uma: bool,
}

impl GpuBackend for D3d12Backend {
    fn name(&self) -> &'static str {
        if larp_core::host::on_macos() { "d3dmetal" } else { "d3d12" }
    }

    fn is_unified_memory(&self) -> bool {
        self.uma
    }

    fn supports_zero_copy_linear(&self) -> bool {
        false
    }

    fn supports_binary_archive(&self) -> bool {
        !larp_core::host::on_macos()
    }
}

/// Target native Metal sidecar backend (`tools/macos/metal-sidecar/liblarp_metal.dylib`).
#[allow(dead_code)]
pub(crate) struct MetalSidecarBackend;

impl GpuBackend for MetalSidecarBackend {
    fn name(&self) -> &'static str {
        "metal-sidecar"
    }

    fn is_unified_memory(&self) -> bool {
        true
    }

    fn supports_zero_copy_linear(&self) -> bool {
        true
    }

    fn supports_binary_archive(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_capabilities_match_expectations() {
        let d3d = D3d12Backend { uma: true };
        assert!(d3d.is_unified_memory());
        assert!(!d3d.supports_zero_copy_linear());

        let mtl = MetalSidecarBackend;
        assert_eq!(mtl.name(), "metal-sidecar");
        assert!(mtl.is_unified_memory());
        assert!(mtl.supports_zero_copy_linear());
        assert!(mtl.supports_binary_archive());
    }
}
