//! Which people are on a train. Numbers of seats and doors are the same on
//! every train; here each of them becomes a person that no other train is
//! likely to have, and that nobody else in the car looks like.
use super::hats;
use super::look::{Dice, Look, look};
use super::rig::Zone;
use super::wardrobe::Piece;
use std::collections::{HashMap, VecDeque};

/// The numbers of the doors begin here, `boarding` gives three to each and
/// starts over after 300. Those of the seats are below, 200 to a car.
const DOORS: u32 = 100_000;
/// Those of people in a ticket hall are beyond all of them, and start over
/// after so many.
const HALL: u32 = DOORS + 997 * 300;
const HALLS: u32 = 900;
/// And those of travellers on an island for the trains out of town.
const ISLAND: u32 = HALL + HALLS;
/// How far apart the choices for one place are: beyond every number, and
/// without a factor in common with the kinds `look` takes in turn.
const NEXT: u32 = 400_009;
const TRIES: u32 = 16;
/// Of those at the doors of a car only so many are remembered, for the rest
/// have long left.
const RECENT: usize = 16;
/// The same in a hall, which holds more.
const AROUND: usize = 48;

/// What one notices from across the car: the head, the top and its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Air {
    head: [usize; 2],
    pub top: usize,
    colour: [u8; 3],
}
impl Air {
    pub fn of(l: &Look) -> Self {
        let of = |kind: fn(&Piece) -> Option<usize>| l.pieces.iter().find_map(kind).unwrap_or(usize::MAX);
        Self {
            // Heads with pictures have hair of their own.
            head: match l.portrait {
                Some(head) => [usize::MAX, hats::bare(head)],
                None => [of(|p| if let Piece::Face(i) = p { Some(*i) } else { None }), of(|p| if let Piece::Hair(i) = p { Some(*i) } else { None })],
            },
            top: of(|p| if let Piece::Top(i) = p { Some(*i) } else { None }),
            // All dark coats are alike.
            colour: [0, 1, 2].map(|k| (l.paint[Zone::Outer as usize][k].sqrt() * 3.).round() as u8),
        }
    }
    /// Whether two of them side by side would be odd.
    fn alike(&self, o: &Self) -> bool {
        self.head == o.head || self.top == o.top
    }
}

/// The people of one trip of one train.
#[derive(Default)]
pub struct Crowd {
    first: u32,
    people: HashMap<u32, u32>,
    /// On the seats and at the doors of each car.
    seated: HashMap<u32, HashMap<u32, Air>>,
    standing: HashMap<u32, VecDeque<Air>>,
}
impl Crowd {
    /// `trip` tells one from another: the line, the direction, the station and
    /// the minute it sets off.
    pub fn new(line: &str, trip: [i64; 3]) -> Self {
        let mix = |h: u64, v: u64| (h ^ v).wrapping_mul(0x0000_0100_0000_01b3);
        let seed = line.bytes().map(u64::from).chain(trip.map(|v| v as u64)).fold(0xcbf2_9ce4_8422_2325, mix);
        Self { first: Dice::new(seed).pick((u32::MAX - TRIES * NEXT) as usize) as u32, ..Self::default() }
    }
    pub fn seed(&self) -> u32 {
        self.first
    }
    /// Who has the number of somebody in a ticket hall.
    pub fn passer(&mut self, nth: u32) -> Look {
        self.person(HALL + nth % HALLS, false, 1)
    }
    pub fn traveller(&mut self, nth: u32) -> Look {
        self.person(ISLAND + nth % HALLS, false, 1)
    }
    /// Who has the number of a seat or a door in a train of so many doors to
    /// a car. The answer stays the same for the whole trip.
    pub fn person(&mut self, who: u32, senior: bool, doors: usize) -> Look {
        if let Some(own) = self.people.get(&who) {
            return look(*own, senior);
        }
        let seat = who < DOORS;
        let hall = who >= HALL;
        let car = if hall { u32::MAX } else if seat { who / 200 } else { (who - DOORS) % 300 / 3 / doors as u32 };
        let (seated, standing) = (self.seated.entry(car).or_default(), self.standing.entry(car).or_default());
        let odd = |a: &Air| {
            let twin = seated.values().chain(standing.iter()).any(|o| o == a);
            let beside = seat && [1, 2].iter().any(|k| [who.wrapping_sub(*k), who + k].iter().any(|n| seated.get(n).is_some_and(|o| o.alike(a))));
            2 * usize::from(twin) + usize::from(beside)
        };
        // The first that stands out least.
        let (own, l, air) = (0..TRIES)
            .map(|k| self.first + k * NEXT + who)
            .map(|own| (own, look(own, senior)))
            .map(|(own, l)| (own, Air::of(&l), l))
            .scan(false, |done, c| {
                if std::mem::replace(done, odd(&c.1) == 0) { None } else { Some(c) }
            })
            .min_by_key(|c| odd(&c.1))
            .map(|(own, air, l)| (own, l, air))
            .unwrap();
        self.people.insert(who, own);
        if seat {
            seated.insert(who, air);
        } else {
            standing.push_back(air);
            if standing.len() > if hall { AROUND } else { RECENT } {
                standing.pop_front();
            }
        }
        l
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everybody in a full car with those at its doors.
    fn car(train: &mut Crowd, car: u32) -> Vec<(u32, Air)> {
        let seats = (car * 200 + 1..=car * 200 + 54).map(|who| (who, who % 200 > 42));
        let doors = (car * 4 * 3..(car + 1) * 4 * 3).map(|who| (DOORS + who, false));
        seats.chain(doors).map(|(who, senior)| (who, Air::of(&train.person(who, senior, 4)))).collect()
    }
    #[test]
    fn nobody_in_a_car_looks_like_another() {
        let mut close = 0;
        for minute in 0..60 {
            let mut train = Crowd::new("K2", [1, 5, minute]);
            for n in 0..10 {
                let all = car(&mut train, n);
                let mut met = HashMap::new();
                for (who, air) in &all {
                    if let Some(other) = met.insert(*air, *who) {
                        panic!("{who} looks like {other} at {minute}: {air:?}");
                    }
                }
                // There are not enough old heads to keep them all apart.
                close += all[..42].windows(2).filter(|w| w[0].1.alike(&w[1].1)).count();
                // Asked again they are the same.
                assert_eq!(all, car(&mut train, n));
            }
        }
        assert!(close < 60 * 10 * 41 / 100, "{close} pairs side by side share a head or a top");
    }
    /// The seats by the doors do not belong to the same people on every train.
    #[test]
    fn the_next_train_brings_other_people() {
        for line in ["K1", "K2", "K7", "Kc", "Kd"] {
            for who in [1, 7, 8, 14, 15, 21, 201, 407] {
                let mut met: HashMap<Air, usize> = HashMap::new();
                for minute in 0..10 {
                    let l = Crowd::new(line, [1, 3, 490 + minute * 4]).person(who, false, 4);
                    *met.entry(Air::of(&l)).or_default() += 1;
                }
                assert!(met.values().all(|n| *n <= 2), "{line} {who}: {met:?}");
            }
        }
    }
}
