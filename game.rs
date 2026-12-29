const MINE: u8 = 16;
const OPEN: u8 = 32;
const FLAG: u8 = 64;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Playing,
    Won,
    Lost,
}
struct Game {
    cells: [u8; 81],
    phase: Phase,
    flags: u8,
    left: u8,
}
fn neighbors(i: usize) -> impl Iterator<Item = usize> {
    let x = i % 9;
    let y = i / 9;
    (y.saturating_sub(1)..=(y + 1).min(8))
        .flat_map(move |r| (x.saturating_sub(1)..=(x + 1).min(8)).map(move |c| r * 9 + c))
}
impl Game {
    const NEW: Self = Self {
        cells: [0; 81],
        phase: Phase::Ready,
        flags: 0,
        left: 71,
    };
    fn plant(&mut self, first: usize, mut seed: u32) {
        let mut n = 0;
        while n < 10 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let i = (seed >> 16) as usize % 81;
            if self.cells[i] & MINE == 0 && !neighbors(first).any(|j| j == i) {
                self.cells[i] |= MINE;
                for j in neighbors(i) {
                    self.cells[j] += 1
                }
                n += 1;
            }
        }
        self.phase = Phase::Playing;
    }
    fn click(&mut self, i: usize, right: bool, seed: u32) {
        if matches!(self.phase, Phase::Won | Phase::Lost) {
            return;
        }
        let cell = self.cells[i];
        if right {
            if cell & OPEN == 0 {
                if cell & FLAG != 0 {
                    self.flags -= 1
                } else if self.flags < 10 {
                    self.flags += 1
                } else {
                    return;
                }
                self.cells[i] ^= FLAG;
            }
            return;
        }
        if cell & FLAG != 0 {
            return;
        }
        if self.phase == Phase::Ready {
            self.plant(i, seed)
        }
        if cell & OPEN != 0 {
            if neighbors(i).filter(|&j| self.cells[j] & FLAG != 0).count() != (cell & 15) as usize {
                return;
            }
            for j in neighbors(i) {
                self.reveal(j)
            }
        } else {
            self.reveal(i)
        }
    }
    // At most 81 calls deep. Mark before descending to break cycles.
    fn reveal(&mut self, i: usize) {
        let c = self.cells[i];
        if c & (OPEN | FLAG) != 0 || self.phase != Phase::Playing {
            return;
        }
        self.cells[i] |= OPEN;
        if c & MINE != 0 {
            self.phase = Phase::Lost;
            return;
        }
        self.left -= 1;
        if self.left == 0 {
            self.phase = Phase::Won;
            return;
        }
        if c == 0 {
            for j in neighbors(i) {
                self.reveal(j)
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_openings() {
        for seed in 0..100 {
            for first in 0..81 {
                let mut g = Game::NEW;
                g.click(first, false, seed);
                assert_eq!(g.cells[first], OPEN);
                assert_eq!(g.cells.iter().filter(|&&c| c & MINE != 0).count(), 10);
                for i in 0..81 {
                    if g.cells[i] & MINE == 0 {
                        let count = (0usize..81)
                            .filter(|&j| {
                                (i % 9).abs_diff(j % 9) <= 1
                                    && (i / 9).abs_diff(j / 9) <= 1
                                    && g.cells[j] & MINE != 0
                            })
                            .count();
                        assert_eq!(g.cells[i] & 15, count as u8);
                        g.click(i, false, 0);
                    }
                }
                assert!(g.phase == Phase::Won)
            }
        }
    }
    #[test]
    fn flags_and_loss() {
        let mut g = Game::NEW;
        for i in 0..11 {
            g.click(i, true, 0)
        }
        assert_eq!(g.flags, 10);
        g.click(0, false, 1);
        assert!(g.phase == Phase::Ready);
        for i in 0..10 {
            g.click(i, true, 0)
        }
        g.click(0, false, 1);
        let m = g.cells.iter().position(|c| c & MINE != 0).unwrap();
        g.click(m, false, 0);
        assert!(g.phase == Phase::Lost);
    }
    #[test]
    fn chord() {
        let mut g = Game::NEW;
        g.plant(40, 42);
        let i = g.cells.iter().position(|&c| c == 1).unwrap();
        g.click(i, false, 0);
        let m = neighbors(i).find(|&j| g.cells[j] & MINE != 0).unwrap();
        g.click(m, true, 0);
        g.click(i, false, 0);
        assert!(neighbors(i).all(|j| g.cells[j] & (OPEN | FLAG) != 0));
    }
}
