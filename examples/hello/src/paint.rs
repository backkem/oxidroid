//! What is on the screen, as pixels: four bytes each, red first. Nothing here knows of Android.

const GROUND: u32 = 0xff_30_1e_14;
const LETTERS: u32 = 0xff_f0_f4_f8;
const SQUARE: u32 = 0xff_38_78_f0;

/// The word, a row of its letters a line.
const WORD: [&str; 7] = [
    "#   #  #####  #      #       ### ",
    "#   #  #      #      #      #   #",
    "#   #  #      #      #      #   #",
    "#####  ####   #      #      #   #",
    "#   #  #      #      #      #   #",
    "#   #  #      #      #      #   #",
    "#   #  #####  #####  #####   ### ",
];

/// Paints `width` pixels of each row, which begin every `stride` pixels, with a square around `finger`.
pub fn paint(pixels: &mut [u32], width: usize, stride: usize, finger: Option<(f64, f64)>) {
    let height = pixels.len() / stride.max(1);
    let dot = (width / (WORD[0].len() + 8)).max(1);
    let left = width.saturating_sub(dot * WORD[0].len()) / 2;
    let top = height.saturating_sub(dot * WORD.len()) / 2;
    let on_a_letter = |x: usize, y: usize| {
        let (Some(x), Some(y)) = (x.checked_sub(left), y.checked_sub(top)) else {
            return false;
        };
        let row = WORD.get(y / dot).map(|row| row.as_bytes());
        row.and_then(|row| row.get(x / dot)) == Some(&b'#')
    };
    let near = |at: f64, to: usize| (at - to as f64).abs() < 3.0 * dot as f64;
    let on_the_square = |x, y| finger.is_some_and(|(fx, fy)| near(fx, x) && near(fy, y));

    for (y, row) in pixels.chunks_mut(stride.max(1)).enumerate() {
        for (x, pixel) in row.iter_mut().take(width).enumerate() {
            *pixel = match (on_a_letter(x, y), on_the_square(x, y)) {
                (true, _) => LETTERS,
                (_, true) => SQUARE,
                _ => GROUND,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{GROUND, LETTERS, SQUARE, WORD, paint};

    #[test]
    fn the_word_the_square_and_nothing_beyond_the_width() {
        let (width, stride, height) = (WORD[0].len() + 8, 50, 20);
        let mut pixels = vec![0; stride * height];
        paint(&mut pixels, width, stride, Some((0.0, 0.0)));
        let count = |colour| pixels.iter().filter(|&&p| p == colour).count();
        let letters = WORD.concat().matches('#').count();
        assert_eq!((count(LETTERS), count(SQUARE)), (letters, 9));
        assert_eq!(count(GROUND), width * height - letters - 9);
        assert_eq!(count(0), (stride - width) * height);
    }

    #[test]
    fn a_window_too_small_for_it_is_painted_too() {
        paint(&mut [], 0, 0, None);
        paint(&mut [0; 6], 2, 3, Some((-5.0, f64::NAN)));
    }
}
