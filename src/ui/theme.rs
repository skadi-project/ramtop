//! Color palette, gradient interpolation and formatting helpers (PROMT.md §3).
//!
//! All palette entries are RGB triples; `color()` converts them according to
//! the active terminal color mode (truecolor / 256-color indexed /
//! monochrome).
//!
//! `#![allow(dead_code)]` is temporary: the gradient, size formatting and
//! part of the palette are consumed by the panels stage.

#![allow(dead_code)]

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
    /// No colors (`--no-color`, wired in the CLI stage): terminal defaults.
    Monochrome,
}

static MODE: OnceLock<ColorMode> = OnceLock::new();

/// Explicitly sets the color mode (called once from `main`; `--no-color`
/// overrides come later).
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

/// Converts a palette RGB triple into the `Color` for the active mode.
pub fn color(rgb: (u8, u8, u8)) -> Color {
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
    color(gradient_rgb(pct))
}

/// Pure RGB interpolation behind [`gradient`]; the testable core.
fn gradient_rgb(pct: f32) -> (u8, u8, u8) {
    let pct = pct.clamp(0.0, 100.0);
    if pct <= PCT_MID {
        lerp_rgb(GRAD_LOW, GRAD_MID, pct / PCT_MID)
    } else if pct <= PCT_HIGH {
        lerp_rgb(GRAD_MID, GRAD_HIGH, (pct - PCT_MID) / (PCT_HIGH - PCT_MID))
    } else {
        GRAD_HIGH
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
