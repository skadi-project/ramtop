//! Braille cell ramp and mini sparklines (PROMT.md §8).
//!
//! A braille cell is a 2×4 dot grid. Filling it progressively from the
//! bottom row upward yields the classic ramp `⠀ ⡀ ⣀ ⣄ ⣤ ⣦ ⣶ ⣷ ⣿`
//! (8 levels); filling from the top downward mirrors it for graphs that
//! hang from a line (the swap part of the mem panel).

use std::collections::VecDeque;

/// Dot bits in fill order, bottom row first (row 3 is the visual bottom).
const UP: [u8; 8] = [0x40, 0x80, 0x04, 0x20, 0x02, 0x10, 0x01, 0x08];
/// Dot bits in fill order, top row first.
const DOWN: [u8; 8] = [0x01, 0x08, 0x02, 0x10, 0x04, 0x20, 0x40, 0x80];

/// Braille character with the given dot bits (`0x2800 + bits`).
pub(crate) fn braille(bits: u8) -> char {
    char::from_u32(0x2800 + u32::from(bits)).unwrap_or('⠀')
}

/// Bit pattern of a cell filled by `frac` (0.0–1.0) of its 8 dots.
/// `upward` fills from the bottom row, otherwise from the top row.
pub(crate) fn ramp_bits(frac: f32, upward: bool) -> u8 {
    let dots = (frac.clamp(0.0, 1.0) * 8.0).round() as usize;
    let order = if upward { UP } else { DOWN };
    order[..dots.min(8)].iter().fold(0u8, |acc, bit| acc | bit)
}

/// Mini sparkline of RSS history (last `width` samples, oldest on the left,
/// blank padding on the left when there is not enough history yet).
/// Values are scaled against the maximum of the shown window.
pub fn spark(samples: &VecDeque<u64>, width: usize) -> String {
    let max = samples.iter().copied().max().unwrap_or(1).max(1);
    let skip = samples.len().saturating_sub(width);
    let taken: Vec<u64> = samples.iter().skip(skip).copied().collect();

    let mut out = String::new();
    for _ in 0..width - taken.len() {
        out.push(' ');
    }
    for value in taken {
        out.push(braille(ramp_bits(value as f32 / max as f32, true)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramp_goes_through_the_classic_characters() {
        let expected = ['⠀', '⡀', '⣀', '⣄', '⣤', '⣦', '⣶', '⣷', '⣿'];
        for (level, ch) in expected.iter().enumerate() {
            assert_eq!(braille(ramp_bits(level as f32 / 8.0, true)), *ch);
        }
    }

    #[test]
    fn downward_ramp_fills_from_the_top() {
        // A quarter-filled hanging cell shows dots on the top row.
        assert_eq!(braille(ramp_bits(0.25, false)), '⠉');
        assert_eq!(braille(ramp_bits(1.0, false)), '⣿');
        assert_eq!(braille(ramp_bits(0.0, false)), '⠀');
    }

    #[test]
    fn ramp_clamps_out_of_range_frac() {
        assert_eq!(ramp_bits(2.0, true), 0xFF);
        assert_eq!(ramp_bits(-1.0, true), 0x00);
    }

    #[test]
    fn spark_pads_on_the_left() {
        let mut samples = VecDeque::new();
        samples.push_back(5);
        assert_eq!(spark(&samples, 4), "   ⣿"); // single sample → max → full
    }

    #[test]
    fn spark_uses_last_samples_and_scales_to_max() {
        let mut samples = VecDeque::new();
        for v in [10, 20, 30, 40] {
            samples.push_back(v);
        }
        // Window of 3: samples 20/30/40, max 40 → levels 4, 6, 8.
        assert_eq!(spark(&samples, 3), "⣤⣶⣿");
        assert_eq!(spark(&samples, 10).chars().count(), 10);
    }

    #[test]
    fn spark_empty_history_is_blank() {
        assert_eq!(spark(&VecDeque::new(), 4), "    ");
    }
}
