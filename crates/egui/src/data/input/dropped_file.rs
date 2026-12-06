use alloc::sync::Arc;
use std::path::Path;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use core::{future::Future, pin::Pin};

/// A file dropped into egui.
///
/// The integration owns the concrete file handle, letting egui remain independent of windowing
/// backends and file APIs.
pub trait DroppedFile: core::fmt::Debug {
    /// The path of the dropped file.
    ///
    /// This is an absolute path on native platforms. On the web, it is a relative path containing
    /// only the file name because browsers do not expose the file's local path.
    fn path(&self) -> &Path;

    /// Read the file contents.
    ///
    /// This is asynchronous because browsers can only read files asynchronously.
    ///
    /// # Errors
    ///
    /// Returns an error if the browser cannot read the file.
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    fn bytes_async(&self) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, String>> + '_>>;

    /// Read the file contents.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read.
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    fn bytes(&self) -> Result<Vec<u8>, String>;

    /// The browser file handle, if this file was dropped on the web.
    ///
    /// Requires the `web_file` feature.
    #[cfg(all(target_arch = "wasm32", target_os = "unknown", feature = "web_file"))]
    fn web_file(&self) -> Option<&web_sys::File> {
        None
    }
}

/// A shared reference to a dropped file.
///
/// With wasm threads, a `web_sys::File` isn't `Send + Sync`,
/// so an integration has to wrap it, for instance with `send_wrapper::SendWrapper`.
pub type DroppedFileHandle = Arc<dyn DroppedFile + Send + Sync>;
