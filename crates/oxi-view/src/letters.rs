//! How large the user has the device's letters.

/// How large the user has the letters. That is no one number: since Android 14 a phone that has small letters
/// twice as large has large ones, which can be read already, only a little larger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Letters([f32; SIZES.len()]);

/// The sizes a system is asked about; between them it goes straight. Android keeps its own answers at these.
const SIZES: [f32; 9] = [8.0, 10.0, 12.0, 14.0, 18.0, 20.0, 24.0, 30.0, 100.0];

impl Letters {
    /// As they are drawn.
    pub const DRAWN: Letters = Letters(SIZES);

    /// As the system has them: `system` says how large it has letters of a size, both in logical
    /// pixels.
    pub fn of(system: impl FnMut(f32) -> f32) -> Letters {
        Letters(SIZES.map(system))
    }

    /// Whether what one reads is a third larger than it is drawn, or more: there is less room then, and a
    /// drawing beside a word that says the same may go.
    pub fn large(&self) -> bool {
        self.size(16.0) * 3.0 >= 16.0 * 4.0
    }

    /// How large letters are that are drawn `size` high, both in logical pixels.
    pub fn size(&self, size: f32) -> f32 {
        let above = SIZES.partition_point(|s| *s < size);
        let (Some(&s1), Some(&l1)) = (SIZES.get(above), self.0.get(above)) else {
            // Larger than all: as the largest.
            return size * self.0[SIZES.len() - 1] / SIZES[SIZES.len() - 1];
        };
        let (s0, l0) = match above {
            0 => (0.0, 0.0),
            _ => (SIZES[above - 1], self.0[above - 1]),
        };
        l0 + (l1 - l0) * (size - s0) / (s1 - s0)
    }
}

#[cfg(test)]
mod tests {
    use super::Letters;

    #[test]
    fn large_letters() {
        for (by, large) in [
            (0.85, false),
            (1.0, false),
            (1.3, false),
            (1.5, true),
            (2.0, true),
        ] {
            assert_eq!(Letters::of(|size| size * by).large(), large, "{by}");
        }
    }

    #[test]
    fn letters_are_the_systems() {
        // One factor, as Android had it for all and has it for smaller letters.
        for by in [0.85, 1.0, 1.3] {
            let letters = Letters::of(|size| size * by);
            for size in [5.0, 8.0, 13.0, 15.0, 42.0, 64.0, 100.0, 130.0] {
                assert!((letters.size(size) - size * by).abs() < 1e-4, "{size}");
            }
        }
        // Small ones twice as large, large ones as they are.
        let letters = Letters::of(|size| {
            if size < 30.0 {
                size * 2.0
            } else {
                size.max(48.0)
            }
        });
        assert_eq!(letters.size(14.0), 28.0);
        assert_eq!(letters.size(16.0), 32.0, "half way from 14 to 18");
        assert_eq!(letters.size(100.0), 100.0);
        assert_eq!(letters.size(65.0), 74.0, "half way from 30 to 100");
        assert_eq!(Letters::DRAWN.size(42.0), 42.0);
    }
}
