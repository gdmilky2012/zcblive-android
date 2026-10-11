mod bot;
mod clickpack;

#[cfg(target_os = "android")]
mod android_ui;

#[cfg(not(feature = "geode"))]
mod game;

#[cfg(not(feature = "geode"))]
mod hooks;

mod utils;

use bot::{Bot, BOT};
use clickpack::Button;
use once_cell::sync::Lazy;
use std::{ffi::c_void, sync::Once};

#[cfg(all(windows, not(feature = "geode")))]
use retour::static_detour;

#[cfg(windows)]
#[allow(unused_imports)]
use windows::Win32::{
    Foundation::{BOOL, HMODULE, HWND, LPARAM, LRESULT, TRUE, WPARAM},
    Graphics::Gdi::{WindowFromDC, HDC},
    System::{
        Console::FreeConsole,
        LibraryLoader::{FreeLibraryAndExitThread, GetModuleHandleA, GetProcAddress},
        SystemServices::{DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH},
        Threading::{CreateThread, THREAD_CREATION_FLAGS},
    },
    UI::WindowsAndMessaging::{CallWindowProcA, SetWindowLongPtrA, GWLP_WNDPROC},
};

// wglSwapBuffers detour
#[cfg(all(windows, not(feature = "geode")))]
static_detour! {
    static h_wglSwapBuffers: unsafe extern "system" fn(HDC) -> i32;
}

/// wglSwapBuffers function type
#[cfg(all(windows, not(feature = "geode")))]
type FnWglSwapBuffers = unsafe extern "system" fn(HDC) -> i32;

/// returned from SetWindowLongPtrA
#[cfg(windows)]
static mut O_WNDPROC: Option<isize> = None;

/// WNDPROC hook
#[cfg(windows)]
#[no_mangle]
unsafe extern "system" fn h_wndproc(
    hwnd: HWND,
    umsg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        log::info!("CallWindowProcW hooked");
    });

    if egui_gl_hook::is_init() {
        let should_skip_wnd_proc = egui_gl_hook::on_event(umsg, wparam.0, lparam.0).unwrap();

        if should_skip_wnd_proc {
            return LRESULT(1);
        }
    }

    CallWindowProcA(
        std::mem::transmute(O_WNDPROC.unwrap()),
        hwnd,
        umsg,
        wparam,
        lparam,
    )
}

/// DLL entrypoint
///
/// # Safety
#[cfg(all(windows, not(feature = "geode")))]
#[no_mangle]
pub unsafe extern "system" fn DllMain(
    dll: *const c_void,
    reason: u32,
    _reserved: *mut c_void,
) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            CreateThread(
                None,
                0,
                Some(zcblive_main),
                Some(dll),
                THREAD_CREATION_FLAGS(0),
                None,
            )
            .unwrap();
        }
        DLL_PROCESS_DETACH => {
            zcblive_uninitialize();
            FreeLibraryAndExitThread(std::mem::transmute::<_, HMODULE>(dll), 0);
        }
        _ => {}
    }
    TRUE
}

#[cfg(windows)]
#[no_mangle]
unsafe extern "C" fn zcblive_on_wgl_swap_buffers(hdc: HDC) {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        log::info!("wglSwapBuffers hooked");
    });

    unsafe {
        // initialize egui_gl_hook
        if !egui_gl_hook::is_init() {
            let hwnd = WindowFromDC(hdc);
            O_WNDPROC = Some(SetWindowLongPtrA(hwnd, GWLP_WNDPROC, h_wndproc as isize));
            egui_gl_hook::init(hdc).unwrap();
        }

        // paint this frame
        let _ = egui_gl_hook::paint(
            hdc,
            Box::new(|ctx| {
                BOT.draw_ui(ctx);
            }),
        )
        .map_err(|e| log::error!("paint() failed: {e}"));

        // #[cfg(not(feature = "geode"))]
        // h_wglSwapBuffers.call(hdc);
    }
}

#[cfg(all(windows, not(feature = "geode")))]
fn hk_wgl_swap_buffers(hdc: HDC) -> i32 {
    unsafe {
        if hdc == HDC(0) {
            return h_wglSwapBuffers.call(hdc);
        }
        zcblive_on_wgl_swap_buffers(hdc);
        h_wglSwapBuffers.call(hdc)
    }
}

/// Main function, first argument is unused
#[cfg(all(windows, not(feature = "geode")))]
#[no_mangle]
unsafe extern "system" fn zcblive_main(_hmod: *mut c_void) -> u32 {
    zcblive_initialize();
    1
}

// DLL externs

#[no_mangle]
unsafe extern "C" fn zcblive_initialize() {
    // wait for enter key on panics
    #[cfg(not(target_os = "android"))]
    {
        let panic_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info: &std::panic::PanicInfo<'_>| {
            panic_hook(info);
            let mut string = String::new();
            std::io::stdin().read_line(&mut string).unwrap();
            std::process::exit(1);
        }));
    }

    // there is no stdin/stdout on Android, send everything to logcat
    #[cfg(target_os = "android")]
    {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Debug)
                .with_tag("zcblive"),
        );
        std::panic::set_hook(Box::new(|info| log::error!("panic: {info}")));
    }

    #[cfg(not(feature = "geode"))]
    BOT.maybe_alloc_console();

    #[cfg(all(feature = "geode", not(target_os = "android")))]
    let _ = simple_logger::SimpleLogger::new().init();

    #[cfg(all(windows, not(feature = "geode")))]
    init_gl_hook();

    // init bot
    BOT.init();
}

#[cfg(all(windows, not(feature = "geode")))]
unsafe fn init_gl_hook() {
    // get swapbuffers function (yes, opengl32.dll is also the 64-bit one)
    let opengl = GetModuleHandleA(windows::core::s!("OPENGL32.dll")).unwrap();
    let swap_buffers: FnWglSwapBuffers =
        std::mem::transmute(GetProcAddress(opengl, windows::core::s!("wglSwapBuffers")));

    log::info!("wglSwapBuffers: {:#X}", swap_buffers as usize);

    // initialize swapbuffers hook
    if let Ok(detour) = h_wglSwapBuffers
        .initialize(swap_buffers, hk_wgl_swap_buffers)
        .map_err(|e| log::error!("failed to initialize wglSwapBuffers: {e}"))
    {
        detour.enable().unwrap();
    }
}

#[no_mangle]
unsafe extern "C" fn zcblive_uninitialize() {
    log::info!("saving config & env before detach...");
    BOT.conf.save();
    BOT.env.save();

    #[cfg(all(windows, not(feature = "geode")))]
    let _ = hooks::disable_hooks().map_err(|e| log::error!("failed to disable hooks: {e}"));

    #[cfg(all(windows, not(feature = "geode")))]
    if h_wglSwapBuffers
        .disable()
        .map_err(|e| log::error!("failed to disable wglSwapBuffers: {e}"))
        .is_ok()
        && BOT.conf.show_console
    {
        let _ = FreeConsole().map_err(|e| log::error!("FreeConsole failed: {e}"));
    }

    BOT = Lazy::new(Box::<Bot>::default);
}

#[no_mangle]
unsafe extern "C" fn zcblive_on_action(button: u8, player2: bool, push: bool) {
    BOT.on_action(Button::from_u8(button), player2, push);
}

/// optional implementation
#[no_mangle]
unsafe extern "C" fn zcblive_on_reset() {
    BOT.on_reset();
}

#[no_mangle]
unsafe extern "C" fn zcblive_set_is_in_level(is_in_level: bool) {
    BOT.is_in_level = is_in_level;
}

/// optional implementation
#[no_mangle]
unsafe extern "C" fn zcblive_set_playlayer_time(playlayer_time: f64) {
    BOT.playlayer_time = playlayer_time;
}

/// can pass NULL to `playlayer`
#[no_mangle]
unsafe extern "C" fn zcblive_on_init(playlayer: usize) {
    BOT.on_init(playlayer);
}

/// equivalent to passing NULL to `zcblive_on_init`. optional implementation
#[no_mangle]
unsafe extern "C" fn zcblive_on_quit() {
    BOT.on_exit();
}

/// optional implementation
#[no_mangle]
unsafe extern "C" fn zcblive_on_death() {
    BOT.on_death();
}

#[no_mangle]
unsafe extern "C" fn zcblive_do_force_player2_sounds() -> bool {
    BOT.conf.force_player2_sounds
}

#[no_mangle]
unsafe extern "C" fn zcblive_do_use_alternate_hook() -> bool {
    BOT.conf.use_alternate_hook
}

/// required for release buttons on death
#[no_mangle]
unsafe extern "C" fn zcblive_on_update(dt: f32) {
    BOT.on_update(dt);
}

#[repr(C)]
pub struct FMODFns {
    extra_driver_data: fn() -> *mut c_void,
}

impl Default for FMODFns {
    fn default() -> Self {
        Self {
            extra_driver_data: unsafe { std::mem::transmute(std::ptr::null_mut() as *mut c_void) },
        }
    }
}

/// required
#[no_mangle]
unsafe extern "C" fn zcblive_set_fmod_callbacks(fmod_fns: FMODFns) {
    //BOT.fmod_fns = fmod_fns;
}

// ---------------------------------------------------------------------------
// Android entry points (called from src/main.cpp)
// ---------------------------------------------------------------------------

/// Sets the base folder where ZCB Live keeps its `.zcb` directory (config,
/// env, clickpacks). Must be called before `zcblive_initialize`.
///
/// On Android the working directory is `/` (read-only), so the process working
/// directory is moved to `path` as well; this also makes the relative `.zcb`
/// paths used by ClickpackDB end up in the right place.
#[no_mangle]
unsafe extern "C" fn zcblive_set_data_dir(path: *const std::ffi::c_char) {
    if path.is_null() {
        return;
    }
    let base = std::path::PathBuf::from(std::ffi::CStr::from_ptr(path).to_string_lossy().to_string());
    let _ = std::fs::create_dir_all(&base);
    #[cfg(target_os = "android")]
    let _ = std::env::set_current_dir(&base)
        .map_err(|e| log::error!("failed to set working directory to {base:?}: {e}"));
    utils::set_data_dir(base.join(".zcb"));
}

#[cfg(target_os = "android")]
mod android_entry {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Whether the menu button / menu may be shown right now (set by C++ every
    /// frame: hidden while playing or in the editor, shown when paused).
    static UI_VISIBLE: AtomicBool = AtomicBool::new(false);
    static WAS_VISIBLE: AtomicBool = AtomicBool::new(false);
    static GL_INIT_FAILED: AtomicBool = AtomicBool::new(false);

    #[no_mangle]
    unsafe extern "C" fn zcblive_android_set_ui_visible(visible: bool) {
        UI_VISIBLE.store(visible, Ordering::Relaxed);
    }

    /// Draws the UI. Call on the GL thread after the game finished drawing the frame.
    #[no_mangle]
    unsafe extern "C" fn zcblive_android_render(width: u32, height: u32) {
        if !UI_VISIBLE.load(Ordering::Relaxed) {
            if WAS_VISIBLE.swap(false, Ordering::Relaxed) && egui_gl_hook::is_init() {
                egui_gl_hook::reset_input();
            }
            return;
        }
        WAS_VISIBLE.store(true, Ordering::Relaxed);

        if !egui_gl_hook::is_init() {
            if GL_INIT_FAILED.load(Ordering::Relaxed) {
                return;
            }
            if let Err(e) = egui_gl_hook::init() {
                log::error!("failed to initialize egui: {e}");
                GL_INIT_FAILED.store(true, Ordering::Relaxed);
                return;
            }
            log::info!("egui initialized ({width}x{height})");
        }

        let _ = egui_gl_hook::paint(
            width,
            height,
            Box::new(|ctx| {
                BOT.draw_ui(ctx);
            }),
        )
        .map_err(|e| log::error!("paint() failed: {e}"));
    }

    /// `phase`: 0 began, 1 moved, 2 ended, 3 cancelled. Coordinates are in
    /// pixels with the origin at the top left. Returns true if the touch was
    /// consumed by the UI and must not reach the game.
    #[no_mangle]
    unsafe extern "C" fn zcblive_android_touch(phase: i32, id: i32, x: f32, y: f32) -> bool {
        if !UI_VISIBLE.load(Ordering::Relaxed) {
            return false;
        }
        egui_gl_hook::on_touch(phase, id, x, y)
    }

    /// Copies the pending url egui wants to open into `buf` (NUL terminated).
    #[no_mangle]
    unsafe extern "C" fn zcblive_android_take_open_url(
        buf: *mut std::ffi::c_char,
        cap: usize,
    ) -> bool {
        let Some(url) = egui_gl_hook::take_open_url() else {
            return false;
        };
        if buf.is_null() || url.len() + 1 > cap {
            return false;
        }
        std::ptr::copy_nonoverlapping(url.as_ptr(), buf as *mut u8, url.len());
        *buf.add(url.len()) = 0;
        true
    }
}
