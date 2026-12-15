//! Drawing with dots. A dot is a number; what it looks like, others know.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    /// Row by row.
    pub dots: Vec<u8>,
    /// What goes out on one side comes in on the other: for tiles without seams.
    pub wrap: bool,
}

pub type Point = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tool {
    /// All points, joined by lines.
    Pencil,
    /// The others take the first point and the last one.
    Line,
    Rectangle,
    Box,
    Ellipse,
    Disc,
    /// From the last point on.
    Fill,
    /// From the first point to the last, bent through the middle one.
    Curve,
    /// Each point a corner; the last one is joined to the first.
    Polygon,
    FilledPolygon,
}

/// How a gradient runs through the area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Shape {
    /// Along the line from the first point to the second.
    Linear,
    /// Around the first point, out to the second.
    Radial,
    /// From the area's edge into its middle.
    Contour,
}

/// How a gradient mixes the colours next to each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Dither {
    /// Bands.
    None,
    /// Ordered, 4 x 4.
    #[default]
    Bayer,
    /// Every other dot, only halfway between two colours.
    Checker,
    FloydSteinberg,
    Atkinson,
}

/// A gradient in the area that has the colour of the first point there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gradient {
    pub shape: Shape,
    pub from: Point,
    pub to: Point,
    /// The dots, from the beginning to the end.
    pub ramp: Vec<u8>,
    pub dither: Dither,
    /// How many times a dot is as wide as high.
    pub wide: usize,
}

/// Bayer's 4 x 4, as thresholds from 0 to 1.
const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Turn {
    FlipHorizontally,
    FlipVertically,
    /// One dot; what goes out on one side comes in on the other.
    Left,
    Right,
    Up,
    Down,
    /// A quarter, clockwise, around the middle.
    Quarter,
    Clear,
}

impl Picture {
    pub fn new(width: usize, dots: Vec<u8>) -> Picture {
        let height = dots.len().checked_div(width).unwrap_or(0);
        Picture { width, height, dots, wrap: false }
    }

    pub fn wrapping(mut self, on: bool) -> Picture {
        self.wrap = on;
        self
    }

    fn at(&self, (x, y): Point) -> Option<usize> {
        let (w, h) = (self.width as i32, self.height as i32);
        let (x, y) = if self.wrap && w > 0 && h > 0 { (x.rem_euclid(w), y.rem_euclid(h)) } else { (x, y) };
        ((0..w).contains(&x) && (0..h).contains(&y)).then(|| y as usize * self.width + x as usize)
    }

    pub fn get(&self, p: Point) -> Option<u8> {
        self.at(p).map(|i| self.dots[i])
    }

    /// Outside of the picture: nothing happens.
    pub fn set(&mut self, p: Point, dot: u8) {
        if let Some(i) = self.at(p) {
            self.dots[i] = dot;
        }
    }

    pub fn draw(&mut self, tool: Tool, points: &[Point], dot: u8) {
        let (Some(&a), Some(&b)) = (points.first(), points.last()) else { return };
        match tool {
            Tool::Pencil => {
                self.set(a, dot);
                points.windows(2).for_each(|w| self.line(w[0], w[1], dot));
            }
            Tool::Line => self.line(a, b, dot),
            Tool::Rectangle | Tool::Box => {
                let (left, right, top, bottom) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
                for y in top..=bottom {
                    for x in left..=right {
                        if tool == Tool::Box || x == left || x == right || y == top || y == bottom {
                            self.set((x, y), dot);
                        }
                    }
                }
            }
            Tool::Ellipse | Tool::Disc => self.ellipse(a, b, dot, tool == Tool::Disc),
            Tool::Fill => self.fill(b, dot),
            Tool::Curve => {
                let m = points[points.len() / 2];
                let pts = curve(a, m, b);
                self.set(a, dot);
                pts.windows(2).for_each(|w| self.line(w[0], w[1], dot));
            }
            Tool::Polygon | Tool::FilledPolygon => {
                if tool == Tool::FilledPolygon {
                    self.polygon(points, dot);
                }
                self.set(a, dot);
                points.windows(2).for_each(|w| self.line(w[0], w[1], dot));
                self.line(b, a, dot);
            }
        }
    }

    /// Inside of the corners, by the even-odd rule, through the middle of each dot.
    fn polygon(&mut self, corners: &[Point], dot: u8) {
        let (Some(top), Some(bottom)) = (corners.iter().map(|p| p.1).min(), corners.iter().map(|p| p.1).max()) else { return };
        for y in top..=bottom {
            let fy = y as f64 + 0.5;
            let mut xs: Vec<f64> = (0..corners.len())
                .filter_map(|i| {
                    let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
                    let (ay, by) = (a.1 as f64 + 0.5, b.1 as f64 + 0.5);
                    ((ay <= fy) != (by <= fy)).then(|| a.0 as f64 + 0.5 + (fy - ay) / (by - ay) * (b.0 - a.0) as f64)
                })
                .collect();
            xs.sort_by(f64::total_cmp);
            for pair in xs.chunks(2) {
                if let [l, r] = pair {
                    for x in (l - 0.5).ceil() as i32..=(r - 0.5).floor() as i32 {
                        self.set((x, y), dot);
                    }
                }
            }
        }
    }

    /// The dots of the area that has the colour of `from`, connected by their sides. Empty outside.
    fn area(&self, from: Point) -> Vec<bool> {
        let mut inside = vec![false; self.dots.len()];
        let Some(old) = self.get(from) else { return inside };
        let mut next = vec![from];
        while let Some((x, y)) = next.pop() {
            let Some(i) = self.at((x, y)) else { continue };
            if inside[i] || self.dots[i] != old {
                continue;
            }
            inside[i] = true;
            next.extend([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
        }
        inside
    }

    /// Fills an area with a gradient of the ramp's dots, dithered between neighbours.
    pub fn gradient(&mut self, g: &Gradient) {
        let n = g.ramp.len();
        if n == 0 {
            return;
        }
        let inside = self.area(g.from);
        let (w, wide) = (self.width, g.wide.max(1) as f32);
        // Where each dot is between 0 and 1; in square dots, so that circles are round.
        let place = |i: usize| ((i % w) as f32 * wide + wide / 2.0, (i / w) as f32 + 0.5);
        let from = (g.from.0 as f32 * wide + wide / 2.0, g.from.1 as f32 + 0.5);
        let to = (g.to.0 as f32 * wide + wide / 2.0, g.to.1 as f32 + 0.5);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let depth = if g.shape == Shape::Contour { self.depth(&inside, wide) } else { vec![] };
        let deepest = depth.iter().copied().fold(1.0f32, f32::max);
        let t: Vec<f32> = (0..self.dots.len())
            .map(|i| {
                if !inside[i] {
                    return 0.0;
                }
                let (x, y) = place(i);
                let v = match g.shape {
                    Shape::Linear => ((x - from.0) * dx + (y - from.1) * dy) / (length * length),
                    Shape::Radial => ((x - from.0).powi(2) + (y - from.1).powi(2)).sqrt() / length,
                    Shape::Contour => (depth[i] - 1.0) / (deepest - 1.0).max(1.0),
                };
                v.clamp(0.0, 1.0) * (n - 1) as f32
            })
            .collect();
        let mut error = vec![0.0f32; self.dots.len()];
        for i in 0..self.dots.len() {
            if !inside[i] {
                continue;
            }
            let (x, y) = (i % w, i / w);
            let v = t[i];
            let k = match g.dither {
                Dither::None => v.round(),
                Dither::Bayer => (v + (BAYER[y % 4][x % 4] + 0.5) / 16.0 - 0.5).round(),
                Dither::Checker => {
                    let f = v - v.floor();
                    let half = (x + y) % 2 == 0;
                    v.floor()
                        + if f < 0.25 {
                            0.0
                        } else if f >= 0.75 || half {
                            1.0
                        } else {
                            0.0
                        }
                }
                Dither::FloydSteinberg | Dither::Atkinson => {
                    let want = v + error[i];
                    let k = want.round().clamp(0.0, (n - 1) as f32);
                    let e = want - k;
                    let spread: &[(i32, i32, f32)] = if g.dither == Dither::FloydSteinberg {
                        &[(1, 0, 7.0 / 16.0), (-1, 1, 3.0 / 16.0), (0, 1, 5.0 / 16.0), (1, 1, 1.0 / 16.0)]
                    } else {
                        &[(1, 0, 0.125), (2, 0, 0.125), (-1, 1, 0.125), (0, 1, 0.125), (1, 1, 0.125), (0, 2, 0.125)]
                    };
                    for (sx, sy, part) in spread {
                        let (nx, ny) = (x as i32 + sx, y as i32 + sy);
                        if (0..w as i32).contains(&nx) && (ny as usize) < self.height {
                            let j = ny as usize * w + nx as usize;
                            if inside[j] {
                                error[j] += e * part;
                            }
                        }
                    }
                    k
                }
            };
            self.dots[i] = g.ramp[k.clamp(0.0, (n - 1) as f32) as usize];
        }
    }

    /// How far each dot of the area is from its edge, in square dots: 1 next to it.
    fn depth(&self, inside: &[bool], wide: f32) -> Vec<f32> {
        let (w, h) = (self.width, self.height);
        let mut d: Vec<f32> = inside.iter().map(|i| if *i { f32::MAX } else { 0.0 }).collect();
        let diagonal = (wide * wide + 1.0).sqrt();
        // Two passes of a chamfer distance: down and right, then up and left.
        for pass in 0..2 {
            for k in 0..w * h {
                let i = if pass == 0 { k } else { w * h - 1 - k };
                if !inside[i] {
                    continue;
                }
                let (x, y) = ((i % w) as i32, (i / w) as i32);
                let s = if pass == 0 { -1 } else { 1 };
                let mut best = d[i];
                for (ox, oy, cost) in [(s, 0, wide), (0, s, 1.0), (s, s, diagonal), (-s, s, diagonal)] {
                    let (nx, ny) = (x + ox, y + oy);
                    // The picture's border is an edge, too.
                    let there = if (0..w as i32).contains(&nx) && (0..h as i32).contains(&ny) { d[ny as usize * w + nx as usize] } else { 0.0 };
                    best = best.min(there + cost);
                }
                d[i] = best;
            }
        }
        d
    }

    /// Bresenham's.
    pub fn line(&mut self, a: Point, b: Point, dot: u8) {
        let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
        let (sx, sy) = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
        let (mut p, mut e) = (a, dx + dy);
        loop {
            self.set(p, dot);
            if p == b {
                return;
            }
            let twice = 2 * e;
            if twice >= dy {
                e += dy;
                p.0 += sx;
            }
            if twice <= dx {
                e += dx;
                p.1 += sy;
            }
        }
    }

    /// Inside of the rectangle between two corners. Each side is looked at from both
    /// directions, so there are no holes in flat or steep parts.
    fn ellipse(&mut self, a: Point, b: Point, dot: u8, filled: bool) {
        let (left, right, top, bottom) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
        let (rx, ry) = ((right - left + 1) as f64 / 2.0, (bottom - top + 1) as f64 / 2.0);
        // How far in from the edge the ellipse begins, `i` dots along a side of 2 * r.
        let inset = |i: i32, along: f64, across: f64| {
            let t = (i as f64 + 0.5) / along - 1.0;
            (across * (1.0 - (1.0 - t * t).max(0.0).sqrt())).round().min(across.ceil() - 1.0) as i32
        };
        for y in top..=bottom {
            let i = inset(y - top, ry, rx);
            if filled {
                (left + i..=right - i).for_each(|x| self.set((x, y), dot));
            } else {
                self.set((left + i, y), dot);
                self.set((right - i, y), dot);
            }
        }
        if !filled {
            for x in left..=right {
                let i = inset(x - left, rx, ry);
                self.set((x, top + i), dot);
                self.set((x, bottom - i), dot);
            }
        }
    }

    fn fill(&mut self, from: Point, dot: u8) {
        let Some(old) = self.get(from).filter(|d| *d != dot) else { return };
        let mut next = vec![from];
        while let Some((x, y)) = next.pop() {
            if self.get((x, y)) == Some(old) {
                self.set((x, y), dot);
                next.extend([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
            }
        }
    }

    /// Dots by chance around each point, inside a circle of `radius` small dots. `wide`: how many
    /// times a dot is as wide as high. The same `seed` gives the same dots.
    pub fn spray(&mut self, points: &[Point], radius: i32, wide: usize, seed: u32, dot: u8) {
        let mut state = seed.wrapping_mul(2_654_435_761).max(1);
        let mut next = move || {
            // Marsaglia's xorshift.
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        let r = radius.max(1);
        let wide = wide.max(1) as i32;
        let many = (r * r / (2 * wide)).max(1);
        for &(x, y) in points {
            for _ in 0..many {
                let (dx, dy) = ((next() % (2 * r as u32 + 1)) as i32 - r, (next() % (2 * r as u32 + 1)) as i32 - r);
                if dx * dx + dy * dy <= r * r {
                    self.set((x + dx / wide, y + dy), dot);
                }
            }
        }
    }

    /// `wide`: how many times a dot is as wide as high.
    pub fn turn(&mut self, turn: Turn, wide: usize) {
        let (w, h) = (self.width as i32, self.height as i32);
        let old = self.clone();
        let wide = wide.max(1) as i32;
        for y in 0..h {
            for x in 0..w {
                let from = match turn {
                    Turn::FlipHorizontally => (w - 1 - x, y),
                    Turn::FlipVertically => (x, h - 1 - y),
                    Turn::Left => ((x + 1) % w, y),
                    Turn::Right => ((x + w - 1) % w, y),
                    Turn::Up => (x, (y + 1) % h),
                    Turn::Down => (x, (y + h - 1) % h),
                    // In small square dots, doubled so that the middle is a whole number.
                    Turn::Quarter => {
                        let (cx, cy) = (2 * x * wide + wide - w * wide, 2 * y + 1 - h);
                        ((cy + w * wide).div_euclid(2 * wide), (h - cx).div_euclid(2))
                    }
                    Turn::Clear => (-1, -1),
                };
                self.set((x, y), old.get(from).unwrap_or(0));
            }
        }
    }
}

/// A quadratic curve from `a` to `b` that goes through `m` halfway, as points close enough to join by lines.
fn curve(a: Point, m: Point, b: Point) -> Vec<Point> {
    let f = |p: Point| (p.0 as f64, p.1 as f64);
    let (a, m, b) = (f(a), f(m), f(b));
    // The control point that makes the curve go through m.
    let c = (2.0 * m.0 - (a.0 + b.0) / 2.0, 2.0 * m.1 - (a.1 + b.1) / 2.0);
    let steps = ((a.0 - c.0).abs() + (a.1 - c.1).abs() + (c.0 - b.0).abs() + (c.1 - b.1).abs()).ceil().max(1.0) as usize;
    let mut out: Vec<Point> = (0..=steps)
        .map(|i| {
            let t = i as f64 / steps as f64;
            let u = 1.0 - t;
            ((u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0).round() as i32, (u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1).round() as i32)
        })
        .collect();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(w: usize, h: usize, tool: Tool, points: &[Point]) -> String {
        let mut p = Picture::new(w, vec![0; w * h]);
        p.draw(tool, points, 1);
        text(&p)
    }

    fn text(p: &Picture) -> String {
        p.dots.chunks(p.width).map(|r| r.iter().map(|d| if *d == 0 { '.' } else { '#' }).collect::<String>()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn shapes() {
        assert_eq!(draw(4, 2, Tool::Line, &[(0, 0), (3, 1)]), "##.. ..##");
        assert_eq!(draw(4, 3, Tool::Pencil, &[(0, 0), (0, 2), (3, 2)]), "#... #... ####");
        assert_eq!(draw(4, 3, Tool::Rectangle, &[(3, 2), (0, 0)]), "#### #..# ####");
        assert_eq!(draw(3, 2, Tool::Box, &[(1, 0), (9, 9)]), ".## .##");
        assert_eq!(draw(6, 6, Tool::Ellipse, &[(0, 0), (5, 5)]), ".####. #....# #....# #....# #....# .####.");
        assert_eq!(draw(5, 5, Tool::Disc, &[(0, 0), (4, 4)]), ".###. ##### ##### ##### .###.");
        assert_eq!(draw(3, 1, Tool::Ellipse, &[(0, 0), (2, 0)]), "###");
        assert_eq!(draw(3, 3, Tool::Disc, &[(1, 1), (1, 1)]), "... .#. ...");
        assert_eq!(draw(3, 1, Tool::Line, &[(-2, 0), (1, 0)]), "##.", "outside is cut off");
    }

    #[test]
    fn curves_and_polygons() {
        // Through the middle point: an arc, not a line.
        assert_eq!(draw(5, 3, Tool::Curve, &[(0, 2), (2, 0), (4, 2)]), ".###. ##.## #...#");
        let c = curve((0, 20), (10, 0), (20, 20));
        assert!(c.contains(&(0, 20)) && c.contains(&(10, 0)) && c.contains(&(20, 20)));
        assert!(c.windows(2).all(|w| (w[0].0 - w[1].0).abs() <= 1 && (w[0].1 - w[1].1).abs() <= 1), "no gaps: {c:?}");
        // A straight curve is a line.
        assert_eq!(draw(4, 1, Tool::Curve, &[(0, 0), (1, 0), (3, 0)]), "####");
        assert_eq!(draw(4, 4, Tool::Polygon, &[(0, 0), (3, 0), (3, 3), (0, 3)]), "#### #..# #..# ####");
        assert_eq!(draw(5, 3, Tool::Polygon, &[(0, 2), (2, 0), (4, 2)]), "..#.. .#.#. #####");
        assert_eq!(draw(5, 3, Tool::FilledPolygon, &[(0, 2), (2, 0), (4, 2)]), "..#.. .###. #####");
        // A star with a hole in its middle: the even-odd rule.
        let mut star = Picture::new(21, vec![0; 21 * 21]);
        star.draw(Tool::FilledPolygon, &[(10, 0), (16, 20), (0, 7), (20, 7), (4, 20)], 1);
        assert_eq!((star.get((10, 11)), star.get((10, 3)), star.get((3, 8))), (Some(0), Some(1), Some(1)), "{}", text(&star));
    }

    #[test]
    fn wrapping_has_no_seams() {
        let mut p = Picture::new(4, vec![0; 8]).wrapping(true);
        p.draw(Tool::Line, &[(2, 0), (5, 0)], 1);
        p.set((-1, -1), 2);
        assert_eq!(p.dots, [1, 1, 1, 1, 0, 0, 0, 2]);
    }

    fn ramp(shape: Shape, dither: Dither, w: usize, h: usize, from: Point, to: Point) -> Picture {
        let mut p = Picture::new(w, vec![9; w * h]);
        p.gradient(&Gradient { shape, from, to, ramp: vec![0, 1, 2, 3], dither, wide: 1 });
        p
    }

    #[test]
    fn gradients() {
        // Bands from the first colour to the last, along the line.
        let p = ramp(Shape::Linear, Dither::None, 8, 1, (0, 0), (7, 0));
        assert_eq!(p.dots, [0, 0, 1, 1, 2, 2, 3, 3]);
        // Before the first point and after the second: the ends.
        let p = ramp(Shape::Linear, Dither::None, 8, 1, (2, 0), (5, 0));
        assert_eq!((p.dots[0], p.dots[7]), (0, 3));
        // Radial: the middle has the first colour, the corners the last.
        let p = ramp(Shape::Radial, Dither::None, 9, 9, (4, 4), (8, 4));
        assert_eq!((p.dots[4 * 9 + 4], p.dots[0], p.dots[4 * 9 + 6]), (0, 3, 2));
        // Contour: the edge the first, the middle the last.
        let p = ramp(Shape::Contour, Dither::None, 9, 9, (4, 4), (4, 4));
        assert_eq!((p.dots[0], p.dots[4 * 9 + 4]), (0, 3));
        // Only the area of the first point's colour.
        let mut p = Picture::new(4, vec![9, 9, 5, 9]);
        p.gradient(&Gradient { shape: Shape::Linear, from: (0, 0), to: (3, 0), ramp: vec![0, 1], dither: Dither::None, wide: 1 });
        assert_eq!(p.dots, [0, 0, 5, 9]);
    }

    #[test]
    fn dithers_mix_neighbours() {
        // Halfway between two colours: half of the dots each, in a pattern, for every dither.
        for dither in [Dither::Bayer, Dither::Checker, Dither::FloydSteinberg, Dither::Atkinson] {
            let mut p = Picture::new(16, vec![9; 256]);
            p.gradient(&Gradient { shape: Shape::Linear, from: (0, 0), to: (0, 15), ramp: vec![0, 1, 2], dither, wide: 1 });
            // Line 4 is a little below a third, line 7 near the middle: there, 1 and 2 or 0 and 1 mix.
            let line = |y: usize| &p.dots[y * 16..(y + 1) * 16];
            let ones = |y: usize| line(y).iter().filter(|d| **d == 1).count();
            assert!(line(0).iter().all(|d| *d == 0) && line(15).iter().all(|d| *d == 2), "{dither:?}: {:?}", p.dots);
            assert!(line(7).contains(&1), "{dither:?}");
            assert!((4..=12).contains(&(16 - ones(11))) || dither == Dither::Checker, "{dither:?}: line 11 {:?}", line(11));
            if dither == Dither::Checker {
                // Only 1 and 2 next to each other every other dot, or one of them alone.
                assert!(line(11).windows(2).all(|w| w[0] != w[1]) || line(11).iter().all(|d| *d == line(11)[0]), "{:?}", line(11));
            }
        }
        // Ordered dithers give the same dots each time; it stays one area.
        let a = ramp(Shape::Radial, Dither::Bayer, 20, 20, (3, 3), (19, 19));
        assert_eq!(a, ramp(Shape::Radial, Dither::Bayer, 20, 20, (3, 3), (19, 19)));
    }

    #[test]
    fn spraying_stays_near_and_is_the_same_each_time() {
        let mut a = Picture::new(40, vec![0; 1600]);
        a.spray(&[(20, 20)], 5, 1, 7, 1);
        let set: Vec<usize> = (0..1600).filter(|i| a.dots[*i] == 1).collect();
        assert!(!set.is_empty() && set.iter().all(|i| (i % 40).abs_diff(20) <= 5 && (i / 40).abs_diff(20) <= 5), "{set:?}");
        let mut b = Picture::new(40, vec![0; 1600]);
        b.spray(&[(20, 20)], 5, 1, 7, 1);
        assert_eq!(a, b);
        b.spray(&[(20, 20)], 5, 1, 8, 2);
        assert_ne!(a, b);
    }

    #[test]
    fn filling_stops_at_lines() {
        let mut p = Picture::new(5, vec![0, 0, 1, 0, 0, 0, 0, 1, 0, 0]);
        p.draw(Tool::Fill, &[(0, 1)], 2);
        assert_eq!(p.dots, [2, 2, 1, 0, 0, 2, 2, 1, 0, 0]);
        let same = p.clone();
        p.draw(Tool::Fill, &[(0, 0)], 2);
        p.draw(Tool::Fill, &[(9, 9)], 2);
        assert_eq!(p, same);
    }

    #[test]
    fn turns_and_back() {
        let first = Picture::new(4, vec![1, 2, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for (a, b) in
            [(Turn::FlipHorizontally, Turn::FlipHorizontally), (Turn::FlipVertically, Turn::FlipVertically), (Turn::Left, Turn::Right), (Turn::Up, Turn::Down)]
        {
            let mut p = first.clone();
            p.turn(a, 1);
            assert_ne!(p, first);
            p.turn(b, 1);
            assert_eq!(p, first);
        }
        let mut p = first.clone();
        p.turn(Turn::Quarter, 1);
        assert_eq!(p.dots, [0, 0, 0, 1, 0, 0, 3, 2, 0, 0, 0, 0, 0, 0, 0, 0]);
        (0..3).for_each(|_| p.turn(Turn::Quarter, 1));
        assert_eq!(p, first);
        p.turn(Turn::Clear, 1);
        assert!(p.dots.iter().all(|d| *d == 0));
    }

    #[test]
    fn wide_dots_turn_as_the_eye_sees_them() {
        // A flat bar, 4 wide dots = 8 small ones, becomes an upright one: 1 wide dot, 8 high.
        let mut p = Picture::new(12, vec![0; 12 * 21]);
        p.draw(Tool::Box, &[(4, 10), (7, 11)], 1);
        p.turn(Turn::Quarter, 2);
        let set: Vec<_> = (0..21).flat_map(|y| (0..12).map(move |x| (x, y))).filter(|at| p.get(*at) == Some(1)).collect();
        assert!(set.iter().all(|(x, _)| *x == set[0].0), "{set:?}");
        assert_eq!(set.len(), 8);
    }
}
