// What the debugger's tests run. The numbers in the tests are lines of this file.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    Left,
    Right,
}

#[derive(Clone, Copy)]
pub struct Player {
    x: u8,
    lives: u16,
    direction: Direction,
}

zero_page! {
    static TICKS: u8 = 0;
    static SCORE: u16 = 0;
}

static PLAYER: c64::mem::ZeroPage<Player> = c64::mem::ZeroPage::new(Player { x: 10, lives: 3, direction: Direction::Left });
static LINES: [Raster; 1] = [Raster::new(100, tick)];

unsafe extern "C" {
    fn double(n: u8) -> u8;
}

extern "C" fn tick() {
    TICKS.set(TICKS.get().wrapping_add(1));
}

#[inline(never)]
fn add_points(points: u8) -> u16 {
    let twice = unsafe { double(points) };
    let sum = SCORE.get().wrapping_add(twice as u16);
    SCORE.set(sum);
    sum
}

fn start() {
    irq::set_rasters(&LINES);
    vic::BORDER.write(Color::Black);
    let mut round = 0u8;
    loop {
        round = round.wrapping_add(1);
        let sum = add_points(round);
        let mut p = PLAYER.get();
        p.x = p.x.wrapping_add(2);
        p.direction = if p.x & 4 == 0 { Direction::Left } else { Direction::Right };
        PLAYER.set(p);
        vic::BORDER.write(Color::from_nibble(sum as u8));
        vic::wait_frames(1);
    }
}
