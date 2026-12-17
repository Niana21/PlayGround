use super::*;
impl Field {
    fn tick_reference(&mut self, center: V2) {
        self.turn = self.turn.wrapping_add(1);
        let (x0, x1, y0, y1) = Self::active_bounds(center);
        for y in (y0..=y1).rev() {
            for n in x0..=x1 {
                let x = if self.turn & 1 == 0 { n } else { x1 - (n - x0) };
                let m = self.get(x, y);
                let dir = if hash(x as u32 ^ (y as u32 * 137) ^ self.turn) & 1 == 0 {
                    -1
                } else {
                    1
                };
                if m == Matter::Sand || m.liquid() {
                    let down = self.get(x, y + 1);
                    let can = |to: Matter| {
                        to == Matter::Air
                            || matches!(to, Matter::Steam | Matter::Smoke)
                            || (m == Matter::Sand && to.liquid())
                            || (m == Matter::Water && to == Matter::Oil)
                    };
                    if can(down) {
                        self.swap(x, y, x, y + 1);
                        continue;
                    }
                    if can(self.get(x + dir, y + 1)) {
                        self.swap(x, y, x + dir, y + 1);
                        continue;
                    }
                    if can(self.get(x - dir, y + 1)) {
                        self.swap(x, y, x - dir, y + 1);
                        continue;
                    }
                    if m.liquid() {
                        // Only move into the already-scanned half-row: a moved
                        // liquid cannot be visited again in this sweep.
                        let xx = x + dir;
                        if (dir > 0) == (self.turn & 1 != 0) && can(self.get(xx, y)) {
                            self.swap(x, y, xx, y);
                        }
                    }
                }
            }
        }
        let mut thermal = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let m = self.get(x, y);
                if matches!(m, Matter::Fire | Matter::Steam | Matter::Smoke) {
                    thermal.push((x, y, m));
                }
            }
        }
        for (x, y, m) in thermal {
            if self.get(x, y) != m {
                continue;
            }
            let i = y as usize * W + x as usize;
            if m == Matter::Fire {
                let neighbors = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
                if let Some(&(xx, yy)) = neighbors
                    .iter()
                    .find(|&&(xx, yy)| self.get(xx, yy) == Matter::Water)
                {
                    self.put(xx, yy, Matter::Steam);
                    self.put(x, y, Matter::Smoke);
                    continue;
                }
                let r = hash(i as u32 ^ self.turn.wrapping_mul(31));
                for (xx, yy) in neighbors {
                    if r.is_multiple_of(7) && matches!(self.get(xx, yy), Matter::Wood | Matter::Oil)
                    {
                        self.put(xx, yy, Matter::Fire);
                    }
                }
                self.cells[i].life = self.cells[i].life.saturating_sub(1);
                if self.cells[i].life == 0 {
                    self.put(x, y, Matter::Smoke);
                }
            } else {
                self.cells[i].life = self.cells[i].life.saturating_sub(1);
                if self.cells[i].life == 0 {
                    self.put(
                        x,
                        y,
                        if m == Matter::Steam {
                            Matter::Water
                        } else {
                            Matter::Air
                        },
                    );
                    continue;
                }
                if self.get(x, y - 1) == Matter::Air {
                    self.swap(x, y, x, y - 1);
                } else {
                    let dx = if hash(i as u32 ^ self.turn) & 1 == 0 {
                        -1
                    } else {
                        1
                    };
                    if self.get(x + dx, y - 1) == Matter::Air {
                        self.swap(x, y, x + dx, y - 1);
                    }
                }
            }
        }
    }
}

#[test]
fn legacy_dry_freefall_is_unchanged() {
    let mut a = Field::empty();
    a.rect(100, 40, 10, 7, Matter::Sand);
    let mut b = a.clone();
    for _ in 0..30 {
        a.tick_reference(V2::new(100., 100.));
        b.tick(V2::new(100., 100.));
        assert_eq!(a.cells, b.cells);
    }
}
