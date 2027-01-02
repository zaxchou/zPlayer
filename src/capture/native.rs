//! Windows shell and clipboard helpers. The PNG decoder is loaded only on copy.
use crate::platform::instance::player_window;
use std::{
    ffi::OsString,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    ptr::null_mut,
};
use windows_sys::Win32::{
    Foundation::GlobalFree,
    Graphics::{
        Gdi::{BI_RGB, BITMAPINFOHEADER},
        GdiPlus::{
            BitmapData, GdiplusStartupInput, GpBitmap, GpImage, ImageLockModeRead,
            ImageLockModeUserInputBuf, Rect,
        },
    },
    System::{Com::*, DataExchange::*, LibraryLoader::LOAD_LIBRARY_SEARCH_SYSTEM32, Memory::*},
    UI::Shell::*,
};
fn decode(buf: &[u16]) -> Option<PathBuf> {
    let len = buf.iter().position(|v| *v == 0)?;
    let path = PathBuf::from(OsString::from_wide(&buf[..len]));
    path.is_absolute().then_some(path)
}
pub(super) fn pictures() -> Option<PathBuf> {
    let mut buf = [0; 260];
    // SHGetFolderPathW honors redirected user folders and takes MAX_PATH.
    if unsafe {
        SHGetFolderPathW(
            null_mut(),
            CSIDL_MYPICTURES as i32,
            null_mut(),
            0,
            buf.as_mut_ptr(),
        )
    } != 0
    {
        return None;
    }
    decode(&buf)
}
pub fn choose() -> Option<PathBuf> {
    let mut display = [0; 260];
    let mut buf = [0; 260];
    // The shell owns the dialog. Balance both successful COM initialization
    // results and free the returned PIDL even when the path cannot be resolved.
    unsafe {
        if CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED as u32) < 0 {
            return None;
        }
        let browse = BROWSEINFOW {
            hwndOwner: player_window(),
            pszDisplayName: display.as_mut_ptr(),
            ulFlags: BIF_NEWDIALOGSTYLE | BIF_RETURNONLYFSDIRS,
            ..Default::default()
        };
        let item = SHBrowseForFolderW(&browse);
        let ok = !item.is_null() && SHGetPathFromIDListW(item, buf.as_mut_ptr()) != 0;
        CoTaskMemFree(item.cast());
        CoUninitialize();
        if ok { decode(&buf) } else { None }
    }
}
fn dib_layout(w: u32, h: u32) -> Option<(i32, usize)> {
    let stride = w.checked_mul(3)?.checked_add(3)? & !3;
    let size = stride.checked_mul(h)?;
    // Enough for a 16K frame, while rejecting empty or corrupt dimensions.
    (1..=512 * 1024 * 1024)
        .contains(&size)
        .then_some((stride as i32, size as usize))
}
#[test]
fn clipboard_rows_align_and_reject_impossible_sizes() {
    assert_eq!(dib_layout(642, 360), Some((1928, 694080)));
    assert_eq!(dib_layout(7680, 4320), Some((23040, 99532800)));
    for (w, h) in [
        (0, 360),
        (320, 0),
        (u32::MAX, 2),
        (640, u32::MAX),
        (32768, 32768),
    ] {
        assert_eq!(dib_layout(w, h), None);
    }
}

// Keep GDI+ off the import path for normal playback. Do not search the media
// directory for DLLs. All pointers and handles stay on this worker thread.
pub(super) fn copy(path: &Path) -> Result<bool, libloading::Error> {
    use libloading::os::windows::Library;
    let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: function signatures follow gdiplusflat.h. The library outlives
    // its symbols, images and startup token. Only transfer a complete bitmap.
    unsafe {
        let dll = Library::load_with_flags("gdiplus.dll", LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let init = dll.get::<unsafe extern "system" fn(
            *mut usize,
            *const GdiplusStartupInput,
            *mut std::ffi::c_void,
        ) -> i32>(b"GdiplusStartup\0")?;
        let shutdown = dll.get::<unsafe extern "system" fn(usize)>(b"GdiplusShutdown\0")?;
        let load = dll.get::<unsafe extern "system" fn(*const u16, *mut *mut GpBitmap) -> i32>(
            b"GdipCreateBitmapFromFile\0",
        )?;
        type Dimension = unsafe extern "system" fn(*mut GpImage, *mut u32) -> i32;
        let width = dll.get::<Dimension>(b"GdipGetImageWidth\0")?;
        let height = dll.get::<Dimension>(b"GdipGetImageHeight\0")?;
        let lock = dll.get::<unsafe extern "system" fn(
            *mut GpBitmap,
            *const Rect,
            u32,
            i32,
            *mut BitmapData,
        ) -> i32>(b"GdipBitmapLockBits\0")?;
        let unlock = dll.get::<unsafe extern "system" fn(*mut GpBitmap, *mut BitmapData) -> i32>(
            b"GdipBitmapUnlockBits\0",
        )?;
        let dispose =
            dll.get::<unsafe extern "system" fn(*mut GpImage) -> i32>(b"GdipDisposeImage\0")?;
        let mut token = 0;
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            SuppressExternalCodecs: 1,
            ..Default::default()
        };
        if init(&mut token, &input, null_mut()) != 0 {
            return Ok(false);
        }
        let mut image = null_mut();
        if load(wide.as_ptr(), &mut image) != 0 {
            shutdown(token);
            return Ok(false);
        }
        // Supply the final movable DIB as the decoder's output. No device
        // bitmap, no extra full-frame clone, no dependency on the worker's
        // GDI handles after this thread exits. DIB scan lines are DWORD aligned.
        let dib = (|| {
            let (mut w, mut h) = (0, 0);
            if width(image.cast(), &mut w) != 0 || height(image.cast(), &mut h) != 0 {
                return None;
            }
            let (stride, bytes) = dib_layout(w, h)?;
            let header = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32),
                biPlanes: 1,
                biBitCount: 24,
                biCompression: BI_RGB,
                biSizeImage: bytes as u32,
                ..Default::default()
            };
            // Zero padding at the end of odd-width scanlines as well.
            let mem = GlobalAlloc(
                GMEM_MOVEABLE | GMEM_ZEROINIT,
                header.biSize as usize + bytes,
            );
            if mem.is_null() {
                return None;
            }
            let ptr = GlobalLock(mem).cast::<BITMAPINFOHEADER>();
            if ptr.is_null() {
                GlobalFree(mem);
                return None;
            }
            ptr.write(header);
            const RGB24: i32 = 0x21808; // GDI+ PixelFormat24bppRGB
            let rect = Rect {
                X: 0,
                Y: 0,
                Width: w as i32,
                Height: h as i32,
            };
            let pixels = ptr.add(1).cast();
            let mut data = BitmapData {
                Width: w,
                Height: h,
                Stride: stride,
                PixelFormat: RGB24,
                Scan0: pixels,
                Reserved: 0,
            };
            let flags = (ImageLockModeRead | ImageLockModeUserInputBuf) as u32;
            let ok = if lock(image, &rect, flags, RGB24, &mut data) == 0 {
                let valid = data.Scan0 == pixels && data.Stride == stride;
                unlock(image, &mut data) == 0 && valid
            } else {
                false
            };
            GlobalUnlock(mem);
            if ok {
                Some(mem)
            } else {
                GlobalFree(mem);
                None
            }
        })();
        dispose(image.cast());
        shutdown(token);
        let Some(dib) = dib else { return Ok(false) };
        let owner = player_window();
        if !owner.is_null() {
            for _ in 0..6 {
                if OpenClipboard(owner) != 0 {
                    const CF_DIB: u32 = 8;
                    let copied = EmptyClipboard() != 0 && !SetClipboardData(CF_DIB, dib).is_null();
                    CloseClipboard();
                    if copied {
                        return Ok(true);
                    }
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        }
        GlobalFree(dib);
        Ok(false)
    }
}
