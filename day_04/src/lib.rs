pub mod part1;
pub mod part2;
pub fn fits(chars: &[u8], period: usize) -> bool {
    (0..period).all(|i| {
        let mut known_char = None;

        chars.iter().skip(i).step_by(period).all(|&c| {
            if c == b'?' {
                return true;
            }

            match known_char {
                None => {
                    known_char = Some(c);
                    true
                }
                Some(x) => x == c,
            }
        })
    })
}
