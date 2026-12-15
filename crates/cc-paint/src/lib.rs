//! Drawing with dots. A dot is a number; what it looks like, others know.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    /// Row by row.
    pub dots: Vec<u8>,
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
}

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
        Picture { width, height, dots }
    }

    fn at(&self, (x, y): Point) -> Option<usize> {
        ((0..self.width as i32).contains(&x) && (0..self.height as i32).contains(&y)).then(|| y as usize * self.width + x as usize)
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
        }
    }

    /// Bresenham's.
    fn line(&mut self, a: Point, b: Point, dot: u8) {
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
