//! Small, single-threaded binding for the libmpv 2.x client API.
//! No mpv pointer or borrowed event data escapes this module.
use libloading::Library;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::ptr;

type Handle = *mut c_void;
type Str = *const c_char;

#[repr(C)]
struct RawEvent {
    id: c_int,
    error: c_int,
    userdata: u64,
    data: Handle,
}
#[repr(C)]
struct Hook {
    name: Str,
    id: u64,
}
#[repr(C)]
struct Message {
    count: c_int,
    args: *const Str,
}
#[repr(C)]
struct EndFile {
    reason: c_int,
    error: c_int,
}

#[repr(C)]
union Value {
    string: Str,
    flag: c_int,
    int64: i64,
    list: *const NodeList,
    double: f64,
}
#[repr(C)]
struct Node {
    value: Value,
    format: c_int,
}
#[repr(C)]
struct NodeList {
    count: c_int,
    values: *const Node,
    keys: *const Str,
}

const STRING: c_int = 1;
const FLAG: c_int = 3;
const INT: c_int = 4;
const DOUBLE: c_int = 5;
const NODE: c_int = 6;
const ARRAY: c_int = 7;
const MAP: c_int = 8;

// libmpv supplies an initial value and then only sends changes. Never
// subscribe to time-pos: continuous updates would wake a hidden window.
const WATCHED: &[(&CStr, c_int)] = &[
    (c"osd-dimensions", NODE),
    (c"duration", DOUBLE),
    (c"speed", DOUBLE),
    (c"volume", DOUBLE),
    (c"pause", FLAG),
    (c"eof-reached", FLAG),
    (c"mute", FLAG),
    (c"sid", 0),
    (c"aid", 0),
    (c"sub-visibility", FLAG),
    (c"track-list", 0),
    (c"display-hidpi-scale", DOUBLE),
    (c"window-minimized", FLAG),
];

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum VideoCodec {
    H264,
    Hevc,
    #[default]
    Other,
}

#[derive(Default)]
pub struct VideoHint {
    pub width: f64,
    pub height: f64,
    pub fps: f64,
    pub codec: VideoCodec,
}

// Some containers list a proxy before their default UHD video. During
// preloading older mpv builds can still have no selected track.
fn preferred_video(tracks: impl Iterator<Item = (bool, VideoHint)>) -> Option<VideoHint> {
    let mut first = None;
    for (selected, hint) in tracks {
        if selected {
            return Some(hint);
        }
        first.get_or_insert(hint);
    }
    first
}

impl Node {
    fn elements(&self) -> &[Node] {
        if self.format != ARRAY {
            return &[];
        }
        // SAFETY: a libmpv array owns count contiguous nodes. Its pointer
        // may be null for an empty array. Never retain nodes after with_node.
        let list = unsafe { &*self.value.list };
        if list.count <= 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(list.values, list.count as usize) }
    }

    fn fields<'a>(&'a self, mut visit: impl FnMut(&[u8], &'a Node)) {
        if self.format != MAP {
            return;
        }
        // SAFETY: maps from mpv have parallel arrays of count keys and values.
        // They are valid until with_node releases the parent property.
        unsafe {
            let list = &*self.value.list;
            for i in 0..list.count {
                let key = CStr::from_ptr(*list.keys.add(i as usize));
                visit(key.to_bytes(), &*list.values.add(i as usize));
            }
        }
    }

    // Read both axes from one observation. Separate property events can
    // otherwise paint a new width against the previous height during resize.
    fn viewport(&self) -> (f64, f64) {
        let mut size = (0., 0.);
        self.fields(|key, value| {
            if value.format == INT {
                // SAFETY: INT tags the int64 member of this borrowed node.
                let n = unsafe { value.value.int64 } as f64;
                match key {
                    b"w" => size.0 = n,
                    b"h" => size.1 = n,
                    _ => (),
                }
            }
        });
        if size.0 > 0. && size.1 > 0. {
            size
        } else {
            (0., 0.)
        }
    }

    fn track_label(&self, kind: &[u8], selected: Option<i32>) -> Option<(i32, String)> {
        let mut matches = false;
        let mut id = None;
        let (mut title, mut lang, mut codec) = (None, None, None);
        // SAFETY: each tag selects the matching union member. Strings are
        // borrowed from this map and only the chosen label escapes as owned.
        self.fields(|key, n| unsafe {
            if n.format == INT && key == b"id" {
                id = i32::try_from(n.value.int64).ok();
            } else if n.format == STRING {
                let value = CStr::from_ptr(n.value.string).to_bytes();
                if !value.is_empty() {
                    match key {
                        b"type" => matches = value == kind,
                        b"title" => title = Some(value),
                        b"lang" => lang = Some(value),
                        b"codec" => codec = Some(value),
                        _ => (),
                    }
                }
            }
        });
        if !matches || selected.is_some_and(|n| Some(n) != id) {
            return None;
        }
        let primary = title.or(lang).or(codec).unwrap_or_default();
        // Include language next to the title, or codec for untitled audio.
        // Bound both fields before conversion, regardless of metadata size.
        let detail = if title.is_some() {
            lang
        } else if kind == b"audio" {
            codec
        } else {
            None
        };
        let prefix = |value: &[u8], n: usize| -> String {
            String::from_utf8_lossy(&value[..value.len().min(n * 4)])
                .chars()
                .take(n)
                .collect()
        };
        let label = if let Some(extra) = detail.filter(|d| *d != primary) {
            format!("{} · {}", prefix(extra, 5), prefix(primary, 10))
        } else {
            prefix(primary, 13)
        };
        Some((id?, label))
    }

    // No display labels or title allocations when validating remembered tracks.
    fn embedded_id(&self) -> Option<(usize, i32)> {
        let (mut kind, mut id, mut external) = (None, None, false);
        // SAFETY: each union read is guarded by its mpv format.
        self.fields(|key, node| unsafe {
            match (key, node.format) {
                (b"type", STRING) => {
                    kind = match CStr::from_ptr(node.value.string).to_bytes() {
                        b"audio" => Some(0),
                        b"sub" => Some(1),
                        _ => None,
                    }
                }
                (b"id", INT) => id = i32::try_from(node.value.int64).ok(),
                (b"external", FLAG) => external = node.value.flag != 0,
                _ => (),
            }
        });
        (!external).then_some((kind?, id?))
    }
    fn video(&self) -> Option<(bool, VideoHint)> {
        let mut hint = VideoHint::default();
        let (mut video, mut cover, mut selected) = (false, false, false);
        // SAFETY: each access checks the mpv format before reading its union field.
        self.fields(|key, node| unsafe {
            let value = &node.value;
            match (key, node.format) {
                (b"type", STRING) => video = CStr::from_ptr(value.string) == c"video",
                (b"albumart", FLAG) => cover = value.flag != 0,
                (b"selected", FLAG) => selected = value.flag != 0,
                (b"codec", STRING) => {
                    hint.codec = match CStr::from_ptr(value.string).to_bytes() {
                        b"h264" => VideoCodec::H264,
                        b"hevc" => VideoCodec::Hevc,
                        _ => VideoCodec::Other,
                    };
                }
                (b"demux-w", INT) => hint.width = value.int64 as f64,
                (b"demux-h", INT) => hint.height = value.int64 as f64,
                (b"demux-fps", DOUBLE) => hint.fps = value.double,
                _ => (),
            }
        });
        (video && !cover).then_some((selected, hint))
    }
}

#[repr(C)]
struct Property {
    name: Str,
    format: c_int,
    data: Handle,
}

#[derive(Default)]
pub struct Controls {
    pub display_scale: f64,
    pub width: f64,
    pub height: f64,
    pub duration: f64,
    pub speed: f64,
    pub volume: f64,
    pub paused: bool,
    pub minimized: bool,
    pub ended: bool,
    pub muted: bool,
    pub sub_visible: bool,
    pub track_revision: u64,
}
impl Controls {
    fn update(&mut self, key: &CStr, value: Option<f64>) {
        let number = value.unwrap_or(0.);
        match key.to_bytes() {
            // A monitor handoff can momentarily report an unavailable DPI.
            // Keep the last valid monitor until the new scale arrives.
            b"display-hidpi-scale" if number.is_finite() && number > 0. => {
                self.display_scale = number;
            }
            b"duration" => self.duration = number,
            b"speed" => self.speed = value.unwrap_or(1.),
            b"volume" => self.volume = number,
            b"window-minimized" => self.minimized = number != 0.,
            b"pause" => self.paused = number != 0.,
            b"eof-reached" => self.ended = number != 0.,
            b"mute" => self.muted = number != 0.,
            b"sub-visibility" => self.sub_visible = number != 0.,
            _ => (),
        }
    }

    // SAFETY: ev must be an mpv property change from this client's queue,
    // still valid until the next wait. Unavailable properties have no data.
    unsafe fn receive(&mut self, ev: &RawEvent) {
        let Some(&(key, expected)) = WATCHED.get(ev.userdata as usize) else {
            return;
        };
        if key == c"track-list" {
            self.track_revision = self.track_revision.wrapping_add(1);
        }
        if expected == 0 || ev.data.is_null() {
            return;
        }
        let p = unsafe { &*ev.data.cast::<Property>() };
        if key == c"osd-dimensions" {
            (self.width, self.height) = if p.format == NODE && !p.data.is_null() {
                // Owned by mpv until the next wait, no node escapes this call.
                unsafe { &*p.data.cast::<Node>() }.viewport()
            } else {
                (0., 0.)
            };
            return;
        }
        let value = if p.format != expected || p.data.is_null() {
            None
        } else {
            unsafe {
                match p.format {
                    FLAG => Some(*p.data.cast::<c_int>() as f64),
                    DOUBLE => Some(*p.data.cast::<f64>()),
                    _ => None,
                }
            }
        };
        self.update(key, value)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    Press, // Atomic binding, no matching release.
    Down,
    Repeat,
}

pub enum Event {
    Idle,
    Shutdown,
    Start,
    Preloaded(u64),
    Unload(u64),
    Loaded,
    Restart,
    Change,
    VideoChange,
    QueueChange,
    DecoderChange(bool),
    Motion,
    Action(std::borrow::Cow<'static, str>, KeyState),
    ArrowUp,
    #[cfg(windows)]
    Open(String),
    Failed(String),
    Captured(bool),
    Other,
}

// script-binding distinguishes key repeat from an independent tap. Older
// backends may only provide 'p', which uses the regular tap debounce.
fn binding(name: &CStr, state: &[u8]) -> Event {
    if name == c"zplayer-button" {
        let action = match state {
            [_, _, b'c', ..] => "cancel-button",
            [b'd', ..] => "press",
            [b'u' | b'p', ..] => "click",
            _ => return Event::Other,
        };
        return Event::Action(action.into(), KeyState::Press);
    }
    let key = if name == c"zplayer-forward" {
        "forward"
    } else if name == c"zplayer-back" {
        "back"
    } else {
        return Event::Other;
    };
    match state {
        [_, _, b'c', ..] | [b'u', ..] => Event::ArrowUp,
        [b'r', ..] => Event::Action(key.into(), KeyState::Repeat),
        [b'd', ..] => Event::Action(key.into(), KeyState::Down),
        [b'p', ..] => Event::Action(key.into(), KeyState::Press),
        _ => Event::Other,
    }
}

// The first playable file always uses the argv API. For a saved queue or
// a long tail, amortize synchronous round trips to the playback thread.
// Reuse one bounded buffer. Never feed arbitrary commands to the parser.
#[derive(Default)]
pub struct Appends {
    line: String,
    count: usize,
}
impl Appends {
    fn eligible(path: &str) -> bool {
        path.len() <= 1024
            && std::path::Path::new(path).is_absolute()
            && !path
                .bytes()
                .any(|c| matches!(c, 0..=31 | 127 | b'"' | b';' | b'$'))
    }
    pub fn push(&mut self, m: &Mpv, path: &str) -> Result<(), String> {
        if !Self::eligible(path) {
            self.flush(m)?;
            return m.loadfile(path, true);
        }
        if self.count == 32 || self.line.len() + 2 * path.len() + 32 > 8192 {
            self.flush(m)?;
        }
        if self.count != 0 {
            self.line.push_str("; ");
        }
        self.line.push_str("raw loadfile \"");
        for ch in path.chars() {
            if ch == '\\' {
                self.line.push('\\');
            }
            self.line.push(ch);
        }
        self.line.push_str("\" append");
        self.count += 1;
        Ok(())
    }
    pub fn flush(&mut self, m: &Mpv) -> Result<(), String> {
        if self.count == 0 {
            return Ok(());
        }
        self.line.push('\0');
        // SAFETY: Only eligible paths and fixed literals are in the buffer.
        // mpv_command_string consumes the NUL-terminated line synchronously.
        let rc = unsafe { (m.command_string)(m.ctx, self.line.as_ptr().cast()) };
        self.line.clear();
        self.count = 0;
        m.check(rc)
    }
}

pub struct Mpv {
    pub controls: Controls,
    ctx: Handle,
    destroy: unsafe extern "C" fn(Handle),
    option: unsafe extern "C" fn(Handle, Str, Str) -> c_int,
    init: unsafe extern "C" fn(Handle) -> c_int,
    send: unsafe extern "C" fn(Handle, u64, *const Str) -> c_int,
    command: unsafe extern "C" fn(Handle, *const Str) -> c_int,
    command_string: unsafe extern "C" fn(Handle, Str) -> c_int,
    get: unsafe extern "C" fn(Handle, Str) -> *mut c_char,
    set_property: unsafe extern "C" fn(Handle, Str, c_int, Handle) -> c_int,
    get_property: unsafe extern "C" fn(Handle, Str, c_int, Handle) -> c_int,
    free_node: unsafe extern "C" fn(*mut Node),
    free: unsafe extern "C" fn(Handle),
    error: unsafe extern "C" fn(c_int) -> Str,
    observe: unsafe extern "C" fn(Handle, u64, Str, c_int) -> c_int,
    hook_add: unsafe extern "C" fn(Handle, u64, Str, c_int) -> c_int,
    hook_continue: unsafe extern "C" fn(Handle, u64) -> c_int,
    #[cfg(windows)]
    wakeup: unsafe extern "C" fn(Handle, unsafe extern "C" fn(Handle), Handle),
    wait: unsafe extern "C" fn(Handle, f64) -> *const RawEvent,
}

// Playback and short-lived audio probes share one module. Never unload
// codec code between probes while native worker threads may still be exiting.
// Each context still has its own mpv_terminate_destroy.
pub fn library() -> Result<&'static Library, String> {
    static MODULE: std::sync::LazyLock<Result<Library, String>> =
        std::sync::LazyLock::new(load_library);
    MODULE.as_ref().map_err(Clone::clone)
}

#[cfg(windows)]
fn load_library() -> Result<Library, String> {
    use windows_sys::Win32::System::LibraryLoader::{
        LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };
    let path = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("libmpv-2.dll");
    // Resolve dependencies only from our distribution or System32, never the movie's folder.
    unsafe {
        libloading::os::windows::Library::load_with_flags(
            &path,
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    }
    .map(Into::into)
    .map_err(|e| format!("无法加载 {}，请完整解压播放器。\n{e}", path.display()))
}

#[cfg(target_os = "macos")]
fn load_library() -> Result<Library, String> {
    // AppKit bridge links the same copy. Resolve the shared Rust API on it.
    Ok(libloading::os::unix::Library::this().into())
}
#[cfg(not(any(windows, target_os = "macos")))]
fn load_library() -> Result<Library, String> {
    unsafe { Library::new("libmpv.so.2") }.map_err(|e| format!("请安装 libmpv2\n{e}"))
}

// All common controls and seeks fit on the stack. Keep long subtitle
// paths, messages and variable-length commands on the checked CString path.
fn short_command(args: &[&str], buf: &mut [u8; 128]) -> Option<[Str; 9]> {
    if args.is_empty() || args.len() > 8 {
        return None;
    }
    let mut used = 0;
    for s in args {
        let end = used + s.len();
        if end >= buf.len() || s.as_bytes().contains(&0) {
            return None;
        }
        buf[used..end].copy_from_slice(s.as_bytes());
        buf[end] = 0;
        used = end + 1;
    }
    let mut pointers = [ptr::null(); 9];
    for (slot, part) in pointers
        .iter_mut()
        .zip(buf[..used].split_inclusive(|c| *c == 0))
    {
        *slot = part.as_ptr().cast();
    }
    Some(pointers)
}

// Audio cards display only a prefix and suffix. Keep both ends of
// untrusted tags without making a second full copy of megabyte fields.
fn tag_text(bytes: &[u8]) -> String {
    if bytes.len() <= 256 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let mut head = 192;
    let mut tail = bytes.len() - 64;
    let continuation = |b: u8| b & 0xc0 == 0x80;
    while head > 189 && continuation(bytes[head]) {
        head -= 1;
    }
    while tail < bytes.len() - 61 && continuation(bytes[tail]) {
        tail += 1;
    }
    let mut label = String::with_capacity(260);
    label.push_str(&String::from_utf8_lossy(&bytes[..head]));
    label.push('…');
    label.push_str(&String::from_utf8_lossy(&bytes[tail..]));
    label
}

// Only speculate when the decoder is actually known. A missing property
// during negotiation or fallback is not proof of hardware acceleration.
fn conservative_preview(decoder: &[u8]) -> bool {
    matches!(decoder, b"" | b"no" | b"auto" | b"unknown") || decoder.ends_with(b"-copy")
}

#[test]
fn speculative_preview_needs_a_negotiated_decoder() {
    for name in ["", "no", "unknown", "auto", "d3d11va-copy", "vaapi-copy"] {
        assert!(conservative_preview(name.as_bytes()));
    }
    assert!(!conservative_preview(b"d3d11va"));
    assert!(!conservative_preview(b"vaapi"));
}

impl Mpv {
    pub fn conservative_preview(&self) -> bool {
        self.text_property(c"hwdec-current", conservative_preview)
    }

    pub fn new(lib: &'static Library) -> Result<Self, String> {
        // SAFETY: typed symbols follow mpv/client.h. The library lives through destroy().
        unsafe {
            macro_rules! symbol {
                ($name:literal) => {
                    *lib.get(concat!("mpv_", $name, "\0").as_bytes())
                        .map_err(|e| e.to_string())?
                };
            }
            let version: unsafe extern "C" fn() -> std::ffi::c_ulong =
                symbol!("client_api_version");
            if version() >> 16 != 2 {
                return Err("需要 libmpv 2.x 客户端接口".into());
            }
            let create: unsafe extern "C" fn() -> Handle = symbol!("create");
            let mut api = Self {
                controls: Controls::default(),
                ctx: ptr::null_mut(),
                destroy: symbol!("terminate_destroy"),
                option: symbol!("set_option_string"),
                init: symbol!("initialize"),
                send: symbol!("command_async"),
                command: symbol!("command"),
                command_string: symbol!("command_string"),
                get: symbol!("get_property_string"),
                set_property: symbol!("set_property"),
                get_property: symbol!("get_property"),
                free_node: symbol!("free_node_contents"),
                free: symbol!("free"),
                error: symbol!("error_string"),
                observe: symbol!("observe_property"),
                hook_add: symbol!("hook_add"),
                hook_continue: symbol!("hook_continue"),
                #[cfg(windows)]
                wakeup: symbol!("set_wakeup_callback"),
                wait: symbol!("wait_event"),
            };
            api.ctx = create();
            if api.ctx.is_null() {
                return Err("无法创建播放引擎".into());
            }
            Ok(api)
        }
    }

    fn check(&self, code: c_int) -> Result<(), String> {
        if code >= 0 {
            Ok(())
        } else {
            Err(unsafe { CStr::from_ptr((self.error)(code)) }
                .to_string_lossy()
                .into_owned())
        }
    }

    // libmpv consumes both strings synchronously. Fixed startup options
    // already have a NUL terminator and need no temporary allocations.
    pub fn option(&self, key: &CStr, value: &CStr) -> Result<(), String> {
        self.check(unsafe { (self.option)(self.ctx, key.as_ptr(), value.as_ptr()) })
            .map_err(|e| format!("{}={}: {e}", key.to_string_lossy(), value.to_string_lossy()))
    }
    pub fn option_text(&self, key: &CStr, value: &str) -> Result<(), String> {
        self.option(key, &CString::new(value).map_err(|e| e.to_string())?)
    }
    pub fn bind_keys(&self) -> Result<(), String> {
        const KEYS: &CStr =
            match CStr::from_bytes_with_nul(concat!(include_str!("input.conf"), "\0").as_bytes()) {
                Ok(s) => s,
                Err(_) => panic!("NUL in input.conf"),
            };
        let args = [
            c"define-section".as_ptr(),
            c"default".as_ptr(),
            KEYS.as_ptr(),
            c"force".as_ptr(),
            ptr::null(),
        ];
        self.check(unsafe { (self.command)(self.ctx, args.as_ptr()) })
    }
    #[cfg(target_os = "macos")]
    pub fn attach_window(&self) -> Result<(), String> {
        crate::macos::attach(self.ctx)
    }
    pub fn initialize(&self) -> Result<(), String> {
        self.check(unsafe { (self.init)(self.ctx) })
    }
    pub fn before_decode(&self) -> Result<(), String> {
        self.check(unsafe { (self.hook_add)(self.ctx, 0, c"on_preloaded".as_ptr(), 50) })
    }
    pub fn before_unload(&self) -> Result<(), String> {
        self.check(unsafe { (self.hook_add)(self.ctx, 1, c"on_unload".as_ptr(), 50) })
    }
    pub fn resume(&self, id: u64) -> Result<(), String> {
        self.check(unsafe { (self.hook_continue)(self.ctx, id) })
    }
    pub fn watch_controls(&self) -> Result<(), String> {
        for (i, &(key, format)) in WATCHED.iter().enumerate() {
            if key == c"display-hidpi-scale" {
                continue; // Only needed once an overlay is visible.
            }
            self.check(unsafe { (self.observe)(self.ctx, i as u64, key.as_ptr(), format) })?;
        }
        // No polling while playing. A driver may reject a later sequence
        // after successfully decoding the first GOP.
        self.check(unsafe {
            (self.observe)(self.ctx, u64::MAX - 1, c"hwdec-current".as_ptr(), STRING)
        })?;
        // MPV_FORMAT_NONE sends a change notification without materializing a list.
        self.check(unsafe { (self.observe)(self.ctx, u64::MAX, c"playlist".as_ptr(), 0) })
    }

    pub fn watch_display_scale(&mut self) -> Result<(), String> {
        let key = c"display-hidpi-scale";
        let id = WATCHED.iter().position(|entry| entry.0 == key).unwrap();
        self.check(unsafe {
            (self.observe)(self.ctx, id as u64, c"display-hidpi-scale".as_ptr(), DOUBLE)
        })?;
        // Seed the very first paint before the initial change event arrives.
        self.controls.update(key, Some(self.read_number(key)));
        Ok(())
    }

    pub fn loadfile(&self, path: &str, append: bool) -> Result<(), String> {
        let mut scratch = [0; 320];
        let owned;
        let path = if path.len() < scratch.len() {
            scratch[..path.len()].copy_from_slice(path.as_bytes());
            CStr::from_bytes_with_nul(&scratch[..=path.len()]).map_err(|e| e.to_string())?
        } else {
            owned = CString::new(path).map_err(|e| e.to_string())?;
            owned.as_c_str()
        };
        let args = [
            c"loadfile".as_ptr(),
            path.as_ptr(),
            if append { c"append" } else { c"replace" }.as_ptr(),
            ptr::null(),
        ];
        // SAFETY: mpv_command consumes the null-terminated arguments synchronously.
        self.check(unsafe { (self.command)(self.ctx, args.as_ptr()) })
    }
    pub fn cmd(&self, args: &[&str]) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        crate::macos::window(args);
        let Some(name) = args.first() else {
            return Err("Empty mpv command".into());
        };
        let mut buf = [0; 128];
        if let Some(pointers) = short_command(args, &mut buf) {
            // SAFETY: buf owns each NUL-terminated string for the whole
            // synchronous call. The last argument is followed by a null.
            return self
                .check(unsafe { (self.command)(self.ctx, pointers.as_ptr()) })
                .map_err(|e| format!("{name}: {e}"));
        }
        self.long_command(args)
    }

    #[cold]
    pub fn capture(&self, path: &str, subs: bool) -> Result<(), String> {
        let path = CString::new(path).map_err(|e| e.to_string())?;
        let mode = if subs { c"subtitles" } else { c"video" };
        let args = [
            c"screenshot-to-file".as_ptr(),
            path.as_ptr(),
            mode.as_ptr(),
            ptr::null(),
        ];
        // mpv copies all arguments before returning and posts COMMAND_REPLY.
        self.check(unsafe { (self.send)(self.ctx, 0x5348, args.as_ptr()) })
    }
    fn long_command(&self, args: &[&str]) -> Result<(), String> {
        let strings = args
            .iter()
            .map(|s| CString::new(*s))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let mut pointers: Vec<_> = strings.iter().map(|s| s.as_ptr()).collect();
        pointers.push(ptr::null());
        self.check(unsafe { (self.command)(self.ctx, pointers.as_ptr()) })
            .map_err(|e| format!("{}: {e}", args[0]))
    }
    // mpv_command is synchronous. Borrow the painter's reusable buffer instead
    // of cloning the entire overlay and allocating a Vec for every update.
    pub fn overlay(&self, ass: &mut String, size: (i32, i32)) -> Result<(), String> {
        let width = CString::new(size.0.to_string()).unwrap();
        let height = CString::new(size.1.to_string()).unwrap();
        ass.push('\0');
        let result = match CStr::from_bytes_with_nul(ass.as_bytes()) {
            Ok(data) => {
                let args = [
                    c"osd-overlay".as_ptr(),
                    c"1".as_ptr(),
                    c"ass-events".as_ptr(),
                    data.as_ptr(),
                    width.as_ptr(),
                    height.as_ptr(),
                    c"200".as_ptr(),
                    ptr::null(),
                ];
                // SAFETY: all strings live until command returns. mpv does not
                // retain the pointer array, which ends with the required null.
                self.check(unsafe { (self.command)(self.ctx, args.as_ptr()) })
                    .map_err(|e| format!("osd-overlay: {e}"))
            }
            Err(e) => Err(e.to_string()),
        };
        ass.pop();
        result
    }

    pub fn playlist_filename(&self, index: usize) -> String {
        let key = format!("playlist/{index}/filename\0");
        self.get(CStr::from_bytes_with_nul(key.as_bytes()).unwrap())
    }

    // Static property names are already NUL terminated in the binary.
    pub fn get(&self, key: &CStr) -> String {
        self.text_property(key, |s| String::from_utf8_lossy(s).into_owned())
    }

    pub fn display_tag(&self, key: &CStr) -> String {
        self.text_property(key, tag_text)
    }

    // Inspect short flags in the mpv buffer without allocating a second String.
    // Match get()'s empty value for properties unavailable during startup.
    pub fn text_is(&self, key: &CStr, expected: &[u8]) -> bool {
        self.text_property(key, |value| value == expected)
    }

    fn text_property<T>(&self, key: &CStr, convert: impl FnOnce(&[u8]) -> T) -> T {
        unsafe {
            let s = (self.get)(self.ctx, key.as_ptr());
            if s.is_null() {
                return convert(&[]);
            }
            let value = convert(CStr::from_ptr(s).to_bytes());
            (self.free)(s.cast());
            value
        }
    }
    // The temporary property tree belongs to this call. The result cannot
    // borrow a node, and even an empty or unexpected tree must be released.
    fn with_node<T>(&self, key: &CStr, read: impl FnOnce(&Node) -> T) -> Option<T> {
        let mut node = std::mem::MaybeUninit::<Node>::uninit();
        // SAFETY: MPV_FORMAT_NODE returns an owned tree on success only.
        unsafe {
            if (self.get_property)(self.ctx, key.as_ptr(), NODE, node.as_mut_ptr().cast()) < 0 {
                return None;
            }
            let mut node = node.assume_init();
            let result = read(&node);
            (self.free_node)(&mut node);
            Some(result)
        }
    }

    // One consistent snapshot for both export and opt-in session persistence.
    // Paths are borrowed from mpv only while visiting the list. Never keep a
    // second owned copy of all filenames alongside the serialized output.
    pub fn playlist_paths(&self, mut visit: impl FnMut(&str) -> Option<()>) -> Option<()> {
        self.with_node(c"playlist", |list| {
            if list.format != ARRAY {
                return None;
            }
            for item in list.elements() {
                let mut path = None;
                item.fields(|key, node| {
                    if key == b"filename" && node.format == STRING {
                        // SAFETY: the tagged string is valid until with_node returns.
                        path = unsafe { CStr::from_ptr(node.value.string) }.to_str().ok();
                    }
                });
                visit(path?)?;
            }
            Some(())
        })?
    }

    #[cfg(target_os = "macos")]
    pub fn pointer(&self) -> (f64, f64) {
        crate::macos::pointer()
    }
    #[cfg(not(target_os = "macos"))]
    pub fn pointer(&self) -> (f64, f64) {
        self.with_node(c"mouse-pos", |node| {
            let mut point = (-1., -1.);
            node.fields(|name, value| {
                if value.format == INT {
                    // SAFETY: the tag above selects the int64 union member.
                    let px = unsafe { value.value.int64 } as f64;
                    match name {
                        b"x" => point.0 = px,
                        b"y" => point.1 = px,
                        _ => (),
                    }
                }
            });
            point
        })
        .unwrap_or((-1., -1.))
    }

    // Read the metadata in one core round trip while on_preloaded is blocked.
    // Inspect a single temporary mpv tree before releasing the decoder.
    pub fn startup_tracks(&self, saved: [i32; 2]) -> (Option<VideoHint>, [bool; 2]) {
        self.with_node(c"track-list", |tracks| {
            let rows = tracks.elements();
            let video = preferred_video(rows.iter().filter_map(Node::video));
            let mut valid = [false; 2];
            if saved.iter().any(|&id| id > 0) {
                for (kind, id) in rows.iter().filter_map(Node::embedded_id) {
                    valid[kind] |= id > 0 && saved[kind] == id;
                }
            }
            (video, valid)
        })
        .unwrap_or_default()
    }
    pub fn embedded(&self, sub: bool, id: i32) -> bool {
        self.with_node(c"track-list", |rows| {
            rows.elements()
                .iter()
                .any(|row| row.embedded_id() == Some((usize::from(sub), id)))
        })
        .unwrap_or(false)
    }
    pub fn selected_label(&self, kind: &str, id: i32) -> Option<String> {
        self.with_node(c"track-list", |tracks| {
            tracks.elements().iter().find_map(|node| {
                node.track_label(kind.as_bytes(), Some(id))
                    .map(|(_, name)| name)
            })
        })
        .flatten()
    }

    pub fn track_labels(&self, kind: &str, limit: usize) -> Vec<(i32, String)> {
        self.with_node(c"track-list", |tracks| {
            tracks
                .elements()
                .iter()
                .filter_map(|node| node.track_label(kind.as_bytes(), None))
                .take(limit)
                .collect()
        })
        .unwrap_or_default()
    }

    pub fn selected_track_id(&self, subtitle: bool) -> i32 {
        self.read_number(if subtitle { c"sid" } else { c"aid" }) as i32
    }
    // The time-pos setter queues an absolute seek without mpv's command
    // repeat delay. Setup enables high-resolution absolute seeks explicitly.
    pub fn seek_exact(&self, mut seconds: f64) -> Result<(), String> {
        if !seconds.is_finite() || seconds < 0. {
            return Err("无效的播放位置".into());
        }
        // SAFETY: MPV_FORMAT_DOUBLE is a synchronous pointer to one double.
        self.check(unsafe {
            (self.set_property)(
                self.ctx,
                c"time-pos".as_ptr(),
                DOUBLE,
                ptr::addr_of_mut!(seconds).cast(),
            )
        })
    }

    pub fn time_pos(&self) -> f64 {
        self.read_number(c"time-pos")
    }
    pub fn read_number(&self, key: &CStr) -> f64 {
        let mut value = 0_f64;
        let rc = unsafe {
            (self.get_property)(
                self.ctx,
                key.as_ptr(),
                DOUBLE,
                ptr::addr_of_mut!(value).cast(),
            )
        };
        if rc < 0 { 0. } else { value }
    }
    // Called only while the on_preloaded hook holds decoder creation.
    // Avoid a string command and its temporary argument allocations.
    #[cfg(windows)]
    pub fn enable_direct_sampling(&self) {
        let mut enabled: c_int = 1;
        // SAFETY: MPV_FORMAT_FLAG expects an int pointer, consumed synchronously.
        unsafe {
            (self.set_property)(
                self.ctx,
                c"d3d11va-zero-copy".as_ptr(),
                FLAG,
                ptr::addr_of_mut!(enabled).cast(),
            );
        }
    }

    pub fn yes(&self, key: &CStr) -> bool {
        #[cfg(target_os = "macos")]
        if key == c"fullscreen" {
            return crate::macos::fullscreen();
        }
        let mut flag: c_int = 0;
        let rc = unsafe {
            (self.get_property)(self.ctx, key.as_ptr(), FLAG, ptr::addr_of_mut!(flag).cast())
        };
        rc >= 0 && flag != 0
    }

    #[cfg(windows)]
    pub unsafe fn wake_thread(&self, callback: unsafe extern "C" fn(Handle), thread: u32) {
        unsafe { (self.wakeup)(self.ctx, callback, thread as usize as Handle) }
    }
    pub fn wait(&mut self, seconds: f64) -> Event {
        // mpv_wait_event always returns a valid event. Data is owned by mpv
        // until the next wait; copy only the fields we use before returning.
        unsafe {
            let ev = &*(self.wait)(self.ctx, seconds);
            match ev.id {
                0 => Event::Idle,
                1 => Event::Shutdown,
                5 if ev.userdata == 0x5348 => Event::Captured(ev.error >= 0),
                6 => Event::Start,
                7 => {
                    let end = &*ev.data.cast::<EndFile>();
                    if end.reason == 4 {
                        Event::Failed(self.check(end.error).err().unwrap_or_default())
                    } else {
                        Event::Other
                    }
                }
                8 => Event::Loaded,
                16 => {
                    let msg = &*ev.data.cast::<Message>();
                    if msg.count >= 3 && CStr::from_ptr(*msg.args) == c"key-binding" {
                        binding(
                            CStr::from_ptr(*msg.args.add(1)),
                            CStr::from_ptr(*msg.args.add(2)).to_bytes(),
                        )
                    } else if msg.count == 1 {
                        let key = CStr::from_ptr(*msg.args);
                        if key == c"move" {
                            Event::Motion
                        } else {
                            Event::Action(
                                key.to_string_lossy().into_owned().into(),
                                KeyState::Press,
                            )
                        }
                    } else {
                        Event::Other
                    }
                }
                22 if ev.userdata == u64::MAX => Event::QueueChange,
                22 if ev.userdata == u64::MAX - 1 => {
                    // STRING change events carry a pointer to the value (char **).
                    // Unavailable between tracks, when there is no decoder.
                    if ev.data.is_null() {
                        return Event::DecoderChange(true);
                    }
                    let prop = &*ev.data.cast::<Property>();
                    if prop.format != STRING || prop.data.is_null() {
                        return Event::DecoderChange(true);
                    }
                    let decoder = *prop.data.cast::<Str>();
                    if decoder.is_null() {
                        return Event::DecoderChange(true);
                    }
                    Event::DecoderChange(conservative_preview(CStr::from_ptr(decoder).to_bytes()))
                }
                22 => {
                    self.controls.receive(ev);
                    #[cfg(target_os = "macos")]
                    {
                        self.controls.display_scale = crate::macos::scale();
                    }
                    Event::Change
                }
                17 => Event::VideoChange,
                24 => Event::Change,
                21 => Event::Restart,
                25 if ev.userdata == 1 => Event::Unload((*ev.data.cast::<Hook>()).id),
                25 => Event::Preloaded((*ev.data.cast::<Hook>()).id),
                _ => Event::Other,
            }
        }
    }
}
impl Drop for Mpv {
    fn drop(&mut self) {
        if !self.ctx.is_null() {
            #[cfg(target_os = "macos")]
            crate::macos::detach(self.ctx);
            unsafe { (self.destroy)(self.ctx) }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn decoder_uses_selected_video_and_stops_at_it() {
        let track = |width| super::VideoHint {
            width,
            ..Default::default()
        };
        let proxy = || (false, track(960.));
        let selected = [proxy(), (true, track(7680.))]
            .into_iter()
            .chain(std::iter::from_fn(|| panic!("scanned past selected track")));
        assert_eq!(super::preferred_video(selected).unwrap().width, 7680.);
        assert_eq!(
            super::preferred_video([proxy(), (false, track(3840.))].into_iter())
                .unwrap()
                .width,
            960.
        );
        assert!(super::preferred_video(std::iter::empty()).is_none());
    }

    use super::*;

    #[test]
    fn queue_uses_literal_argv_for_ambiguous_paths() {
        let root = std::env::temp_dir();
        for file in ["x;quit", "a\"b", "$name", "a\0b", "a\rb", "a\nb", "a\tb"] {
            assert!(!Appends::eligible(root.join(file).to_str().unwrap()));
        }
        assert!(!Appends::eligible("video.mp4"));
        assert!(!Appends::eligible("https://example.org/video.mp4"));
        assert!(!Appends::eligible(
            root.join("x".repeat(1025)).to_str().unwrap()
        ));
    }

    #[test]
    #[ignore = "Requires libmpv 2.x"]
    fn queue_batches_preserve_literal_names_and_stay_idle() {
        let m = Mpv::new(library().unwrap()).unwrap();
        m.option(c"config", c"no").unwrap();
        m.option(c"load-scripts", c"no").unwrap();
        m.option(c"idle", c"yes").unwrap();
        m.initialize().unwrap();
        let root = std::env::temp_dir().join("show");
        let mut expected = Vec::new();
        let mut batch = Appends::default();
        for i in 0..141 {
            let leaf = match i {
                34 => "a;quit.mp4",
                35 => "quote\".mp4",
                85 => "cost${pause}.mp4",
                89..=113 => &"abc".repeat(250),
                _ => "测试 #1 🐈.mkv",
            };
            let name = root.join(leaf).to_str().unwrap().to_owned();
            batch.push(&m, &name).unwrap();
            assert!(batch.line.len() <= 8192 && batch.count <= 32);
            expected.push(name);
        }
        batch.flush(&m).unwrap();
        let mut got = vec![];
        m.playlist_paths(|p| {
            got.push(p.to_owned());
            Some(())
        })
        .unwrap();
        assert_eq!(got, expected);
        assert!(m.text_is(c"path", b""));
        assert!(m.text_is(c"idle-active", b"yes"));
        assert!(!m.text_is(c"idle-active", b"no"));
        assert!(m.yes(c"idle-active"));
    }

    #[test]
    #[ignore = "Requires libmpv 2.x"]
    fn probes_share_the_playback_library() {
        let first = library().unwrap();
        let worker = std::thread::spawn(|| library().unwrap());
        assert!(std::ptr::eq(first, worker.join().unwrap()));
    }

    #[test]
    fn music_tags_keep_multibyte_ends_without_caching_the_full_field() {
        for n in 1..=4 {
            let original = format!("{}{}{}", "a".repeat(n), "🎧".repeat(262144), "尾".repeat(n));
            let shown = tag_text(original.as_bytes());
            assert!(shown.starts_with(&"a".repeat(n)) && shown.ends_with(&"尾".repeat(n)));
            assert!(shown.len() <= 259 && !shown.contains('�'));
        }
        assert_eq!(tag_text("片头 🎵".as_bytes()), "片头 🎵");
        assert!(tag_text(&[0x80; 2048]).len() <= 771);
    }

    #[test]
    fn command_boundaries_keep_empty_and_multibyte_arguments() {
        let mut buf = [0xff; 128];
        for args in [
            &["set", "title", "中文", ""][..],
            &[""; 8],
            &[&"a".repeat(127)],
        ] {
            let pointers = short_command(args, &mut buf).unwrap();
            for (s, ptr) in args.iter().zip(pointers) {
                assert_eq!(unsafe { CStr::from_ptr(ptr) }.to_bytes(), s.as_bytes());
            }
            assert!(pointers[args.len()].is_null());
        }
        assert!(short_command(&[], &mut buf).is_none());
        assert!(short_command(&["a\0b"], &mut buf).is_none());
        assert!(short_command(&[""; 9], &mut buf).is_none());
        assert!(short_command(&[&"a".repeat(128)], &mut buf).is_none());
    }

    #[test]
    fn transient_scale_loss_does_not_reset_the_monitor() {
        let mut c = Controls::default();
        for scale in [1., 2., 1.25, 1.75, 1.] {
            c.update(c"display-hidpi-scale", Some(scale));
            for missing in [None, Some(0.), Some(f64::NAN), Some(f64::INFINITY)] {
                c.update(c"display-hidpi-scale", missing);
                assert_eq!(c.display_scale, scale);
            }
        }
    }

    #[test]
    fn arrow_binding_preserves_taps_repeat_and_logical_release() {
        let f = c"zplayer-forward";
        assert!(
            matches!(binding(f, b"d--"), Event::Action(key, KeyState::Down) if key == "forward")
        );
        assert!(
            matches!(binding(f, b"p--"), Event::Action(key, KeyState::Press) if key == "forward")
        );
        assert!(matches!(
            binding(c"zplayer-back", b"r--"),
            Event::Action(key, KeyState::Repeat) if key == "back"
        ));
        assert!(matches!(binding(f, b"u--"), Event::ArrowUp));
        assert!(matches!(binding(f, b"r-c"), Event::ArrowUp));
        assert!(matches!(binding(c"unrelated", b"u--"), Event::Other));
        assert!(matches!(binding(f, b""), Event::Other));
    }

    #[test]
    fn menu_tracks_filter_kind_and_disambiguate_audio_languages() {
        let text = |s: &CStr| Node {
            format: STRING,
            value: Value { string: s.as_ptr() },
        };
        let keys = [c"type", c"id", c"codec", c"lang", c"title"].map(CStr::as_ptr);
        let mut values = [
            text(c"audio"),
            Node {
                format: INT,
                value: Value { int64: 3 },
            },
            text(c"aac"),
            text(c"zh"),
            text(c"中文"),
        ];
        let read = |values: &[Node]| {
            let list = NodeList {
                count: values.len() as c_int,
                keys: keys.as_ptr(),
                values: values.as_ptr(),
            };
            let track = Node {
                format: MAP,
                value: Value { list: &list },
            };
            assert_eq!(track.embedded_id(), (values.len() > 1).then_some((0, 3)));
            assert_eq!(track.track_label(b"sub", None), None);
            assert_eq!(track.track_label(b"audio", Some(2)), None);
            track.track_label(b"audio", Some(3))
        };
        assert_eq!(read(&values), Some((3, "zh · 中文".into())));
        values[4] = text(c"");
        assert_eq!(read(&values), Some((3, "aac · zh".into())));
        assert_eq!(read(&values[..3]), Some((3, "aac".into())));
        assert_eq!(read(&values[..1]), None);
    }

    #[test]
    fn minimize_is_event_driven_and_does_not_pause_media() {
        let mut c = Controls::default();
        c.update(c"window-minimized", Some(1.));
        assert!(c.minimized && !c.paused);
        c.update(c"window-minimized", Some(0.));
        assert!(!c.minimized);
        c.update(c"window-minimized", None);
        assert!(!c.minimized);
    }
    #[test]
    fn viewport_never_combines_dimensions_from_different_events() {
        let keys = [c"h", c"mt", c"w"].map(CStr::as_ptr);
        let sizes = [2160, 40, 3840].map(|int64| Node {
            format: INT,
            value: Value { int64 },
        });
        for (count, expected) in [(3, (3840., 2160.)), (2, (0., 0.))] {
            let list = NodeList {
                count,
                keys: keys.as_ptr(),
                values: sizes.as_ptr(),
            };
            let node = Node {
                format: MAP,
                value: Value { list: &list },
            };
            assert_eq!(node.viewport(), expected);
        }
    }

    #[test]
    fn cached_controls_handle_unavailable_and_mismatched_properties() {
        let mut state = Controls::default();
        let mut v = 1.5_f64;
        for (format, data, expected) in [
            (DOUBLE, ptr::addr_of_mut!(v).cast(), 1.5),
            (FLAG, ptr::addr_of_mut!(v).cast(), 1.),
            (0, ptr::null_mut(), 1.),
        ] {
            let mut property = Property {
                name: c"speed".as_ptr(),
                format,
                data,
            };
            let event = RawEvent {
                id: 22,
                error: 0,
                userdata: WATCHED
                    .iter()
                    .position(|(name, _)| *name == c"speed")
                    .unwrap() as u64,
                data: ptr::addr_of_mut!(property).cast(),
            };
            unsafe { state.receive(&event) };
            assert_eq!(state.speed, expected);
        }
        assert!(WATCHED.iter().all(|(key, _)| *key != c"time-pos"));
    }
}
