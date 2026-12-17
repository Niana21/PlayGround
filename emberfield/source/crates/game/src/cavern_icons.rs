//! Runtime-generated pixel icons for the touch dock. Each glyph is a small
//! nearest-sampled RGBA texture tinted through ImageNode; the shared plate is
//! a rounded vertical gradient used as the face of every dock button.
use super::*;
use bevy::image::Image;
use std::sync::OnceLock;

const S: usize = 13;
const PLATE: usize = 24;

#[derive(Resource, Clone)]
pub(super) struct Icons {
    pub wand: [Handle<Image>; 3],
    pub chart: Handle<Image>,
    pub runes: Handle<Image>,
    pub menu: Handle<Image>,
    pub kick: Handle<Image>,
    pub probe: Handle<Image>,
    pub fill: Handle<Image>,
    pub pour: Handle<Image>,
    pub plate: Handle<Image>,
}

struct Grid {
    px: Vec<[u8; 4]>,
    size: usize,
}

impl Grid {
    fn new(size: usize) -> Self {
        Self {
            px: vec![[0, 0, 0, 0]; size * size],
            size,
        }
    }
    fn set(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.size as i32 || y >= self.size as i32 {
            return;
        }
        self.px[y as usize * self.size + x as usize] = c;
    }
    fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 4]) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, c);
            }
        }
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 4]) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.set(
                (x0 as f32 + (x1 - x0) as f32 * t).round() as i32,
                (y0 as f32 + (y1 - y0) as f32 * t).round() as i32,
                c,
            );
        }
    }
    fn orb(&mut self, cx: i32, cy: i32, r: i32, c: [u8; 4]) {
        for y in (cy - r - 1)..=(cy + r + 1) {
            for x in (cx - r - 1)..=(cx + r + 1) {
                let d = ((x - cx) * (x - cx) + (y - cy) * (y - cy)) as f32;
                if d <= (r * r) as f32 {
                    self.set(x, y, c);
                } else if d <= ((r + 1) * (r + 1)) as f32 {
                    let mut faded = c;
                    faded[3] /= 3;
                    self.set(x, y, faded);
                }
            }
        }
    }
    fn image(&self) -> Image {
        let mut data = Vec::with_capacity(self.px.len() * 4);
        for c in &self.px {
            data.extend_from_slice(c);
        }
        let mut image = Image::new(
            Extent3d {
                width: self.size as u32,
                height: self.size as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::nearest();
        image
    }
}

const WOOD: [u8; 4] = [122, 87, 58, 255];
const WOOD_DK: [u8; 4] = [82, 57, 38, 255];
const INK: [u8; 4] = [20, 28, 32, 255];
const PAPER: [u8; 4] = [196, 186, 148, 255];
const STONE: [u8; 4] = [138, 148, 142, 255];
const SILVER: [u8; 4] = [205, 214, 208, 255];
const WATER: [u8; 4] = [96, 156, 196, 255];
const WATER_DK: [u8; 4] = [58, 108, 152, 255];

fn wand_grid(orb: [u8; 4], curl: bool) -> Grid {
    let mut g = Grid::new(S);
    for i in 0..8 {
        let x = 2 + i;
        let y = 11 - i;
        g.set(x, y, WOOD);
        g.set(x + 1, y, WOOD_DK);
    }
    g.orb(11, 2, 2, orb);
    g.set(11, 2, [255, 255, 255, 255]);
    if curl {
        g.line(4, 9, 6, 9, WOOD_DK);
        g.line(6, 9, 6, 7, WOOD_DK);
    } else {
        g.set(5, 8, WOOD_DK);
        g.set(5, 7, WOOD_DK);
    }
    g
}

fn chart_grid() -> Grid {
    let mut g = Grid::new(S);
    g.rect(1, 2, 11, 10, PAPER);
    g.rect(1, 2, 11, 2, INK);
    g.rect(1, 10, 11, 10, INK);
    g.set(1, 2, INK);
    g.set(11, 2, INK);
    g.set(1, 10, INK);
    g.set(11, 10, INK);
    g.rect(5, 3, 5, 9, [150, 140, 108, 255]);
    g.rect(9, 3, 9, 9, [150, 140, 108, 255]);
    g.rect(2, 6, 4, 7, [106, 148, 120, 255]);
    g.rect(6, 4, 8, 5, [106, 148, 120, 255]);
    g.set(10, 8, [176, 84, 66, 255]);
    g
}

fn runes_grid() -> Grid {
    let mut g = Grid::new(S);
    g.rect(3, 2, 9, 11, STONE);
    g.rect(3, 2, 9, 2, [170, 180, 172, 255]);
    g.rect(3, 11, 9, 11, INK);
    g.set(3, 2, INK);
    g.set(9, 2, INK);
    let glyph = SILVER;
    g.line(6, 4, 6, 10, glyph);
    g.line(6, 5, 8, 4, glyph);
    g.line(6, 8, 8, 7, glyph);
    g
}

fn menu_grid() -> Grid {
    let mut g = Grid::new(S);
    for (i, w) in [10usize, 8, 6].iter().enumerate() {
        let y = 3 + i * 3;
        g.rect(2, y as i32, (2 + w) as i32, y as i32, SILVER);
        g.rect(
            2,
            (y + 1) as i32,
            (2 + w) as i32,
            (y + 1) as i32,
            [120, 132, 126, 255],
        );
    }
    g
}

fn kick_grid() -> Grid {
    let mut g = Grid::new(S);
    g.line(3, 6, 9, 6, SILVER);
    g.line(8, 3, 11, 6, SILVER);
    g.line(8, 9, 11, 6, SILVER);
    g.set(2, 4, [120, 132, 126, 255]);
    g.set(1, 6, [120, 132, 126, 255]);
    g.set(2, 8, [120, 132, 126, 255]);
    g
}

fn probe_grid() -> Grid {
    let mut g = Grid::new(S);
    g.rect(5, 1, 7, 2, SILVER);
    for y in 2..11 {
        let w = (y - 1) / 2;
        g.rect(5 - w, y, 7 + w, y, [200, 208, 204, 90]);
    }
    g.rect(4, 9, 8, 10, WATER);
    g.rect(5, 8, 7, 8, WATER_DK);
    g.orb(10, 10, 1, [238, 220, 130, 255]);
    g
}

fn flask_grid(out: bool) -> Grid {
    let mut g = Grid::new(S);
    g.rect(4, 2, 8, 3, SILVER);
    for y in 4..11 {
        let w = (y - 3) / 2;
        g.rect(4 - w, y, 8 + w, y, [200, 208, 204, 90]);
    }
    g.rect(3, 9, 9, 10, WATER);
    if out {
        g.set(2, 5, WATER);
        g.set(1, 7, WATER);
        g.set(2, 9, WATER);
    } else {
        g.set(6, 0, WATER);
        g.set(6, 1, WATER);
        g.orb(10, 1, 1, [238, 220, 130, 255]);
    }
    g
}

fn plate_grid() -> Grid {
    let mut g = Grid::new(PLATE);
    let n = PLATE as i32;
    for y in 0..n {
        for x in 0..n {
            let dx = (x - (n - 1) / 2).abs();
            let dy = (y - (n - 1) / 2).abs();
            let (edge, radius) = (7, 4);
            if dx > edge && dy > edge && (dx - edge) + (dy - edge) > radius {
                continue;
            }
            let t = y as f32 / (n - 1) as f32;
            let mut a = (235. - t * 120.) as u8;
            if x == 0 || y == 0 || x == n - 1 || y == n - 1 {
                a /= 2;
            }
            let shade = if y < 2 {
                255u8
            } else if y >= n - 2 {
                170
            } else {
                210
            };
            g.set(x, y, [shade, shade, shade, a]);
        }
    }
    g
}

pub(super) fn setup(images: &mut Assets<Image>) -> Icons {
    static WAND_ORBS: OnceLock<[[u8; 4]; 3]> = OnceLock::new();
    let orbs = WAND_ORBS.get_or_init(|| {
        [
            [163, 204, 175, 255],
            [224, 151, 91, 255],
            [187, 152, 188, 255],
        ]
    });
    let plate = images.add(plate_grid().image());
    Icons {
        wand: [
            images.add(wand_grid(orbs[0], false).image()),
            images.add(wand_grid(orbs[1], true).image()),
            images.add(wand_grid(orbs[2], false).image()),
        ],
        chart: images.add(chart_grid().image()),
        runes: images.add(runes_grid().image()),
        menu: images.add(menu_grid().image()),
        kick: images.add(kick_grid().image()),
        probe: images.add(probe_grid().image()),
        fill: images.add(flask_grid(false).image()),
        pour: images.add(flask_grid(true).image()),
        plate,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_visible_opaque_pixels() {
        for g in [
            wand_grid([163, 204, 175, 255], false),
            wand_grid([224, 151, 91, 255], true),
            chart_grid(),
            runes_grid(),
            menu_grid(),
            kick_grid(),
            probe_grid(),
            flask_grid(false),
            flask_grid(true),
        ] {
            assert!(g.px.iter().filter(|c| c[3] == 255).count() > 8);
            assert!(
                g.px.iter()
                    .all(|c| c[3] != 255 || c[0] as u32 + c[1] as u32 + c[2] as u32 > 0)
            );
        }
        let p = plate_grid();
        assert!(p.px.iter().filter(|c| c[3] > 0).count() > 300);
        assert!(p.px.iter().filter(|c| c[3] == 0).count() > 20);
    }

    #[test]
    fn wand_variants_differ_and_keep_their_orb_color() {
        let a = wand_grid([163, 204, 175, 255], false);
        let b = wand_grid([224, 151, 91, 255], true);
        assert_ne!(a.px, b.px);
        assert!(a.px.contains(&[163, 204, 175, 255]));
        assert!(b.px.contains(&[224, 151, 91, 255]));
    }
}
