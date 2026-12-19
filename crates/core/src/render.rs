//! Draws an ASS document with the same libass file FFmpeg loads, returning only the part
//! of the frame the caption covers.
use crate::error::{AppError, ErrorKind, Result};
use libloading::Library;
use std::ffi::{c_char, c_int, c_longlong, c_void};
use std::sync::OnceLock;

#[repr(C)]
struct Image {
    w: c_int,
    h: c_int,
    stride: c_int,
    bitmap: *const u8,
    color: u32,
    dst_x: c_int,
    dst_y: c_int,
    next: *const Image,
}

type Ptr = *mut c_void;

struct Api {
    library_init: unsafe extern "C" fn() -> Ptr,
    library_done: unsafe extern "C" fn(Ptr),
    renderer_init: unsafe extern "C" fn(Ptr) -> Ptr,
    renderer_done: unsafe extern "C" fn(Ptr),
    set_frame_size: unsafe extern "C" fn(Ptr, c_int, c_int),
    set_storage_size: unsafe extern "C" fn(Ptr, c_int, c_int),
    set_fonts: unsafe extern "C" fn(Ptr, *const c_char, *const c_char, c_int, *const c_char, c_int),
    read_memory: unsafe extern "C" fn(Ptr, *const u8, usize, *const c_char) -> Ptr,
    free_track: unsafe extern "C" fn(Ptr),
    render_frame: unsafe extern "C" fn(Ptr, Ptr, c_longlong, *mut c_int) -> *const Image,
    // Keeps the functions above valid.
    _libraries: Library,
}

fn load_api() -> std::result::Result<Api, String> {
    let dir = crate::tools::ffmpeg_dir().map_err(|e| e.to_string())?;
    // SAFETY: loading libass runs no code of ours; the signatures below follow ass.h.
    unsafe {
        #[cfg(windows)]
        let library: Library = {
            use libloading::os::windows::{Library as Win, LOAD_WITH_ALTERED_SEARCH_PATH};
            // Makes Windows look for libass's own DLLs beside it.
            Win::load_with_flags(dir.join("libass-9.dll"), LOAD_WITH_ALTERED_SEARCH_PATH).map_err(|e| e.to_string())?.into()
        };
        #[cfg(not(windows))]
        let library = Library::new(dir.join("libass.so.9")).map_err(|e| e.to_string())?;
        macro_rules! symbol {
            ($name:literal) => {
                *library.get($name).map_err(|e| e.to_string())?
            };
        }
        Ok(Api {
            library_init: symbol!(b"ass_library_init\0"),
            library_done: symbol!(b"ass_library_done\0"),
            renderer_init: symbol!(b"ass_renderer_init\0"),
            renderer_done: symbol!(b"ass_renderer_done\0"),
            set_frame_size: symbol!(b"ass_set_frame_size\0"),
            set_storage_size: symbol!(b"ass_set_storage_size\0"),
            set_fonts: symbol!(b"ass_set_fonts\0"),
            read_memory: symbol!(b"ass_read_memory\0"),
            free_track: symbol!(b"ass_free_track\0"),
            render_frame: symbol!(b"ass_render_frame\0"),
            _libraries: library,
        })
    }
}

fn api() -> Result<&'static Api> {
    static API: OnceLock<std::result::Result<Api, String>> = OnceLock::new();
    API.get_or_init(load_api)
        .as_ref()
        .map_err(|e| AppError::new(ErrorKind::ToolMissing, format!("The caption drawing library couldn't be loaded ({e})."), "Reinstall Autocaption."))
}

/// The caption area of one frame, as straight-alpha RGBA.
pub struct Frame {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

pub struct Rendered {
    pub changed: bool,
    pub frame: Option<Frame>,
}

pub struct Renderer {
    api: &'static Api,
    library: Ptr,
    renderer: Ptr,
    track: Ptr,
    width: u32,
    height: u32,
    fresh: bool,
}

// SAFETY: the pointers are only used through &mut self, one thread at a time.
unsafe impl Send for Renderer {}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Result<Self> {
        let api = api()?;
        let failed = || AppError::new(ErrorKind::Internal, "The caption preview couldn't start.", "Restart Autocaption.");
        // SAFETY: each pointer is checked before use and freed once in Drop.
        unsafe {
            let library = (api.library_init)();
            if library.is_null() {
                return Err(failed());
            }
            let renderer = (api.renderer_init)(library);
            if renderer.is_null() {
                (api.library_done)(library);
                return Err(failed());
            }
            (api.set_frame_size)(renderer, width as c_int, height as c_int);
            (api.set_storage_size)(renderer, width as c_int, height as c_int);
            // The same font setup FFmpeg's ass filter uses: the system's own font lookup.
            (api.set_fonts)(renderer, std::ptr::null(), std::ptr::null(), 1, std::ptr::null(), 1);
            Ok(Self { api, library, renderer, track: std::ptr::null_mut(), width, height, fresh: true })
        }
    }

    pub fn load(&mut self, document: &str) -> Result<()> {
        // SAFETY: libass copies the buffer; the old track is freed exactly once.
        unsafe {
            let track = (self.api.read_memory)(self.library, document.as_ptr(), document.len(), std::ptr::null());
            if track.is_null() {
                return Err(AppError::new(ErrorKind::Internal, "The captions couldn't be drawn.", "Undo the last change."));
            }
            if !self.track.is_null() {
                (self.api.free_track)(self.track);
            }
            self.track = track;
        }
        self.fresh = true;
        Ok(())
    }

    pub fn render(&mut self, seconds: f64) -> Rendered {
        if self.track.is_null() {
            return Rendered { changed: false, frame: None };
        }
        let mut change: c_int = 0;
        // SAFETY: the image list stays valid until the next render call on this renderer.
        let frame = unsafe {
            let first = (self.api.render_frame)(self.renderer, self.track, (seconds * 1000.0).round() as c_longlong, &mut change);
            compose(first, self.width, self.height)
        };
        let changed = std::mem::take(&mut self.fresh) || change != 0;
        Rendered { changed, frame }
    }
}

/// Blends libass's one-colour masks into one image covering just their bounds.
unsafe fn compose(first: *const Image, width: u32, height: u32) -> Option<Frame> {
    let mut images = Vec::new();
    let mut node = first;
    while !node.is_null() {
        let image = &*node;
        if image.w > 0 && image.h > 0 && image.color & 255 != 255 {
            images.push(image);
        }
        node = image.next;
    }
    let x = images.iter().map(|i| i.dst_x).min()?.max(0) as u32;
    let y = images.iter().map(|i| i.dst_y).min()?.max(0) as u32;
    let right = (images.iter().map(|i| i.dst_x + i.w).max()?.max(0) as u32).min(width);
    let bottom = (images.iter().map(|i| i.dst_y + i.h).max()?.max(0) as u32).min(height);
    let (w, h) = (right.checked_sub(x)?, bottom.checked_sub(y)?);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for image in images {
        let colour = [(image.color >> 24) as f32, (image.color >> 16 & 255) as f32, (image.color >> 8 & 255) as f32];
        let opacity = (255 - (image.color & 255)) as f32 / 255.0;
        for row in 0..image.h {
            let mask = std::slice::from_raw_parts(image.bitmap.offset((row * image.stride) as isize), image.w as usize);
            for (col, &m) in mask.iter().enumerate() {
                let (px, py) = (image.dst_x + col as c_int - x as c_int, image.dst_y + row - y as c_int);
                if m == 0 || px < 0 || py < 0 || px >= w as c_int || py >= h as c_int {
                    continue;
                }
                let a = f32::from(m) / 255.0 * opacity;
                let p = &mut rgba[((py as u32 * w + px as u32) * 4) as usize..][..4];
                let under = f32::from(p[3]) / 255.0;
                let out = a + under * (1.0 - a);
                for c in 0..3 {
                    p[c] = ((colour[c] * a + f32::from(p[c]) * under * (1.0 - a)) / out).round() as u8;
                }
                p[3] = (out * 255.0).round() as u8;
            }
        }
    }
    Some(Frame { x, y, w, h, rgba })
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // SAFETY: freed once, track before renderer before library.
        unsafe {
            if !self.track.is_null() {
                (self.api.free_track)(self.track);
            }
            (self.api.renderer_done)(self.renderer);
            (self.api.library_done)(self.library);
        }
    }
}
