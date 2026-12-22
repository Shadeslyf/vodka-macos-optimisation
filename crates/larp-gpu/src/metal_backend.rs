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

/// Apple Silicon page size (16 KiB) required by `MTLDevice.newBufferWithBytesNoCopy`.
pub(crate) const APPLE_SILICON_PAGE_SIZE: usize = 16 * 1024;

/// Rounds `size` up to the nearest Apple Silicon 16 KiB page boundary.
#[inline]
pub(crate) const fn align_to_page(size: usize) -> usize {
    (size + APPLE_SILICON_PAGE_SIZE - 1) & !(APPLE_SILICON_PAGE_SIZE - 1)
}

/// Returns `true` when `ptr` and `len` satisfy `newBufferWithBytesNoCopy` page alignment.
#[inline]
pub(crate) fn is_page_aligned(ptr: *const u8, len: usize) -> bool {
    let addr = ptr as usize;
    addr != 0
        && len > 0
        && (addr & (APPLE_SILICON_PAGE_SIZE - 1)) == 0
        && (len & (APPLE_SILICON_PAGE_SIZE - 1)) == 0
}

/// Returns the active GPU backend selected for this process.
///
/// Opt-in to `MetalSidecarBackend` on macOS via `LARP_METAL_SIDECAR=1`.
pub(crate) fn active_backend(uma: bool) -> Box<dyn GpuBackend> {
    if larp_core::host::on_macos()
        && std::env::var_os("LARP_METAL_SIDECAR").is_some_and(|v| v == "1")
    {
        Box::new(MetalSidecarBackend)
    } else {
        Box::new(D3d12Backend { uma })
    }
}

/// Lightweight loopback TCP client for `tools/macos/metal-sidecar/larp-metal-server`.
pub(crate) struct SidecarClient {
    stream: std::net::TcpStream,
}

impl SidecarClient {
    /// Connects to `127.0.0.1:<LARP_METAL_PORT>` (default `19847`) with a 100 ms timeout.
    pub(crate) fn connect() -> std::io::Result<Self> {
        let port: u16 = std::env::var("LARP_METAL_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(19847);
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
        let stream = std::net::TcpStream::connect_timeout(
            &addr,
            std::time::Duration::from_millis(100),
        )?;
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(500)));
        let _ = stream.set_write_timeout(Some(std::time::Duration::from_millis(500)));
        Ok(Self { stream })
    }

    pub(crate) fn request(&mut self, cmd: &str) -> std::io::Result<String> {
        use std::io::{BufRead, BufReader, Write};
        self.stream.write_all(cmd.as_bytes())?;
        self.stream.write_all(b"\n")?;
        self.stream.flush()?;
        let mut reader = BufReader::new(&self.stream);
        let mut line = String::new();
        reader.read_line(&mut line)?;
        Ok(line.trim_end().to_string())
    }

    pub(crate) fn ping(&mut self) -> std::io::Result<bool> {
        Ok(self.request("PING")? == "PONG")
    }

    pub(crate) fn query_info(&mut self) -> std::io::Result<String> {
        self.request("INFO")
    }

    pub(crate) fn archive_open(&mut self, path: &str) -> std::io::Result<bool> {
        Ok(self.request(&format!("ARCHIVE_OPEN {path}"))? == "OK")
    }

    pub(crate) fn archive_save(&mut self) -> std::io::Result<bool> {
        Ok(self.request("ARCHIVE_SAVE")? == "OK")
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

    #[test]
    fn page_alignment_helpers_work() {
        assert_eq!(align_to_page(1), APPLE_SILICON_PAGE_SIZE);
        assert_eq!(align_to_page(APPLE_SILICON_PAGE_SIZE), APPLE_SILICON_PAGE_SIZE);
        assert_eq!(
            align_to_page(APPLE_SILICON_PAGE_SIZE + 1),
            2 * APPLE_SILICON_PAGE_SIZE
        );

        let aligned_ptr = APPLE_SILICON_PAGE_SIZE as *const u8;
        assert!(is_page_aligned(aligned_ptr, APPLE_SILICON_PAGE_SIZE));
        assert!(!is_page_aligned(std::ptr::null(), APPLE_SILICON_PAGE_SIZE));
        assert!(!is_page_aligned(aligned_ptr, 4096));
    }
}
