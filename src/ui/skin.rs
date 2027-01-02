//! Local, declarative color overrides. No executable content or polling.
use crate::settings;
use std::{
    fs,
    io::{self, Read, Write},
    process::Command,
};

const TEMPLATE: &str = include_str!("../../assets/skin.ini");
const LIMIT: u64 = 16 * 1024;

// One mapping between the INI names and the painter's typed color slots.
macro_rules! colors {
    ($($slot:ident: $field:ident),+ $(,)?) => {
        #[derive(Clone, Copy)]
        pub(super) enum Paint { Fixed(u32), $($slot),+ }

        #[derive(Default, PartialEq, Debug)]
        struct Palette { $($field: u32),+ }
        impl Palette {
            fn set(&mut self, key:&str, rgb:u32) {
                match key {
                    $(stringify!($field) => self.$field=rgb,)+
                    _ => {}
                }
            }
            fn rgb(&self, color:Paint) -> u32 {
                match color {
                    Paint::Fixed(rgb) => rgb,
                    $(Paint::$slot => self.$field,)+
                }
            }
        }
    }
}
colors! {
    Canvas:background, Tint:tint, Surface:surface, Edge:border, Hover:hover,
    Selected:selected, Text:text, Muted:muted, Accent:accent, OnAccent:on_accent,
    Folder:folder,
    Track:track, Purple:purple, Green:green, Warning:warning,
}

#[derive(Default, PartialEq, Debug)]
pub(super) struct Skin {
    light: Palette,
    dark: Palette,
}
impl Skin {
    pub(super) fn builtin() -> Self {
        let mut skin = Self::default();
        skin.apply(TEMPLATE);
        skin
    }
    pub(super) fn load() -> io::Result<Self> {
        let mut skin = Self::builtin();
        let path = settings::directory()?.join("skin.ini");
        match fs::symlink_metadata(&path) {
            Ok(meta) if !meta.is_file() || meta.len() > LIMIT => {
                return Err(io::ErrorKind::InvalidData.into());
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(skin),
            Err(e) => return Err(e),
            _ => (),
        }
        let file = fs::File::open(path)?;
        let mut data = String::new();
        file.take(LIMIT + 1).read_to_string(&mut data)?;
        if data.len() as u64 > LIMIT {
            return Err(io::ErrorKind::InvalidData.into());
        }
        skin.apply(&data);
        Ok(skin)
    }
    fn apply(&mut self, data: &str) {
        let mut target = None;
        for line in data.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.starts_with('[') {
                target = match line {
                    "[light]" => Some(&mut self.light),
                    "[dark]" => Some(&mut self.dark),
                    _ => None,
                };
                continue;
            }
            let Some((key, raw)) = line.split_once('=') else {
                continue;
            };
            let Some(hex) = raw.trim().strip_prefix('#') else {
                continue;
            };
            if hex.len() != 6 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
                continue;
            }
            if let (Some(palette), Ok(rgb)) = (target.as_deref_mut(), u32::from_str_radix(hex, 16))
            {
                // Preview 2 used a vertical gradient. Keep its darker stop as
                // the outline for existing skins, unless a new key overrides it.
                let key = match key.trim() {
                    "folder_bottom" => "folder",
                    key => key,
                };
                palette.set(key, rgb);
            }
        }
    }
    pub(super) fn rgb(&self, light: bool, color: Paint) -> u32 {
        if light { &self.light } else { &self.dark }.rgb(color)
    }
}

// Open the directory rather than handing a user-supplied file to the shell.
pub(super) fn open_folder() -> io::Result<()> {
    let root = settings::directory()?;
    fs::create_dir_all(&root)?;
    match fs::File::create_new(root.join("skin.ini")) {
        Ok(mut file) => file.write_all(TEMPLATE.as_bytes())?,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e),
    }
    reveal(root)
}
pub(crate) fn reveal(root: std::path::PathBuf) -> io::Result<()> {
    #[cfg(windows)]
    let viewer =
        std::path::PathBuf::from(std::env::var_os("WINDIR").ok_or(io::ErrorKind::NotFound)?)
            .join("explorer.exe");
    #[cfg(target_os = "macos")]
    let viewer = "/usr/bin/open";
    #[cfg(not(any(windows, target_os = "macos")))]
    let viewer = "xdg-open";
    let mut child = Command::new(viewer).arg(root).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_skin_is_scoped_and_cannot_inject_ass() {
        let mut skin = Skin::builtin();
        let mut expected = Skin::builtin();
        expected.dark.accent = 0x649aff;
        expected.light.surface = 0x123456;
        skin.apply("\u{feff}[dark]\r\naccent = #649AFF\ntext=#+12345\nmuted=#12345\naccent=#123456{\\p1}\n[other]\ntext=#011111\n[light]\nsurface=#123456\nunknown=#FFFFFF");
        assert_eq!(skin, expected);
    }
    #[test]
    fn flat_folder_preserves_previous_skin_colors() {
        let mut skin = Skin::builtin();
        skin.apply("[light]\nfolder_top=#31dab4\nfolder_bottom=#047866");
        assert_eq!(skin.light.folder, 0x047866);
        skin.apply("[light]\nfolder=#4321ab");
        assert_eq!(skin.light.folder, 0x4321ab);
        assert_eq!(skin.dark.folder, skin.dark.accent);
    }

    #[test]
    fn template_defines_two_distinct_palettes() {
        let skin = Skin::builtin();
        assert_eq!(skin.light.accent, 0x125dcc);
        assert_eq!(skin.dark.accent, 0x65c5ff);
        assert_ne!(skin.dark.text, skin.dark.surface);
        assert_ne!(skin.light.text, skin.light.surface);
    }
}
