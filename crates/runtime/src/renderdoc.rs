//! RenderDoc's in-application API (diagnosis, `DS_RENDERDOC=1`): renderdoc.dll loaded before
//! Vulkan starts (from `DS_RENDERDOC_DLL`, else RenderDoc's folder under Program Files), so its
//! Vulkan layer records the session; the `rdcap [<frames>]` control command captures that many
//! frames from the next one, written next to the run's log as `rdc_<n>_frame<k>.rdc`.
//! (2026-12-11: the tunnel's one-frame flashes at 1-1, a GPU-side ordering between the parallel
//! workers' batches and the graphics queue's own.)

use std::sync::atomic::{AtomicUsize, Ordering};

/// The API's function table (RENDERDOC_API_1_4_1), its address; 0 none.
static API: AtomicUsize = AtomicUsize::new(0);

const API_VERSION_1_4_1: i32 = 10401;

// Entries of the function table (RENDERDOC_API_1_4_1, pointers in this order).
const SET_CAPTURE_OPTION_U32: usize = 1;
const SET_CAPTURE_FILE_PATH_TEMPLATE: usize = 11;
const GET_NUM_CAPTURES: usize = 13;
const GET_CAPTURE: usize = 14;
const TRIGGER_MULTI_FRAME_CAPTURE: usize = 22;

fn entry(i: usize) -> Option<usize> {
    let t = API.load(Ordering::Acquire);
    if t == 0 {
        return None;
    }
    let f = unsafe { *(t as *const usize).add(i) };
    (f != 0).then_some(f)
}

/// Loads RenderDoc when `DS_RENDERDOC=1` (before Vulkan is loaded).
pub fn init() {
    if std::env::var("DS_RENDERDOC").ok().as_deref() != Some("1") {
        return;
    }
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryExW, LOAD_WITH_ALTERED_SEARCH_PATH};
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let path = std::env::var("DS_RENDERDOC_DLL").ok().unwrap_or_else(|| {
        let pf = std::env::var("ProgramW6432").or_else(|_| std::env::var("ProgramFiles")).unwrap_or_else(|_| "C:\\Program Files".into());
        format!("{pf}\\RenderDoc\\renderdoc.dll")
    });
    unsafe {
        let mut lib = GetModuleHandleW(wide("renderdoc.dll").as_ptr());
        if lib.is_null() {
            lib = LoadLibraryExW(wide(&path).as_ptr(), std::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH);
        }
        if lib.is_null() {
            eprintln!("renderdoc: {path} could not be loaded");
            return;
        }
        let Some(get) = GetProcAddress(lib, c"RENDERDOC_GetAPI".as_ptr() as *const u8) else {
            eprintln!("renderdoc: no RENDERDOC_GetAPI in {path}");
            return;
        };
        let get: unsafe extern "C" fn(i32, *mut *mut core::ffi::c_void) -> i32 = std::mem::transmute(get);
        let mut t: *mut core::ffi::c_void = std::ptr::null_mut();
        if get(API_VERSION_1_4_1, &mut t) != 1 || t.is_null() {
            eprintln!("renderdoc: the API 1.4.1 was refused");
            return;
        }
        API.store(t as usize, Ordering::Release);
        // eRENDERDOC_Option_APIValidation 2 off, CaptureCallstacks 3 off, RefAllResources 8 off,
        // CaptureAllCmdLists 10 on (recorded before the capture began: the workers' too).
        if let Some(f) = entry(SET_CAPTURE_OPTION_U32) {
            let f: unsafe extern "C" fn(i32, u32) -> i32 = std::mem::transmute(f);
            f(10, 1);
        }
    }
}

/// Captures go next to the run's log (once the run directory is known).
pub fn set_dir(dir: &std::path::Path) {
    let Some(f) = entry(SET_CAPTURE_FILE_PATH_TEMPLATE) else { return };
    let Ok(s) = std::ffi::CString::new(dir.join("rdc").to_string_lossy().as_bytes()) else { return };
    unsafe {
        let f: unsafe extern "C" fn(*const core::ffi::c_char) = std::mem::transmute(f);
        f(s.as_ptr());
    }
    crate::info!("renderdoc: loaded; captures go to {} (`rdcap <frames>`)", dir.display());
}

pub fn loaded() -> bool {
    API.load(Ordering::Acquire) != 0
}

/// `rdcap <frames>`: that many frames from the next one.
pub fn capture(frames: u32) -> Result<(), String> {
    let f = entry(TRIGGER_MULTI_FRAME_CAPTURE).ok_or("renderdoc: not loaded (DS_RENDERDOC=1 and RenderDoc installed?)")?;
    unsafe {
        let f: unsafe extern "C" fn(u32) = std::mem::transmute(f);
        f(frames.max(1));
    }
    crate::info!("renderdoc: {frames} frame(s) to capture from flip {}", crate::gpu::FRAMES.load(Ordering::Relaxed));
    Ok(())
}

/// The captures written so far (logged).
pub fn list() -> Result<(), String> {
    let (Some(n), Some(g)) = (entry(GET_NUM_CAPTURES), entry(GET_CAPTURE)) else { return Err("renderdoc: not loaded".into()) };
    unsafe {
        let n: unsafe extern "C" fn() -> u32 = std::mem::transmute(n);
        let g: unsafe extern "C" fn(u32, *mut core::ffi::c_char, *mut u32, *mut u64) -> u32 = std::mem::transmute(g);
        for i in 0..n() {
            let mut len = 0u32;
            let mut ts = 0u64;
            g(i, std::ptr::null_mut(), &mut len, &mut ts);
            let mut buf = vec![0u8; len as usize + 1];
            g(i, buf.as_mut_ptr() as *mut core::ffi::c_char, &mut len, &mut ts);
            let s = String::from_utf8_lossy(&buf[..buf.iter().position(|&b| b == 0).unwrap_or(buf.len())]).to_string();
            crate::info!("renderdoc: capture {i}: {s}");
        }
    }
    Ok(())
}
