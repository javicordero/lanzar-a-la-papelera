//! Extract the real file/folder icon (or thumbnail) from the platform shell
//! for the intro animation. Other platforms fall back to the bundled glyph.

/// Width, height and straight-alpha RGBA8 pixels.
pub type Rgba = (u32, u32, Vec<u8>);

#[cfg(target_os = "macos")]
pub fn extract_icon(path: &std::path::Path) -> Option<Rgba> {
    // Rune rasterizes the Finder icon (NSWorkspace iconForFile:) off-main-thread.
    let (width, height, rgba) = rune::image::app_icon_rgba(path, 256).ok()?;
    Some((width, height, rgba))
}

#[cfg(all(not(windows), not(target_os = "macos")))]
pub fn extract_icon(_path: &std::path::Path) -> Option<Rgba> {
    None
}

#[cfg(windows)]
pub fn extract_icon(path: &std::path::Path) -> Option<Rgba> {
    use std::ffi::OsStr;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;

    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC,
        GetDIBits, GetObjectW, ReleaseDC,
    };
    use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;
    use windows::Win32::System::Com::CoInitializeEx;
    use windows::Win32::UI::Shell::IShellItemImageFactory;
    use windows::Win32::UI::Shell::SHCreateItemFromParsingName;
    use windows::Win32::UI::Shell::SIIGBF_BIGGERSIZEOK;
    use windows::Win32::UI::Shell::SIIGBF_RESIZETOFIT;
    use windows::core::PCWSTR;

    unsafe {
        // COM may already be initialized on this thread by another component.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let wide: Vec<u16> = OsStr::new(path)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
        let bitmap = factory
            .GetImage(
                SIZE { cx: 128, cy: 128 },
                SIIGBF_RESIZETOFIT | SIIGBF_BIGGERSIZEOK,
            )
            .ok()?;
        let mut raw = BITMAP::default();
        if GetObjectW(
            bitmap.into(),
            size_of::<BITMAP>() as i32,
            Some((&mut raw as *mut BITMAP).cast()),
        ) == 0
        {
            let _ = DeleteObject(bitmap.into());
            return None;
        }
        let width = raw.bmWidth.max(0) as u32;
        let height = raw.bmHeight.max(0) as u32;
        if width == 0 || height == 0 || width > 512 || height > 512 {
            let _ = DeleteObject(bitmap.into());
            return None;
        }
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };
        let mut bgra = vec![0u8; (width * height * 4) as usize];
        let hdc = GetDC(None);
        let lines = GetDIBits(
            hdc,
            bitmap,
            0,
            height,
            Some(bgra.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = ReleaseDC(None, hdc);
        let _ = DeleteObject(bitmap.into());
        if lines == 0 {
            return None;
        }
        let mut rgba = Vec::with_capacity(bgra.len());
        for px in bgra.chunks_exact(4) {
            // Shell 32-bit images use straight alpha; only swap BGRA to RGBA.
            rgba.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
        }
        Some((width, height, rgba))
    }
}
