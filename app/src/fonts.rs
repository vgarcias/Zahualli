//! Uses the system's own UI fonts when they're there (regular, bold, italic, monospace) so the
//! app and its page preview look native on Windows, macOS and Linux; falls back to egui's fonts.

use egui::{FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

const REGULAR: &[&str] = &[
    "C:/Windows/Fonts/segoeui.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/Library/Fonts/Arial.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
];
const BOLD: &[&str] = &[
    "C:/Windows/Fonts/segoeuib.ttf",
    "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
    "/Library/Fonts/Arial Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
];
const ITALIC: &[&str] = &[
    "C:/Windows/Fonts/segoeuii.ttf",
    "/System/Library/Fonts/Supplemental/Arial Italic.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Oblique.ttf",
    "/usr/share/fonts/TTF/DejaVuSans-Oblique.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Italic.ttf",
];
const MONO: &[&str] = &[
    "C:/Windows/Fonts/consola.ttf",
    "/System/Library/Fonts/Menlo.ttc",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
];
const SERIF: &[&str] = &[
    "C:/Windows/Fonts/georgia.ttf",
    "/System/Library/Fonts/Supplemental/Georgia.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
    "/usr/share/fonts/TTF/DejaVuSerif.ttf",
];

fn load(cands: &[&str]) -> Option<Vec<u8>> {
    cands.iter().find_map(|p| std::fs::read(p).ok())
}

pub fn install(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let base_prop = defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let base_mono = defs.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();

    if let Some(d) = load(REGULAR) {
        defs.font_data.insert("sys-regular".into(), Arc::new(FontData::from_owned(d)));
        defs.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "sys-regular".into());
    }
    let mut add_family = |name: &str, key: &str, cands: &[&str], fallback: &Vec<String>| {
        let mut fam = vec![];
        if let Some(d) = load(cands) {
            defs.font_data.insert(key.into(), Arc::new(FontData::from_owned(d)));
            fam.push(key.to_string());
        }
        fam.extend(fallback.iter().cloned());
        defs.families.insert(FontFamily::Name(name.into()), fam);
    };
    let prop_now = {
        let mut v = base_prop.clone();
        if REGULAR.iter().any(|p| std::path::Path::new(p).exists()) {
            v.insert(0, "sys-regular".into());
        }
        v
    };
    add_family("bold", "sys-bold", BOLD, &prop_now);
    add_family("italic", "sys-italic", ITALIC, &prop_now);
    add_family("serif", "sys-serif", SERIF, &prop_now);
    if let Some(d) = load(MONO) {
        defs.font_data.insert("sys-mono".into(), Arc::new(FontData::from_owned(d)));
        defs.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "sys-mono".into());
    }
    let _ = base_mono;
    ctx.set_fonts(defs);
}

pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}
pub fn italic() -> FontFamily {
    FontFamily::Name("italic".into())
}
pub fn serif() -> FontFamily {
    FontFamily::Name("serif".into())
}
