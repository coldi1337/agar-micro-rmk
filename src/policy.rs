// Hardware-independent policies, also tested with rustc --test.
pub const IDLE_SECONDS: u64 = 30 * 60;
pub const PROFILE_HOLD_MS: u64 = 3000;
pub const OFF_HOLD_MS: u64 = 1000;
pub const FRAME_MS: u64 = 320;
pub const ALL_COLUMNS: u16 = 0xc0c0;
pub const F_COLUMN: u16 = !(1 << 4);

// Klink: 820k above AIN3 and 2M below. Correct only against a measured reference.
const OFFSET_MV: i32 = 0;
pub fn millivolts(sample: i16) -> u16 {
    let n = sample.clamp(0, 4095) as i32;
    // 12 bit SAADC, 600 mV reference with gain 1/6. Round once.
    (((n * 3600 * 141 + 204800) / 409600) + OFFSET_MV).max(0) as u16
}

pub fn percentage(mv: u16) -> Option<u8> {
    // Don't report an open input as an empty battery. Use ZMK's voltage range.
    if !(2500..=4400).contains(&mv) {
        return None;
    }
    Some(((mv.saturating_sub(3450) * 2 + 7) / 15).min(100) as u8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wake {
    Any,
    F,
}

pub fn wake_mask(wake: Wake) -> (u16, u8) {
    match wake {
        Wake::Any => (ALL_COLUMNS, 0xf),
        Wake::F => (F_COLUMN, 0x2),
    }
}

const PROFILE_RGB: [u8; 3] = [3, 6, 5];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flashes {
    pub rgb: u8,
    pub count: u8,
}

impl Flashes {
    pub fn battery(percent: Option<u8>) -> Self {
        let (rgb, count) = match percent {
            Some(0..=25) => (1, 1),
            Some(26..=50) => (3, 2),
            Some(51..=75) => (6, 3),
            Some(76..=100) => (2, 4),
            _ => (7, 1),
        };
        Self { rgb, count }
    }

    pub fn profile(index: u8) -> Self {
        match PROFILE_RGB.get(index as usize) {
            Some(&rgb) => Self {
                rgb,
                count: index + 1,
            },
            None => Self { rgb: 7, count: 1 },
        }
    }

    // One dark frame before the first flash and after the last.
    pub fn frame(self, step: u64) -> Option<u8> {
        (step <= 2 * self.count as u64).then_some(if step % 2 == 1 { self.rgb } else { 0 })
    }
}

// RGB bits and number of 320 ms frames until the next visible change.
// Zero frames means wait solely for an event.
pub fn indicator(
    profile: u8,
    connected: bool,
    bonded: bool,
    step: u64,
    low: bool,
    caps: bool,
) -> (u8, u64) {
    let color = PROFILE_RGB.get(profile as usize).copied().unwrap_or(0);
    if connected && step < 12 {
        match step % 4 {
            0 => (0, 1),
            i => (color, 4 - i),
        }
    } else if !connected && step < 60 {
        (
            match step % 4 {
                1 => color,
                3 if bonded => 4,
                3 => 1,
                _ => 0,
            },
            1,
        )
    } else if low {
        ((step % 2) as u8, 1)
    } else {
        (if caps { 5 } else { 0 }, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn divider_and_limits() {
        assert_eq!(millivolts(-1), 0);
        assert!(millivolts(3389).abs_diff(4200) <= 1);
        assert_eq!(percentage(0), None);
        assert_eq!(percentage(4500), None);
        assert_eq!(percentage(3200), Some(0));
        assert_eq!(percentage(3525), Some(10));
        assert_eq!(percentage(3825), Some(50));
        assert_eq!(percentage(4200), Some(100));
        assert!((2500..4400).all(|v| percentage(v) <= percentage(v + 1)));
    }
    #[test]
    fn stable_led_has_no_timer() {
        for p in 0..3 {
            assert_eq!(indicator(p, true, true, 12, false, false), (0, 0));
            assert_eq!(indicator(p, false, true, 60, false, true), (5, 0));
            assert_eq!(indicator(p, false, false, 61, true, true), (1, 1));
            assert_eq!(
                indicator(p, true, true, 1, false, false),
                ([3, 6, 5][p as usize], 3)
            );
            assert_eq!(indicator(p, false, false, 3, false, false), (1, 1));
            assert_eq!(indicator(p, false, true, 3, false, false), (4, 1));
        }
    }
    #[test]
    fn battery_readout() {
        for pct in 0..=100u8 {
            let f = Flashes::battery(Some(pct));
            let i = (pct.saturating_sub(1) / 25) as usize;
            assert_eq!(f.rgb, [1, 3, 6, 2][i]);
            assert_eq!(f.count as usize, i + 1);
        }
        assert_eq!(Flashes::battery(None), Flashes { rgb: 7, count: 1 });
    }
    #[test]
    fn profile_readout() {
        for i in 0..3 {
            let f = Flashes::profile(i);
            assert_eq!(f.rgb, [3, 6, 5][i as usize]);
            assert_eq!(f.count, i + 1);
        }
    }
    #[test]
    fn finite_flash_sequences() {
        for count in 1..=4 {
            let f = Flashes { rgb: 3, count };
            let frames: Vec<_> = (0..20).map_while(|i| f.frame(i)).collect();
            assert_eq!(frames.len(), count as usize * 2 + 1);
            assert_eq!(frames.iter().filter(|&&c| c == 3).count(), count as usize);
            assert!(frames.windows(2).all(|a| a[0] != a[1]));
            assert_eq!(frames[0], 0);
            assert_eq!(frames.last(), Some(&0));
            assert_eq!(f.frame(u64::MAX), None);
        }
    }
    #[test]
    fn wake_sources() {
        assert_eq!(wake_mask(Wake::F), (!16, 2));
        let cols = [0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 13]
            .into_iter()
            .fold(0u16, |m, i| m | (1 << i));
        assert_eq!(wake_mask(Wake::Any), (!cols, 15));
    }
}
