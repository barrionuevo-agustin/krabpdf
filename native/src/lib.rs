use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice,
};

use krabpdf::{CancellationToken, MAX_STATIC_HTML_BYTES, RenderError, RenderOptions, render_cancellable};

#[cfg(all(target_os = "linux", target_env = "musl"))]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

const MAX_OPTIONS_BYTES: usize = 64 * 1024;

#[repr(C)]
pub struct Buffer {
    data: *mut u8,
    length: usize,
}

impl Buffer {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        length: 0,
    };

    fn from_bytes(bytes: Vec<u8>) -> Self {
        let length = bytes.len();
        let data = Box::into_raw(bytes.into_boxed_slice()).cast::<u8>();
        Self { data, length }
    }
}

/// Render HTML through the C ABI.
///
/// # Safety
/// Input buffers must be readable for their given lengths. The output must be writable and must
/// be released with `krabpdf_buffer_free`. A non-null token must stay alive until this call returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn krabpdf_render(
    html: *const u8,
    html_length: usize,
    options: *const u8,
    options_length: usize,
    cancellation: *const CancellationToken,
    output: *mut Buffer,
) -> i32 {
    if output.is_null() {
        return 1;
    }
    unsafe { output.write(Buffer::EMPTY) };
    let result = catch_unwind(AssertUnwindSafe(|| {
        if html.is_null() || html_length > MAX_STATIC_HTML_BYTES || options_length > MAX_OPTIONS_BYTES {
            return Err(RenderError::InvalidInput(
                "invalid native HTML or options buffer",
            ));
        }
        let html = str::from_utf8(unsafe { slice::from_raw_parts(html, html_length) })
            .map_err(|_| RenderError::InvalidInput("HTML must be UTF-8"))?;
        let options: RenderOptions = if options_length == 0 {
            RenderOptions::default()
        } else {
            if options.is_null() {
                return Err(RenderError::InvalidInput("missing native options buffer"));
            }
            serde_json::from_slice(unsafe { slice::from_raw_parts(options, options_length) })
                .map_err(|_| RenderError::InvalidInput("invalid render options JSON"))?
        };
        let token = unsafe { cancellation.as_ref() }
            .cloned()
            .unwrap_or_default();
        render_cancellable(html, &options, &token)
    }));

    let (status, data) = match result {
        Ok(Ok(pdf)) => (0, pdf),
        Ok(Err(RenderError::Cancelled)) => (2, Vec::new()),
        Ok(Err(error)) => (1, error.to_string().into_bytes()),
        Err(_) => (1, b"native PDF renderer panicked".to_vec()),
    };
    if !data.is_empty() {
        unsafe { output.write(Buffer::from_bytes(data)) };
    }
    status
}

/// Release a buffer allocated by the renderer.
///
/// # Safety
/// Only pass buffers returned by `krabpdf_render`, at most once per buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn krabpdf_buffer_free(buffer: Buffer) {
    if !buffer.data.is_null() {
        let bytes = ptr::slice_from_raw_parts_mut(buffer.data, buffer.length);
        drop(unsafe { Box::from_raw(bytes) });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn krabpdf_cancellation_new() -> *mut CancellationToken {
    Box::into_raw(Box::new(CancellationToken::default()))
}

/// Request cancellation for a native render.
///
/// # Safety
/// The handle returned by `krabpdf_cancellation_new` must still be alive.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn krabpdf_cancellation_cancel(token: *const CancellationToken) {
    if let Some(token) = unsafe { token.as_ref() } {
        token.cancel();
    }
}

/// Release a cancellation handle.
///
/// # Safety
/// Release a handle once, after rendering and any concurrent cancellation calls have returned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn krabpdf_cancellation_free(token: *mut CancellationToken) {
    if !token.is_null() {
        drop(unsafe { Box::from_raw(token) });
    }
}
