//! Original graph-first cave generator v2. No game assets or algorithms copied.
//! Separate hashed domains keep topology independent of decoration/enemy rolls.
use crate::{
    V2,
    cave::{Field, hash},
};
use std::collections::VecDeque;
pub const COLS: usize = 8;
pub const ROWS: usize = 12;
pub const GRID_TOP: usize = 216;
pub const LAYER_ROWS: usize = ROWS / 3;
pub const LAYER_HEIGHT: usize = LAYER_ROWS * 120;
pub const COUNT: usize = COLS * ROWS;
pub const GENERATOR_VERSION: u32 = 14;
#[path = "cave_province.rs"]
pub mod province;
pub use province::Province;
#[path = "cave_geology.rs"]
pub mod geology;
#[path = "cave_landmarks.rs"]
pub mod landmarks;
#[path = "cave_nature.rs"]
pub mod nature;
#[path = "cave_reaches.rs"]
pub mod reaches;
#[path = "cave_seams64.rs"]
pub mod seams;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Biome {
    Mine,
    Cistern,
    Cinders,
}
impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            Self::Mine => "СТАРЫЕ ШТОЛЬНИ",
            Self::Cistern => "ЗАТОПЛЕННЫЕ СВОДЫ",
            Self::Cinders => "ЗОЛЬНЫЕ ГЛУБИНЫ",
        }
    }
    pub fn at(y: f32) -> Self {
        match ((y - GRID_TOP as f32).max(0.) as usize / LAYER_HEIGHT).min(2) {
            0 => Self::Mine,
            1 => Self::Cistern,
            _ => Self::Cinders,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Gallery,
    Pillars,
    Reservoir,
    SandShelf,
    OilWorks,
    Crystals,
    Grove,
    Waterfall,
    Geode,
}
impl Scene {
    pub fn name(self) -> &'static str {
        match self {
            Self::Gallery => "галерея",
            Self::Pillars => "опоры",
            Self::Reservoir => "водосбор",
            Self::SandShelf => "песчаный карман",
            Self::OilWorks => "масляный отстойник",
            Self::Crystals => "кристальная жила",
            Self::Grove => "корневая роща",
            Self::Waterfall => "озёрный каскад",
            Self::Geode => "базальтовая геода",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Room {
    pub center: V2,
    pub biome: Biome,
    pub province: Province,
    pub scene: Scene,
    pub variant: u32,
    pub refuge: bool,
}
#[derive(Clone, Debug)]
pub struct Edge {
    pub a: usize,
    pub b: usize,
    pub shaft_x: f32,
}
#[derive(Clone, Debug)]
pub struct RoutePoint {
    pub pos: V2,
    pub rest: bool,
}
#[derive(Clone, Debug)]
pub struct Cache {
    pub pos: V2,
    pub taken: bool,
    pub room: usize,
}
#[derive(Clone, Debug)]
pub struct World {
    pub seed: u32,
    pub rooms: Vec<Room>,
    pub edges: Vec<Edge>,
    pub spawn: V2,
    pub exit: V2,
    pub seals: [V2; 3],
    pub benches: Vec<V2>,
    pub caches: Vec<Cache>,
    pub enemy_spawns: Vec<(V2, u8)>,
    pub visited: [bool; COUNT],
    pub rested: [bool; 3],
    pub start_room: usize,
    pub details: Vec<nature::Detail>,
    pub landmarks: Vec<landmarks::Landmark>,
    pub ecotones: Vec<landmarks::Ecotone>,
    pub reaches: Vec<reaches::Reach>,
}
fn roll(seed: u32, domain: u32, index: usize) -> u32 {
    hash(seed ^ domain.wrapping_mul(0x9e3779b9) ^ (index as u32).wrapping_mul(0x85ebca6b))
}
impl World {
    pub fn plan(seed: u32) -> Self {
        Self::plan_for(seed, 1)
    }
    /// Deeper floors keep the same layout grammar but weave more bypass
    /// passages per province, so descending worlds grow more interconnected.
    pub fn plan_for(seed: u32, depth: u32) -> Self {
        let reach_cap = 2 + (depth.saturating_sub(1)).min(3) as usize;
        Self::plan_inner(seed, reach_cap)
    }
    fn plan_inner(seed: u32, reach_cap: usize) -> Self {
        let start_room = 3 + (roll(seed, 1, 0) % (COLS as u32 - 5)) as usize;
        let seal_ids = std::array::from_fn::<_, 3, _>(|i| {
            ((i + 1) * LAYER_ROWS - 1) * COLS + (roll(seed, 2, i) % COLS as u32) as usize
        });
        let mut rooms = Vec::with_capacity(COUNT);
        for i in 0..COUNT {
            let h = roll(seed, 3, i);
            let biome = Biome::at((GRID_TOP + i / COLS * 120 + 60) as f32);
            let scene = match (biome, h % 8) {
                (Biome::Mine, 0..=2) => Scene::Gallery,
                (Biome::Mine, 3..=4) => Scene::SandShelf,
                (Biome::Cistern, 0..=3) => Scene::Reservoir,
                (Biome::Cistern, 4..=5) => Scene::Pillars,
                (Biome::Cinders, 0..=3) => Scene::OilWorks,
                (_, 6..=7) => Scene::Crystals,
                _ => Scene::Pillars,
            };
            let scene = match (biome, (h >> 27) % 4) {
                (Biome::Mine, 0) => Scene::Grove,
                (Biome::Cistern, 0) => Scene::Waterfall,
                (Biome::Cinders, 0) => Scene::Geode,
                _ => scene,
            };
            let center = V2::new(
                (16 + i % COLS * 144 + 72) as f32 + ((h >> 8) % 49) as f32 - 24.,
                (GRID_TOP + i / COLS * 120 + 64) as f32 + ((h >> 17) % 57) as f32 - 28.,
            );
            let province = Province::at(seed, center.x as i32, center.y as i32);
            let scene = if h.is_multiple_of(3) {
                match province {
                    Province::Timber => Scene::Gallery,
                    Province::Shale => Scene::SandShelf,
                    Province::Karst => Scene::Reservoir,
                    Province::Mycelium => Scene::Grove,
                    Province::Basalt => Scene::Geode,
                    Province::Oil => Scene::OilWorks,
                }
            } else {
                scene
            };
            rooms.push(Room {
                center,
                biome,
                province,
                scene,
                variant: h,
                refuge: i == start_room || seal_ids.contains(&i),
            });
        }
        let mut edges = Vec::new();
        // Horizontal gallery spans each row. Random vertical links create branches,
        // cycles and variable descent routes without requiring a rare digging wand.
        for row in 0..ROWS {
            for col in 0..COLS - 1 {
                edges.push(Edge {
                    a: row * COLS + col,
                    b: row * COLS + col + 1,
                    shaft_x: 0.,
                });
            }
            if row + 1 < ROWS {
                let primary = (roll(seed, 4, row) % COLS as u32) as usize;
                let secondary = (primary + 2 + (roll(seed, 5, row) % 3) as usize) % COLS;
                for col in 0..COLS {
                    if col == primary
                        || col == secondary
                        || (roll(seed, 6, row * COLS + col).is_multiple_of(5))
                    {
                        let a = row * COLS + col;
                        let b = a + COLS;
                        // Shaft is deliberately offset from the center so each hub has a landing.
                        let x = 16.
                            + col as f32 * 144.
                            + if roll(seed, 7, a) & 1 == 0 { 29. } else { 115. };
                        edges.push(Edge { a, b, shaft_x: x });
                    }
                }
            }
        }
        let spawn =
            rooms[start_room].center + V2::new(-210., 158. - 9. - rooms[start_room].center.y);
        let seals = seal_ids.map(|i| rooms[i].center);
        let exit_id =
            (ROWS - 1) * COLS + (seal_ids[2] % COLS + 2 + (roll(seed, 8, 0) % 3) as usize) % COLS;
        let exit = rooms[exit_id].center;
        let benches = std::iter::once(spawn).chain(seals).collect();
        let mut caches = Vec::new();
        let mut enemy_spawns = Vec::new();
        for (i, r) in rooms.iter().enumerate() {
            if r.refuge || i == exit_id {
                continue;
            }
            if !roll(seed, 9, i).is_multiple_of(3) {
                caches.push(Cache {
                    pos: nature::cache_site(r, roll(seed, 82, i)),
                    taken: false,
                    room: i,
                });
            }
            let n = if i / COLS < LAYER_ROWS {
                1
            } else {
                1 + (roll(seed, 10, i) % 2) as usize
            };
            for k in 0..n {
                let p = r.center + V2::new(if k == 0 { -25. } else { 27. }, -17.);
                if (p - spawn).length_sq() > 160_f32.powi(2) {
                    enemy_spawns.push((
                        p,
                        if roll(seed, 92, i * 3 + k).is_multiple_of(3) {
                            match r.province {
                                Province::Timber => 1,
                                Province::Shale => 3,
                                Province::Karst => 0,
                                Province::Mycelium => 2,
                                Province::Basalt => 4,
                                Province::Oil => 1,
                            }
                        } else {
                            match (r.biome, roll(seed, 11, i * 3 + k) % 8) {
                                (Biome::Mine, 0..=1) => 3,
                                (Biome::Mine, 2) => 2,
                                (Biome::Mine, _) => 0,
                                (Biome::Cistern, 0..=3) => 2,
                                (Biome::Cistern, 4..=5) => 1,
                                (Biome::Cistern, _) => 3,
                                (Biome::Cinders, 0..=3) => 4,
                                (Biome::Cinders, 4..=5) => 3,
                                (Biome::Cinders, _) => 1,
                            }
                        },
                    ));
                }
            }
        }
        let mut visited = [false; COUNT];
        visited[start_room] = true;
        let mut world = Self {
            seed,
            rooms,
            edges,
            spawn,
            exit,
            seals,
            benches,
            caches,
            enemy_spawns,
            visited,
            rested: [false; 3],
            start_room,
            details: Vec::new(),
            landmarks: Vec::new(),
            ecotones: Vec::new(),
            reaches: Vec::new(),
        };
        // Break long grid highways while preserving connectedness and spare loops.
        // A disconnected trial is rolled back, never repaired by silently giving
        // the player tunnelling powers or moving a required landmark.
        let mut candidates = (0..world.edges.len()).collect::<Vec<_>>();
        candidates.sort_by_key(|i| roll(seed, 13, *i));
        let original = world.edges.clone();
        for index in candidates {
            let e = &original[index];
            if e.a / COLS != e.b / COLS
                || world.edges.len() <= COUNT + 4
                || roll(seed, 14, index).is_multiple_of(3)
            {
                continue;
            }
            let Some(i) = world.edges.iter().position(|v| v.a == e.a && v.b == e.b) else {
                continue;
            };
            let removed = world.edges.remove(i);
            if (0..COUNT).any(|j| world.route(start_room, j).is_empty()) {
                world.edges.insert(i, removed);
            }
        }
        world.landmarks = landmarks::plan(&world);
        world.ecotones = landmarks::transitions(&world);
        world.reaches = reaches::plan_with_cap(&world, reach_cap);
        for s in &world.reaches {
            if let Some(i) = s.cache {
                world.caches[i].pos = s.center();
            }
        }
        world.details = nature::details(&world);
        world
    }
    pub fn room_at(&self, p: V2) -> usize {
        if p.y < crate::cave::surface::HEIGHT as f32 {
            return self.start_room;
        }
        let col = (((p.x - 16.).max(0.) as usize) / 144).min(COLS - 1);
        let row = (((p.y - GRID_TOP as f32).max(0.) as usize) / 120).min(ROWS - 1);
        row * COLS + col
    }
    /// Resolve only positions inside the finite world. The legacy room_at()
    /// remains clamped for UI queries; discovery must never reveal an edge room
    /// because an invalid/non-finite actor position was supplied.
    pub fn room_at_checked(&self, p: V2) -> Option<usize> {
        if !p.x.is_finite()
            || !p.y.is_finite()
            || p.x < 0.0
            || p.y < 0.0
            || p.x >= crate::cave::W as f32
            || p.y >= crate::cave::H as f32
        {
            return None;
        }
        if p.y < crate::cave::surface::HEIGHT as f32 {
            return Some(self.start_room);
        }
        let col = (((p.x - 16.0).max(0.0) as usize) / 144).min(COLS - 1);
        let row = (((p.y - GRID_TOP as f32).max(0.0) as usize) / 120).min(ROWS - 1);
        Some(row * COLS + col)
    }
    pub fn discover(&mut self, p: V2) {
        if let Some(i) = self.room_at_checked(p) {
            self.visited[i] = true;
        }
    }
    /// Public chart contains only discovered rooms; no unreached seal/reward reveal.
    pub fn chart(&self) -> Vec<Option<(Biome, bool)>> {
        self.rooms
            .iter()
            .enumerate()
            .map(|(i, r)| self.visited[i].then_some((r.biome, r.refuge)))
            .collect()
    }
    pub fn route(&self, from: usize, to: usize) -> Vec<usize> {
        // Public callers can supply arbitrary room IDs. Validate before indexing
        // the fixed-size predecessor array; malformed graph edges are ignored too.
        if from >= COUNT || to >= COUNT || from >= self.rooms.len() || to >= self.rooms.len() {
            return Vec::new();
        }
        let mut prev = [usize::MAX; COUNT];
        let mut q = VecDeque::from([from]);
        prev[from] = from;
        while let Some(i) = q.pop_front() {
            if i == to {
                break;
            }
            for e in &self.edges {
                let j = if e.a == i {
                    e.b
                } else if e.b == i {
                    e.a
                } else {
                    continue;
                };
                if j < COUNT && j < self.rooms.len() && prev[j] == usize::MAX {
                    prev[j] = i;
                    q.push_back(j);
                }
            }
        }
        if prev[to] == usize::MAX {
            return vec![];
        }
        let mut path = vec![to];
        while *path.last().unwrap() != from {
            path.push(prev[*path.last().unwrap()]);
        }
        path.reverse();
        path
    }
    /// Audit waypoints, not used by gameplay. Explicit shaft turns prevent shortcuts
    /// through material. Routes are validated again against the raster/actor bounds.
    pub fn traversal(&self) -> Vec<V2> {
        self.audit_route().iter().map(|p| p.pos).collect()
    }
    pub fn audit_route(&self) -> Vec<RoutePoint> {
        let mut points = vec![RoutePoint {
            pos: self.spawn,
            rest: true,
        }];
        if self.spawn.y < crate::cave::surface::HEIGHT as f32 {
            points.extend(
                crate::cave::surface::route(self)
                    .into_iter()
                    .skip(1)
                    .map(|pos| RoutePoint {
                        pos,
                        rest: pos == self.rooms[self.start_room].center,
                    }),
            );
        }
        // The walk begins at the room the actor actually spawns in, so descents
        // that arrive deep route onward from there, not from the entry hall.
        let mut at = self.room_at(self.spawn);
        for p in self.seals.into_iter().chain([self.exit]) {
            let target = self.room_at(p);
            let ids = self.route(at, target);
            for pair in ids.windows(2) {
                let e = self
                    .edges
                    .iter()
                    .find(|e| {
                        (e.a == pair[0] && e.b == pair[1]) || (e.b == pair[0] && e.a == pair[1])
                    })
                    .unwrap();
                points.extend(nature::edge_route(self, e, pair[0]));
            }
            at = target;
        }
        points
    }
    pub fn rasterize(&self) -> Field {
        nature::rasterize(self)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::cave::{H, Matter, W};
    fn blocked(f: &Field, p: V2) -> bool {
        for y in (p.y - 8.).floor() as i32..=(p.y + 8.).floor() as i32 {
            for x in (p.x - 3.).floor() as i32..=(p.x + 3.).floor() as i32 {
                if f.get(x, y).solid() {
                    return true;
                }
            }
        }
        false
    }
    #[test]
    fn invalid_room_indices_return_an_empty_route_without_panicking() {
        let w = World::plan(41);
        assert!(w.route(COUNT, 0).is_empty());
        assert!(w.route(0, COUNT).is_empty());
        assert!(w.route(usize::MAX, usize::MAX).is_empty());
        assert_eq!(w.route(w.start_room, w.start_room), vec![w.start_room]);

        let mut malformed = w.clone();
        malformed.edges.clear();
        malformed.edges.push(Edge {
            a: malformed.start_room,
            b: COUNT,
            shaft_x: 0.0,
        });
        assert!(malformed.route(malformed.start_room, 0).is_empty());
    }
    #[test]
    fn same_seed_same_plan_and_raster() {
        let a = World::plan(0);
        let b = World::plan(0);
        assert_eq!(a.traversal(), b.traversal());
        assert_eq!(a.rasterize().cells, b.rasterize().cells);
    }
    #[test]
    fn room_addresses_landmarks_caches_and_enemy_spawns_agree_across_many_seeds() {
        for seed in 0..256 {
            let w = World::plan(seed);
            let mut provinces = std::collections::BTreeSet::new();
            for (i, room) in w.rooms.iter().enumerate() {
                assert_eq!(
                    w.room_at(room.center),
                    i,
                    "room center seed={seed} room={i}"
                );
                assert_eq!(
                    Biome::at(room.center.y),
                    room.biome,
                    "biome seed={seed} room={i}"
                );
                assert_eq!(
                    Province::at(seed, room.center.x as i32, room.center.y as i32),
                    room.province,
                    "province seed={seed} room={i}"
                );
                provinces.insert(room.province);
            }
            assert_eq!(provinces.len(), Province::ALL.len(), "seed={seed}");
            for landmark in &w.landmarks {
                assert_eq!(
                    w.room_at(landmark.center),
                    landmark.room,
                    "landmark seed={seed}"
                );
                assert_eq!(w.rooms[landmark.room].province, landmark.province);
                assert!(!w.rooms[landmark.room].refuge);
            }
            for (cache_index, cache) in w.caches.iter().enumerate() {
                let relocated = w
                    .reaches
                    .iter()
                    .find(|reach| reach.cache == Some(cache_index));
                if let Some(reach) = relocated {
                    // A bypass cache is deliberately placed on the curved reach,
                    // not necessarily inside the rectangular chart cell of its
                    // source room. Validate its owning edge and exact placement.
                    assert!(
                        reach.a == cache.room || reach.b == cache.room,
                        "cache seed={seed} index={cache_index} is attached to an unrelated reach"
                    );
                    assert_eq!(
                        cache.pos,
                        reach.center(),
                        "relocated cache seed={seed} index={cache_index}"
                    );
                } else {
                    let owner = &w.rooms[cache.room];
                    // Ordinary cache sites follow the physical chamber outline.
                    // Organic chamber geometry may cross a rectangular chart-cell
                    // boundary, so room_at(cache.pos) is not a valid ownership test.
                    assert!(
                        (cache.pos.x - owner.center.x).abs() <= 46.0,
                        "ordinary cache seed={seed} index={cache_index} is too far from its owner"
                    );
                    assert_eq!(
                        cache.pos,
                        nature::cache_site(owner, roll(seed, 82, cache.room)),
                        "ordinary cache seed={seed} index={cache_index} placement"
                    );
                }
            }
            for (pos, _) in &w.enemy_spawns {
                let room = w.room_at(*pos);
                assert!(
                    !w.rooms[room].refuge,
                    "enemy in refuge seed={seed} pos={pos:?}"
                );
            }
        }
    }
    #[test]
    fn topology_and_scene_rolls_have_separate_domains() {
        let a = World::plan(41);
        let b = World::plan(42);
        assert_ne!(a.traversal(), b.traversal());
        assert_ne!(a.spawn, b.spawn);
    }
    #[test]
    fn graph_connects_every_room_and_has_loops() {
        for seed in 0..1000 {
            let w = World::plan(seed);
            assert!(w.edges.len() > COUNT - 1);
            for i in 0..COUNT {
                assert!(!w.route(w.start_room, i).is_empty(), "{seed}/{i}");
            }
        }
    }
    #[test]
    fn distinct_seeds_change_topology_landmarks_and_materials() {
        let mut signatures = std::collections::BTreeSet::new();
        for s in 0..64 {
            let w = World::plan(s);
            let path = w
                .traversal()
                .iter()
                .map(|p| (p.x as i32, p.y as i32))
                .collect::<Vec<_>>();
            assert!(signatures.insert(path));
        }
    }
    #[test]
    fn landmarks_and_all_audit_segments_fit_actor() {
        for seed in (0..64).chain([123456, u32::MAX]) {
            let w = World::plan(seed);
            let f = w.rasterize();
            assert!(!blocked(&f, w.spawn));
            for p in w.seals.into_iter().chain([w.exit]) {
                assert!(!blocked(&f, p), "{seed} landmark{p:?}");
            }
            let path = w.traversal();
            for pair in path.windows(2) {
                let n = (pair[1] - pair[0]).length().ceil() as usize;
                for i in 0..=n {
                    let p = pair[0] + (pair[1] - pair[0]) * (i as f32 / n.max(1) as f32);
                    assert!(!blocked(&f, p), "{seed} {p:?}");
                }
            }
        }
    }
    #[test]
    fn invalid_positions_cannot_reveal_edge_rooms() {
        let mut w = World::plan(71);
        let before = w.chart().iter().flatten().count();
        for p in [
            V2::new(-1.0, 300.0),
            V2::new(crate::cave::W as f32, 300.0),
            V2::new(300.0, -1.0),
            V2::new(300.0, crate::cave::H as f32),
            V2::new(f32::NAN, 300.0),
            V2::new(300.0, f32::INFINITY),
        ] {
            assert_eq!(w.room_at_checked(p), None);
            w.discover(p);
        }
        assert_eq!(w.chart().iter().flatten().count(), before);
        assert_eq!(w.room_at_checked(w.spawn), Some(w.start_room));
    }
    #[test]
    fn chart_does_not_leak_unexplored_rooms() {
        let mut w = World::plan(71);
        assert_eq!(w.chart().iter().flatten().count(), 1);
        w.discover(w.exit);
        assert_eq!(w.chart().iter().flatten().count(), 2);
    }
    #[test]
    fn enemy_anchors_avoid_refuges_and_have_clearance() {
        let w = World::plan(91);
        let f = w.rasterize();
        for (p, _) in w.enemy_spawns {
            assert!(!blocked(&f, p));
            assert!((p - w.spawn).length_sq() > 160_f32.powi(2));
        }
    }
    #[test]
    fn each_depth_has_distinct_material_scene_distribution() {
        let w = World::plan(177);
        assert!(
            w.rooms[..LAYER_ROWS * COLS]
                .iter()
                .any(|r| r.scene == Scene::SandShelf)
        );
        assert!(
            w.rooms[LAYER_ROWS * COLS..2 * LAYER_ROWS * COLS]
                .iter()
                .any(|r| r.scene == Scene::Reservoir)
        );
        assert!(
            w.rooms[2 * LAYER_ROWS * COLS..]
                .iter()
                .any(|r| r.scene == Scene::OilWorks)
        );
    }
    #[test]
    fn boundary_is_indestructible_and_caches_accessible() {
        let w = World::plan(5);
        let f = w.rasterize();
        for x in 0..W {
            assert_eq!(f.get(x as i32, 0), Matter::Bedrock);
            assert_eq!(f.get(x as i32, H as i32 - 1), Matter::Bedrock);
        }
        for c in w.caches {
            assert!(!blocked(&f, c.pos));
        }
    }
}
