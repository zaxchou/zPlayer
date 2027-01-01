//! AppKit owns the main thread. The player thread keeps the shared event loop.
use crate::{platform::Dialog, settings::Language};
use std::ffi::{CStr, CString, c_char, c_void};
type Push = extern "C" fn(*mut c_void, *const c_char);
unsafe extern "C" {
    fn zp_ready();
    fn zp_menu(labels: *const *const c_char);
    fn zp_pointer(x: *mut f64, y: *mut f64);
    fn zp_run(worker: extern "C" fn());
    fn zp_attach(handle: *mut c_void) -> i32;
    fn zp_detach(handle: *mut c_void);
    fn zp_picker(mode: i32, title: *const c_char, dst: *mut c_void, push: Push);
    fn zp_locale() -> *const c_char;
    fn zp_alert(text: *const c_char);
    fn zp_window(key: *const c_char, value: *const c_char);
    fn zp_scale() -> f64;
    fn zp_fullscreen() -> bool;
}
pub fn localize(lang: Language) {
    let names = [
        "退出播放器",
        "播放",
        "打开文件",
        "载入字幕",
        "播放列表",
        "设置",
        "关闭",
        "关于与更新",
        "快捷键",
        "全屏",
    ];
    let labels = names.map(|key| CString::new(lang.tr(key)).expect("built-in label"));
    let ptrs = labels.each_ref().map(|s| s.as_ptr());
    // The main thread copies the labels before returning.
    unsafe { zp_menu(ptrs.as_ptr()) }
}
pub fn ready() {
    unsafe { zp_ready() }
}
pub fn pointer() -> (f64, f64) {
    let mut p = (0., 0.);
    unsafe { zp_pointer(&mut p.0, &mut p.1) }
    p
}
pub fn run() {
    extern "C" fn worker() {
        super::player_main()
    }
    unsafe { zp_run(worker) }
}
pub fn attach(ctx: *mut c_void) -> Result<(), String> {
    let rc = unsafe { zp_attach(ctx) };
    if rc == 0 {
        Ok(())
    } else {
        Err(format!(
            "Could not initialize the macOS video renderer ({rc})"
        ))
    }
}
pub fn detach(ctx: *mut c_void) {
    unsafe { zp_detach(ctx) }
}
pub fn scale() -> f64 {
    unsafe { zp_scale() }
}
pub fn fullscreen() -> bool {
    unsafe { zp_fullscreen() }
}
pub fn locale() -> String {
    unsafe { CStr::from_ptr(zp_locale()).to_string_lossy().into_owned() }
}
pub fn alert(s: &str) {
    if let Ok(text) = CString::new(s) {
        unsafe { zp_alert(text.as_ptr()) }
    }
}
pub fn window(args: &[&str]) {
    let (key, value) = match args {
        ["cycle", "ontop"] => ("ontop", "toggle"),
        ["cycle", "fullscreen"] => ("fullscreen", "toggle"),
        [
            "set",
            key @ ("fullscreen" | "border" | "ontop" | "window-scale" | "title"),
            value,
        ] => (*key, *value),
        _ => return,
    };
    if let (Ok(k), Ok(v)) = (CString::new(key), CString::new(value)) {
        unsafe { zp_window(k.as_ptr(), v.as_ptr()) }
    }
}
pub fn pick(mode: Dialog, lang: Language) -> Result<Vec<String>, String> {
    extern "C" fn push(dst: *mut c_void, path: *const c_char) {
        // The synchronous panel call borrows dst only until it returns.
        unsafe {
            (*dst.cast::<Vec<String>>()).push(CStr::from_ptr(path).to_string_lossy().into_owned())
        };
    }
    let (id, title) = match mode {
        Dialog::Videos => (0, "打开文件"),
        Dialog::Subtitle => (1, "选择字幕"),
        Dialog::SaveList => (2, "保存列表"),
    };
    let title = CString::new(lang.tr(title)).map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    unsafe {
        zp_picker(
            id,
            title.as_ptr(),
            std::ptr::addr_of_mut!(files).cast(),
            push,
        )
    }
    Ok(files)
}
