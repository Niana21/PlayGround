//! Paused local survey. Geometry is sampled from the same function as collision.
//! Bounded Dijkstra route is advisory: it avoids walls/prefers dry ground, but
//! does not model enemies, destructible pickups or small circular props.
use crate::{
    Game, V2,
    arsenal::LootKind,
    stage::{self, Region},
    supplies,
};
use std::{cmp::Reverse, collections::BinaryHeap};
pub const COLS: usize = 33;
pub const ROWS: usize = 17;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    None,
    Player,
    Altar,
    Supply,
    Chest,
    Heal,
}
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
    pub region: Region,
    pub surface: usize,
    pub marker: Marker,
}
pub struct Survey {
    /// Screen order: top row is +worldY, matching the world renderer.
    pub cells: Vec<Cell>,
    pub route: Vec<usize>,
    pub target: Option<usize>,
}
impl Survey {
    pub fn around(g: &Game) -> Self {
        let cx = (g.player.pos.x / stage::CELL).floor() as i32;
        let cy = (g.player.pos.y / stage::CELL).floor() as i32;
        let target = g.guide_target().map(|t| {
            (
                (t.pos.x / stage::CELL).floor() as i32,
                (t.pos.y / stage::CELL).floor() as i32,
            )
        });
        // Index capped ground drops once rather than scan all loot for each map tile.
        // Chest wins when both occupy one cell; Player still wins in the final overlay.
        let mut drops = [Marker::None; COLS * ROWS];
        for l in &g.loot {
            let marker = match l.kind {
                LootKind::Chest => Marker::Chest,
                LootKind::Heal => Marker::Heal,
                _ => continue,
            };
            let col = (l.pos.x / stage::CELL).floor() as i32 - cx + (COLS / 2) as i32;
            let row = cy + (ROWS / 2) as i32 - (l.pos.y / stage::CELL).floor() as i32;
            if (0..COLS as i32).contains(&col) && (0..ROWS as i32).contains(&row) {
                let index = row as usize * COLS + col as usize;
                if drops[index] != Marker::Chest {
                    drops[index] = marker;
                }
            }
        }
        let mut cells = Vec::with_capacity(COLS * ROWS);
        let mut goal = None;
        for row in 0..ROWS {
            for col in 0..COLS {
                let x = cx + col as i32 - (COLS / 2) as i32;
                let y = cy + (ROWS / 2) as i32 - row as i32;
                let region = stage::region(g.seed, g.biome, x, y);
                let marker = if x == cx && y == cy {
                    Marker::Player
                } else if drops[cells.len()] == Marker::Chest {
                    Marker::Chest
                } else if drops[cells.len()] == Marker::Heal {
                    Marker::Heal
                } else if region == Region::Shrine
                    && g.shrines.len() < 16
                    && !g.shrines.contains(&(x, y))
                {
                    Marker::Altar
                } else if supplies::is_supply(x, y)
                    && g.supplies.len() < supplies::MAX_SUPPLIES
                    && !g.supplies.contains(&(x, y))
                {
                    Marker::Supply
                } else {
                    Marker::None
                };
                if target == Some((x, y)) {
                    goal = Some(cells.len());
                }
                cells.push(Cell {
                    x,
                    y,
                    region,
                    surface: stage::surface(g.seed, g.biome, x, y),
                    marker,
                });
            }
        }
        let start = ROWS / 2 * COLS + COLS / 2;
        let route = goal.map_or_else(Vec::new, |goal| route(&cells, start, goal));
        Self {
            cells,
            route,
            target: goal,
        }
    }
    pub fn world_center(&self, index: usize) -> Option<V2> {
        self.cells.get(index).map(|c| supplies::center(c.x, c.y))
    }
}
fn route(cells: &[Cell], start: usize, goal: usize) -> Vec<usize> {
    let mut costs = vec![u32::MAX; cells.len()];
    let mut prev = vec![usize::MAX; cells.len()];
    let mut heap = BinaryHeap::new();
    costs[start] = 0;
    heap.push(Reverse((0, start)));
    while let Some(Reverse((cost, at))) = heap.pop() {
        if at == goal {
            break;
        }
        if cost != costs[at] {
            continue;
        }
        let x = at % COLS;
        let y = at / COLS;
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || ny < 0 || nx >= COLS as i32 || ny >= ROWS as i32 {
                continue;
            }
            let next = ny as usize * COLS + nx as usize;
            let step = match cells[next].region {
                Region::Wall => continue,
                Region::Water => 30,
                Region::Ember => 40,
                _ => 10,
            };
            if cost + step < costs[next] {
                costs[next] = cost + step;
                prev[next] = at;
                heap.push(Reverse((cost + step, next)));
            }
        }
    }
    if costs[goal] == u32::MAX {
        return Vec::new();
    }
    let mut out = vec![goal];
    let mut at = goal;
    while at != start {
        at = prev[at];
        out.push(at);
    }
    out.reverse();
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> Vec<Cell> {
        (0..COLS * ROWS)
            .map(|i| Cell {
                x: (i % COLS) as i32,
                y: (i / COLS) as i32,
                region: Region::Floor,
                surface: 0,
                marker: Marker::None,
            })
            .collect()
    }
    #[test]
    fn route_prefers_a_short_dry_detour() {
        let mut c = grid();
        for cell in &mut c[1..5] {
            cell.region = Region::Water;
        }
        let r = route(&c, 0, 5);
        assert_eq!(r.len(), 8);
        assert!(r.iter().all(|i| c[*i].region == Region::Floor));
    }
    #[test]
    fn route_cannot_cross_a_wall_or_wrap_a_row() {
        let mut c = grid();
        for row in 0..ROWS {
            c[row * COLS + 2].region = Region::Wall;
        }
        assert!(route(&c, 0, 3).is_empty());
        assert_eq!(route(&grid(), COLS - 1, COLS).len(), COLS + 1);
    }
    #[test]
    fn target_at_player_is_a_single_cell_route() {
        assert_eq!(route(&grid(), 15, 15), vec![15]);
    }
}
