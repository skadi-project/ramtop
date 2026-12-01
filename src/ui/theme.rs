//! Color palette, gradient interpolation and formatting helpers (PROMT.md §3).
//!
//! All palette entries are RGB triples; `color()` converts them according to
//! the active terminal color mode (truecolor / 256-color indexed /
//! monochrome).

use std::env;
use std::sync::OnceLock;

use ratatui::style::{Color, Style};

/// Terminal color capability.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorMode {
    /// 24-bit color: `COLORTERM` contains `truecolor` or `24bit`.
    Truecolor,
    /// 256-color palette with nearest-color mapping.
    Indexed,
    /// No colors: terminal defaults.
    Monochrome,
}

static MODE: OnceLock<ColorMode> = OnceLock::new();

/// Explicitly sets the color mode (called once from `main`; `--no-color`
/// overrides detection).
pub fn init(mode: ColorMode) {
    let _ = MODE.set(mode);
}

/// The active color mode; falls back to detection when `init` was not called.
pub fn mode() -> ColorMode {
    *MODE.get_or_init(detect_color_mode)
}

/// Detects the terminal color capability from `COLORTERM`.
pub fn detect_color_mode() -> ColorMode {
    match env::var("COLORTERM") {
        Ok(value) if value.contains("truecolor") || value.contains("24bit") => ColorMode::Truecolor,
        _ => ColorMode::Indexed,
    }
}

// Palette (PROMT.md §3), stored as RGB triples.
pub const BG: (u8, u8, u8) = (0x00, 0x00, 0x00);
pub const BORDER: (u8, u8, u8) = (0x4a, 0x4f, 0x6a);
/// Focused panel border: the spec asks for a slightly lighter border; this
/// is the same hue, lightened.
pub const BORDER_FOCUSED: (u8, u8, u8) = (0x8b, 0x91, 0xb4);
pub const TEXT: (u8, u8, u8) = (0xd0, 0xd0, 0xd0);
pub const LABEL: (u8, u8, u8) = (0xa0, 0xa0, 0xa8);
pub const HOTKEY: (u8, u8, u8) = (0xe0, 0x40, 0x40);
pub const USED: (u8, u8, u8) = (0xe0, 0x60, 0x7e);
pub const AVAILABLE: (u8, u8, u8) = (0xe0, 0xa0, 0x40);
pub const CACHED: (u8, u8, u8) = (0x4f, 0xc3, 0xf7);
pub const FREE: (u8, u8, u8) = (0x8a, 0x5c, 0xf0); // also used for Swap
pub const BUFFERS: (u8, u8, u8) = (0x6f, 0xd3, 0xa0);
pub const BAR_EMPTY: (u8, u8, u8) = (0x2a, 0x2a, 0x30);
pub const MUTED: (u8, u8, u8) = (0x6a, 0x6a, 0x72); // root / system processes
pub const SELECT_BG: (u8, u8, u8) = (0x2a, 0x2f, 0x4a);

// Gradient anchor colors: 0–40% green, 40–70% yellow, 70–100% red.
pub const GRAD_LOW: (u8, u8, u8) = (0x7f, 0xd3, 0x7f);
pub const GRAD_MID: (u8, u8, u8) = (0xd8, 0xc8, 0x5a);
pub const GRAD_HIGH: (u8, u8, u8) = (0xe0, 0x50, 0x50);
const PCT_MID: f32 = 40.0;
const PCT_HIGH: f32 = 70.0;

#[cfg(feature = "config")]
static OVERRIDES: OnceLock<std::collections::HashMap<&'static str, (u8, u8, u8)>> = OnceLock::new();

#[cfg(feature = "config")]
const PALETTE: &[(&str, (u8, u8, u8))] = &[
    ("bg", BG), ("border", BORDER), ("border_focused", BORDER_FOCUSED),
    ("text", TEXT), ("label", LABEL), ("hotkey", HOTKEY), ("used", USED),
    ("available", AVAILABLE), ("cached", CACHED), ("free", FREE),
    ("buffers", BUFFERS), ("bar_empty", BAR_EMPTY), ("muted", MUTED),
    ("select_bg", SELECT_BG), ("grad_low", GRAD_LOW), ("grad_mid", GRAD_MID), ("grad_high", GRAD_HIGH),
];

#[cfg(feature = "config")]
fn parse_config(content: &str) -> anyhow::Result<std::collections::HashMap<&'static str, (u8, u8, u8)>> {
    use anyhow::Context;
    let input: std::collections::HashMap<String, String> = toml::from_str(content).context("invalid theme TOML")?;
    let mut result = std::collections::HashMap::new();
    for (name, value) in input {
        let &(key, _) = PALETTE.iter().find(|(key, _)| *key == name).with_context(|| format!("unknown theme color: {name}"))?;
        anyhow::ensure!(value.len() == 7 && value.starts_with('#') && value.is_ascii(), "invalid color for {name}: expected #RRGGBB");
        let rgb = u32::from_str_radix(&value[1..], 16).with_context(|| format!("invalid color for {name}: expected #RRGGBB"))?;
        result.insert(key, ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8));
    }
    Ok(result)
}

#[cfg(feature = "config")]
pub fn load_config() -> anyhow::Result<()> {
    use anyhow::Context;
    let Some(home) = std::env::var_os("HOME") else { return Ok(()); };
    let path = std::path::PathBuf::from(home).join(".config/ramtop/theme.toml");
    let content = match std::fs::read_to_string(&path) {
        Ok(content) => content,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
    };
    let config = parse_config(&content).with_context(|| format!("invalid theme {}", path.display()))?;
    let _ = OVERRIDES.set(config);
    Ok(())
}

#[cfg(not(feature = "config"))]
pub fn load_config() -> anyhow::Result<()> { Ok(()) }

fn resolve(rgb: (u8, u8, u8)) -> (u8, u8, u8) {
    #[cfg(feature = "config")]
    if let Some(overrides) = OVERRIDES.get() {
        if let Some((name, _)) = PALETTE.iter().find(|(_, value)| *value == rgb) {
            if let Some(value) = overrides.get(name) { return *value; }
        }
    }
    rgb
}

/// Converts a palette RGB triple into the `Color` for the active mode.
pub fn color(rgb: (u8, u8, u8)) -> Color {
    color_raw(resolve(rgb))
}

fn color_raw(rgb: (u8, u8, u8)) -> Color {
    match mode() {
        ColorMode::Truecolor => Color::Rgb(rgb.0, rgb.1, rgb.2),
        ColorMode::Indexed => Color::Indexed(nearest_indexed(rgb)),
        ColorMode::Monochrome => Color::Reset,
    }
}

/// Style of the root area: explicit black background in color modes,
/// terminal defaults in monochrome.
pub fn root_style() -> Style {
    match mode() {
        ColorMode::Monochrome => Style::new(),
        _ => Style::new().bg(color(BG)),
    }
}

/// Gradient color for a percentage: linear interpolation between the anchor
/// colors (not steps). Above 70% the color stays at the last anchor.
pub fn gradient(pct: f32) -> Color {
    color_raw(gradient_with_anchors(pct, resolve(GRAD_LOW), resolve(GRAD_MID), resolve(GRAD_HIGH)))
}

/// Pure RGB interpolation behind [`gradient`]; the testable core.
#[cfg(test)]
fn gradient_rgb(pct: f32) -> (u8, u8, u8) {
    gradient_with_anchors(pct, GRAD_LOW, GRAD_MID, GRAD_HIGH)
}

fn gradient_with_anchors(pct: f32, low: (u8,u8,u8), mid: (u8,u8,u8), high: (u8,u8,u8)) -> (u8,u8,u8) {
    let pct = pct.clamp(0.0, 100.0);
    if pct <= PCT_MID {
        lerp_rgb(low, mid, pct / PCT_MID)
    } else if pct <= PCT_HIGH {
        lerp_rgb(mid, high, (pct - PCT_MID) / (PCT_HIGH - PCT_MID))
    } else {
        high
    }
}

fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    fn ch(x: u8, y: u8, t: f32) -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8
    }
    (ch(a.0, b.0, t), ch(a.1, b.1, t), ch(a.2, b.2, t))
}

/// Nearest color of the 256-color palette (xterm): 6×6×6 cube (16–231) plus
/// the grayscale ramp (232–255), compared by squared RGB distance.
fn nearest_indexed(rgb: (u8, u8, u8)) -> u8 {
    let (r, g, b) = (i32::from(rgb.0), i32::from(rgb.1), i32::from(rgb.2));
    let mut best: u8 = 16;
    let mut best_dist = i32::MAX;

    for ri in 0..6_i32 {
        for gi in 0..6_i32 {
            for bi in 0..6_i32 {
                let dist = sq_dist(r, g, b, cube_level(ri), cube_level(gi), cube_level(bi));
                if dist < best_dist {
                    best_dist = dist;
                    best = (16 + 36 * ri + 6 * gi + bi) as u8;
                }
            }
        }
    }
    for i in 0..24_i32 {
        let v = 8 + 10 * i;
        let dist = sq_dist(r, g, b, v, v, v);
        if dist < best_dist {
            best_dist = dist;
            best = (232 + i) as u8;
        }
    }
    best
}

fn cube_level(i: i32) -> i32 {
    if i == 0 { 0 } else { 55 + 40 * i }
}

fn sq_dist(r: i32, g: i32, b: i32, cr: i32, cg: i32, cb: i32) -> i32 {
    (r - cr) * (r - cr) + (g - cg) * (g - cg) + (b - cb) * (b - cb)
}

/// Compact size for the table `MemB` column: `54G`, `799M`, `6.0M`; below a
/// mebibyte the same pattern is used for KiB (`799K`, `6.0K`).
/// Input is KiB (the unit of `/proc/meminfo`).
pub fn format_compact(kib: u64) -> String {
    const MIB: f64 = 1024.0;
    const GIB: f64 = 1024.0 * 1024.0;
    let v = kib as f64;
    if v >= GIB {
        format!("{}G", (v / GIB) as u64)
    } else if v >= 100.0 * MIB {
        format!("{}M", (v / MIB) as u64)
    } else if v >= MIB {
        format!("{:.1}M", v / MIB)
    } else if kib >= 100 {
        format!("{kib}K")
    } else {
        format!("{v:.1}K")
    }
}

/// Size with one decimal for the usage panel: `14.6 GiB`, `512.0 MiB`.
/// Input is KiB.
pub fn format_size(kib: u64) -> String {
    if kib >= 1024 * 1024 {
        format!("{:.1} GiB", kib as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.1} MiB", kib as f64 / 1024.0)
    }
}

/// `HH:MM:SS`; hours are not wrapped (uptime may exceed 99 hours).
pub fn format_clock(total_seconds: u64) -> String {
    let h = total_seconds / 3600;
    let m = (total_seconds % 3600) / 60;
    let s = total_seconds % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    // Color mode tests run in one process; every test sets the same mode,
    // so the shared OnceLock stays consistent.
    fn use_truecolor() {
        init(ColorMode::Truecolor);
    }

    #[cfg(feature = "config")]
    #[test]
    fn config_validates_names_and_colors() {
        let c = parse_config("border = '#123456'\ngrad_low = '#abcdef'").unwrap();
        assert_eq!(c["border"], (18, 52, 86));
        assert!(parse_config("border = '#xyzxyz'").is_err());
        assert!(parse_config("bogus = '#123456'").is_err());
        assert!(parse_config("border = '#123'").is_err());
    }

    #[test]
    fn gradient_interpolates_linearly() {
        // Anchor colors hit exactly.
        assert_eq!(gradient_rgb(0.0), GRAD_LOW);
        assert_eq!(gradient_rgb(40.0), GRAD_MID);
        assert_eq!(gradient_rgb(70.0), GRAD_HIGH);
        // Out of range is clamped.
        assert_eq!(gradient_rgb(100.0), GRAD_HIGH);
        assert_eq!(gradient_rgb(-1.0), GRAD_LOW);
        // Midpoint of the 0–40 segment: (0x7f+0xd8)/2 → 172, (0xd3+0xc8)/2 → 206, (0x7f+0x5a)/2 → 109.
        assert_eq!(gradient_rgb(20.0), (172, 206, 109));
    }

    #[test]
    fn gradient_truecolor_returns_rgb() {
        use_truecolor();
        // 50% is a third of the way from GRAD_MID to GRAD_HIGH.
        assert_eq!(gradient(50.0), Color::Rgb(219, 160, 87));
    }

    #[test]
    fn nearest_indexed_picks_exact_palette_colors() {
        assert_eq!(nearest_indexed((0, 0, 0)), 16);
        assert_eq!(nearest_indexed((255, 255, 255)), 231);
        assert_eq!(nearest_indexed((128, 128, 128)), 244); // grayscale ramp
        assert_eq!(nearest_indexed((95, 135, 175)), 67); // cube (1, 2, 3)
    }

    #[test]
    fn color_truecolor_keeps_rgb() {
        use_truecolor();
        assert_eq!(color(BG), Color::Rgb(0, 0, 0));
        assert_eq!(color(HOTKEY), Color::Rgb(0xe0, 0x40, 0x40));
    }

    #[test]
    fn format_compact_uses_btop_style() {
        assert_eq!(format_compact(54 * 1024 * 1024), "54G");
        assert_eq!(format_compact(1024 * 1024), "1G");
        assert_eq!(format_compact(799 * 1024), "799M");
        assert_eq!(format_compact(6 * 1024), "6.0M");
        assert_eq!(format_compact(799), "799K");
        assert_eq!(format_compact(6), "6.0K");
    }

    #[test]
    fn format_size_uses_one_decimal() {
        let kib_14_6_gib = (14.6 * 1024.0 * 1024.0) as u64;
        assert_eq!(format_size(kib_14_6_gib), "14.6 GiB");
        assert_eq!(format_size(512 * 1024), "512.0 MiB");
    }

    #[test]
    fn format_clock_pads_and_keeps_hours() {
        assert_eq!(format_clock(0), "00:00:00");
        assert_eq!(format_clock(3937), "01:05:37");
        assert_eq!(format_clock(360_061), "100:01:01");
    }
}
