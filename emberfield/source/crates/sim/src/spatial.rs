use crate::V2;
use std::collections::HashMap;

/// Broad phase only. Query order is deterministic: y, x, insertion order.
/// Buckets retain allocation across ticks; exact collision follows the query.
#[derive(Default)]
pub struct Grid {
    cells: HashMap<(i32, i32), Vec<usize>>,
}
impl Grid {
    const CELL: f32 = 64.0;
    fn coord(p: V2) -> (i32, i32) {
        (
            (p.x / Self::CELL).floor() as i32,
            (p.y / Self::CELL).floor() as i32,
        )
    }
    pub fn clear(&mut self) {
        for v in self.cells.values_mut() {
            v.clear();
        }
    }
    pub fn insert(&mut self, p: V2, index: usize) {
        self.cells.entry(Self::coord(p)).or_default().push(index);
    }
    pub fn query(&self, min: V2, max: V2, out: &mut Vec<usize>) {
        out.clear();
        let a = Self::coord(min);
        let b = Self::coord(max);
        for y in a.1..=b.1 {
            for x in a.0..=b.0 {
                if let Some(v) = self.cells.get(&(x, y)) {
                    out.extend_from_slice(v);
                }
            }
        }
    }
    pub fn allocated_cells(&self) -> usize {
        self.cells.len()
    }
    /// Empty historical cells would otherwise grow forever as the player travels.
    pub fn prune(&mut self) {
        self.cells.retain(|_, v| !v.is_empty());
    }
}
