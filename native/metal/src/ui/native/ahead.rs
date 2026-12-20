//! Letters typed at a control which offers a list choose its next entry that
//! begins with them, as Chromium does it.

/// Milliseconds after which the letters begin anew.
const PAUSE: f64 = 1000.;

#[derive(Clone, Debug)]
pub struct Ahead {
    typed: String,
    /// The same letter again goes on to the next entry with it.
    again: Option<char>,
    last: f64,
}
impl Default for Ahead {
    fn default() -> Self {
        Self { typed: String::new(), again: None, last: f64::NEG_INFINITY }
    }
}
impl Ahead {
    /// A space now belongs to the letters, and does not open the list.
    pub fn busy(&self, now: f64) -> bool {
        now - self.last <= PAUSE
    }
    /// The entry after one more letter, if there is any. `at` is the entry
    /// which is chosen now, and those which are `closed` are passed over.
    pub fn find(&mut self, letter: char, now: f64, names: &[String], closed: &[bool], at: usize) -> Option<usize> {
        if !self.busy(now) {
            self.typed.clear();
        }
        self.last = now;
        self.typed.push(letter);
        let (prefix, from) = if self.again == Some(letter) {
            (letter.to_string(), 1)
        } else if self.typed.chars().nth(1).is_none() {
            self.again = Some(letter);
            (letter.to_string(), 1)
        } else {
            self.again = None;
            (self.typed.clone(), 0)
        };
        let prefix = prefix.to_lowercase();
        (0..names.len()).map(|i| (at + from + i) % names.len()).find(|&i| {
            !closed.get(i).copied().unwrap_or(false) && names[i].trim_start().to_lowercase().starts_with(&prefix)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Ahead;

    /// What Chrome chose, see docs/metal-parity/port-game.md. A dot waits for
    /// 1.2 seconds, a comma for 0.8.
    #[test]
    fn letters_choose_as_in_chrome() {
        let names = ["1호선", "101 가역", "102 나역", "11 다역", "1 x역", "22 라역", "221 마역", "-역", "33 닫힘", "b one", "B two", "bb three", " c lead", "그 외"].map(String::from);
        let mut closed = [false; 14];
        closed[8] = true;
        #[rustfmt::skip]
        let cases: &[(usize, &str, &[usize])] = &[
            (0, "111111", &[1, 2, 3, 4, 0, 1]),
            (0, "102", &[1, 1, 2]),
            (0, "221", &[5, 6, 6]),
            (0, "222", &[5, 6, 5]),
            (0, "10.2", &[1, 1, 5]),
            (0, "10,2", &[1, 1, 2]),
            (0, "1 x", &[1, 4, 4]),
            (4, "1 ", &[0, 4]),
            (0, "3", &[0]),
            (0, "bbbb", &[9, 10, 11, 9]),
            (0, "b t", &[9, 9, 10]),
            (0, "B", &[9]),
            (0, "c", &[12]),
            (0, "-", &[7]),
            (0, "x1", &[0, 0]),
            (0, "x.1", &[0, 1]),
        ];
        for (from, keys, chosen) in cases {
            let (mut ahead, mut at, mut now) = (Ahead::default(), *from, 0.);
            let mut seen = Vec::new();
            for key in keys.chars() {
                match key {
                    '.' => now += 1200.,
                    ',' => now += 800.,
                    _ => {
                        at = ahead.find(key, now, &names, &closed, at).unwrap_or(at);
                        seen.push(at);
                    }
                }
            }
            assert_eq!(&seen, chosen, "{keys}");
        }
        assert_eq!(Ahead::default().find('1', 0., &[], &[], 0), None);
    }
}
