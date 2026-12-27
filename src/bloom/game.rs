//! The seed and the accepted placements are enough to resume a garden.
pub const DAILY_MOVES: usize = 18;
pub const FLOWER: u8 = 8;
pub const SIDE: usize = 9;
pub const CELLS: usize = SIDE * SIDE;

// Each offset is relative to the upper left corner of the bounding box.
const SHAPES: &[&[(usize, usize)]] = &[
    &[(0, 0), (1, 0), (2, 0)],
    &[(0, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (0, 1), (1, 1)],
    &[(0, 0), (0, 1), (0, 2)],
    &[(0, 0), (1, 0)],
    &[(0, 0), (0, 1)],
    &[(0, 0), (1, 0), (1, 1)],
    &[(0, 0), (1, 0), (2, 0), (1, 1)],
    &[(0, 0), (0, 1), (0, 2), (1, 2), (2, 2)],
    &[(0, 0), (1, 0), (2, 0), (3, 0)],
    &[(0, 0), (0, 1), (0, 2), (0, 3)],
    &[(0, 0), (1, 0), (1, 1), (2, 1)],
    &[(1, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (0, 1)],
    &[(0, 0)],
    &[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)],
    &[(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)],
    &[(0, 0), (1, 0), (2, 0), (2, 1), (2, 2)],
    &[(1, 0), (2, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)],
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub cells: &'static [(usize, usize)],
    pub color: u8,
    pub flower: bool,
}
impl Piece {
    pub fn size(self) -> (usize, usize) {
        self.cells
            .iter()
            .fold((0, 0), |(w, h), &(x, y)| (w.max(x + 1), h.max(y + 1)))
    }
    pub fn tile(self, i: usize) -> u8 {
        self.color
            + if self.flower && i == self.cells.len() / 2 {
                FLOWER
            } else {
                0
            }
    }
}

#[derive(Default, Debug, PartialEq)]
pub struct Harvest {
    pub cleared: Vec<usize>,
    pub groups: u32,
    pub flowers: u32,
    pub points: u32,
}
fn harvest(board: &mut [u8; CELLS], placed: usize) -> Harvest {
    let mut hits = [0u8; CELLS];
    let mut result = Harvest::default();
    // Mark every completed group before removing any shared tiles.
    for n in 0..SIDE {
        for group in [
            std::array::from_fn::<_, SIDE, _>(|i| n * SIDE + i),
            std::array::from_fn(|i| n + i * SIDE),
            std::array::from_fn(|i| (n / 3 * 3 + i / 3) * SIDE + n % 3 * 3 + i % 3),
        ] {
            if group.iter().all(|&i| board[i] != 0) {
                result.groups += 1;
                for i in group {
                    hits[i] += 1;
                }
            }
        }
    }
    result.points = 5 * placed as u32 + 40 * result.groups.pow(2);
    for (i, hit) in hits.into_iter().enumerate() {
        if hit == 0 {
            continue;
        }
        if board[i] & FLOWER != 0 {
            result.flowers += 1;
        }
        if hit > 1 {
            result.points += 20;
        }
        result.cleared.push(i);
        board[i] = 0;
    }
    result.points += 75 * result.flowers;
    result
}

#[derive(Debug, PartialEq)]
pub struct Garden {
    pub seed: u64,
    pub daily: bool,
    pub board: [u8; CELLS],
    pub tray: [Option<Piece>; 3],
    pub score: u32,
    moves: Vec<usize>,
    pub over: bool,
}
impl Garden {
    pub fn new(seed: u64, daily: bool) -> Self {
        let mut g = Self {
            seed,
            daily,
            board: [0; CELLS],
            tray: [None; 3],
            score: 0,
            moves: vec![],
            over: false,
        };
        // Leave a three-cell gap to teach the first line clear.
        for (index, color) in [
            (10, 3),
            (11, 3),
            (19, 3),
            (15, 4),
            (24, 4),
            (25, 4),
            (26, 4),
            (39, 5),
            (40, 5),
            (41, 5),
            (49, 5),
            (63, 1),
            (64, 1 + FLOWER),
            (65, 1),
            (69, 2),
            (70, 2),
            (71, 2),
            (78, 2),
        ] {
            g.board[index] = color;
        }
        g.deal();
        g
    }
    pub fn turns(&self) -> usize {
        self.moves.len()
    }
    fn deal(&mut self) {
        let mut rng = fastrand::Rng::with_seed(self.seed.wrapping_add(self.turns() as u64));
        let bloom = rng.u32(0..3) as usize;
        for i in 0..3 {
            let id = if self.turns() == 0 && (i == 0 || !self.daily) {
                i
            } else {
                rng.u32(0..SHAPES.len() as u32) as usize
            };
            self.tray[i] = Some(Piece {
                cells: SHAPES[id],
                color: 1 + ((self.turns() / 3 + i * 2 + 1) % 6) as u8,
                flower: i == bloom,
            });
        }
    }
    pub fn fits(&self, p: Piece, at: usize) -> bool {
        at < CELLS
            && p.cells.iter().all(|&(x, y)| {
                at % SIDE + x < SIDE && at / SIDE + y < SIDE && self.board[at + x + y * SIDE] == 0
            })
    }
    pub fn available(&self, p: Piece) -> bool {
        (0..CELLS).any(|at| self.fits(p, at))
    }
    pub fn preview(&self, slot: usize, at: usize) -> Option<([u8; CELLS], Harvest)> {
        let p = (*self.tray.get(slot)?)?;
        if self.over || !self.fits(p, at) {
            return None;
        }
        let mut board = self.board;
        for (i, &(dx, dy)) in p.cells.iter().enumerate() {
            board[at + dx + SIDE * dy] = p.tile(i);
        }
        let result = harvest(&mut board, p.cells.len());
        Some((board, result))
    }
    pub fn place(&mut self, slot: usize, at: usize) -> Option<Harvest> {
        let (board, result) = self.preview(slot, at)?;
        self.board = board;
        self.score = self.score.saturating_add(result.points);
        self.moves.push(slot * CELLS + at);
        self.tray[slot] = None;
        if self.daily && self.turns() == DAILY_MOVES {
            self.over = true;
        } else {
            if self.tray.iter().all(Option::is_none) {
                self.deal();
            }
            self.over = !self
                .tray
                .iter()
                .flatten()
                .any(|&piece| self.available(piece));
        }
        Some(result)
    }
    fn replay(seed: u64, daily: bool, moves: impl Iterator<Item = usize>) -> Option<Self> {
        let mut g = Self::new(seed, daily);
        for code in moves {
            g.place(code / CELLS, code % CELLS)?;
        }
        Some(g)
    }
    pub fn undo(&mut self) {
        if !self.over && self.moves.pop().is_some() {
            *self = Self::replay(self.seed, self.daily, self.moves.iter().copied()).unwrap();
        }
    }
    pub fn encode(&self) -> String {
        use std::fmt::Write;
        let mut s = format!("v1 {}", self.seed);
        for m in &self.moves {
            write!(s, " {m}").unwrap();
        }
        s
    }
    pub fn decode(s: &str, daily: bool) -> Option<Self> {
        let mut fields = s.split_whitespace();
        if fields.next()? != "v1" {
            return None;
        }
        let seed = fields.next()?.parse().ok()?;
        let moves = fields
            .map(str::parse)
            .collect::<Result<Vec<usize>, _>>()
            .ok()?;
        Self::replay(seed, daily, moves.into_iter())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_complete_daily_stops_after_six_trays_and_reloads() {
        let mut g = Garden::new(20814, true);
        for _ in 0..DAILY_MOVES {
            let (slot, at, points) = (0..3)
                .flat_map(|s| (0..CELLS).map(move |i| (s, i)))
                .filter_map(|(s, i)| g.preview(s, i).map(|(_, h)| (s, i, h.points)))
                .max_by_key(|v| v.2)
                .unwrap();
            assert_eq!(g.place(slot, at).unwrap().points, points);
        }
        assert!(g.over);
        assert!(g.tray.iter().all(Option::is_none));
        assert_eq!(Garden::decode(&g.encode(), true).unwrap(), g);
    }
    #[test]
    fn three_way_clear_counts_each_flower_once() {
        let mut b = [0; CELLS];
        for i in 0..9 {
            b[i] = 1;
            b[i * 9] = 1;
            b[i / 3 * 9 + i % 3] = 1;
        }
        b[0] += FLOWER;
        let h = harvest(&mut b, 1);
        assert_eq!(
            (h.groups, h.flowers, h.cleared.len(), h.points),
            (3, 1, 21, 5 + 360 + 75 + 100)
        );
        assert_eq!(b, [0; CELLS]);
    }
    #[test]
    fn replay_undo_and_illegal_placements() {
        let mut g = Garden::new(8, false);
        assert!(g.place(0, 7).is_none());
        assert!(g.place(0, 10).is_none());
        assert_eq!(g.place(0, 66).unwrap().groups, 1);
        assert!(g.place(0, 0).is_none());
        let saved = g.encode();
        assert_eq!(Garden::decode(&saved, false), Some(g));
        let mut g = Garden::decode(&saved, false).unwrap();
        g.undo();
        assert_eq!(g, Garden::new(8, false));
        assert!(Garden::decode("v1 42 1000", false).is_none());
    }
}
