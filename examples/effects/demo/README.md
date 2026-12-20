# A demo

Three parts and one tune: colour bars in the border, a scroll text on a wave, and the end. The parts change on the
music's clock, and each one fades to black before the next begins. What makes a demo feel finished is the joins.

![What it shows](picture.png)

**What you learn here:** how `c64::demo` runs parts one after the other, each in five steps; how a part prepares
while the one before still shows; why the parts change on the music's clock and not on a count of frames; and how
colours fade to black in four steps.

## How it works

`c64::demo` runs a list of parts. A part has up to five steps, after the "effect linking framework" of Spindle, a
well-known framework of the demo scene:

| Step | When | What it may do |
|---|---|---|
| `prepare` | while the part before still shows | build tables, fill memory that the part on the screen doesn't use; no VIC registers |
| `start` | at the switch, with interrupts blocked | VIC registers, colours, the raster table: everything the part before may have left |
| `run` | again and again while the part shows | draw in the main program (here: the wave) |
| `fade` | after the part's end, until it returns true | darker colours, step by step (`demo::darker`) |
| `stop` | before the next part starts | give back what the part took, a timer or an NMI (none here) |

Each part shows `Until` something: `Until::Music(200)` is the tune's moment 200, 4 seconds in. The music keeps its
own clock (`sound::music_time`): the player's interrupt counts it, 50 moments a second, while a part prepares or
draws. A part that comes late gets less time, and the next one begins on its beat again.

![The three parts on the music's clock: what is seen, what the main program does, which raster table runs](pictures/show.svg)

The order is the trick. A part that only uses interrupts (the bars) leaves the main program free: the next part
prepares at once, while the bars show. A part that draws in `run` (the wave) says so with `runs()`, and the next
part prepares only after its fade.

## Timing

```text
moment    0 ─── the tune begins; part 1: 16 bars of 12 lines in the border, the screen off
             ░░░ part 2 prepares: the font, the band, the colours
moment  200 ─── the bars fade, 4 steps of 8 pictures; part 2 starts: the wave
moment 1000 ─── the wave fades while it goes on; part 3 starts: the end, for ever
```

![Part 1 as VICE shows it, the bars moving, and each colour's four steps to black](pictures/bars.svg)

## The program, piece by piece

### Part 1: the bars

```rust
mem::zero_page! {
    static BAR: u8 = 0;
    static PHASE: u8 = 0;
    static DIM: u8 = 0;
}
```

The bars' state, shared by the raster interrupts and the main program: the bar being shown, a count of pictures,
and how many steps darker. In the zero page, because the handlers run 17 times a picture and a zero-page byte is a
cycle faster.

```rust
fn bar_color(n: u8) -> Color {
    let mut c = GRADIENT[((n + (PHASE.get() >> 2)) & 15) as usize];
    for _ in 0..DIM.get() {
        c = demo::darker(c);
    }
    c
}
```

- Bar `n` shows the gradient's colour `n + PHASE / 4`: every 4 pictures each bar takes its lower neighbour's colour,
  and the colours move up a bar. 16 bars in 64 pictures, 1.28 seconds.
- `demo::darker` makes a colour one step darker; from any colour black is at most 4 steps away.

```rust
static BARS: [Raster; 17] = {
    let mut t = [Raster::new(56, first_bar); 17];
    let mut i = 1;
    while i < 16 {
        t[i] = Raster::new(56 + 12 * i as u16, next_bar);
        i += 1;
    }
    t[16] = Raster::new(56 + 12 * 16, end_bars);
    t
};
```

The raster table, made while compiling: `first_bar` at line 56 (it also adds 1 to `PHASE`), `next_bar` every 12
lines, and `end_bars` at line 248, which makes the border black until line 56 of the next picture. A colour every
12 lines needs no exact cycle: the handlers are Rust.

```rust
impl Part for Bars {
    fn start(&mut self) {
        irq::modify_control1(|c| c - Control1::DISPLAY_ON);
        DIM.set(0);
        irq::set_rasters(&BARS);
    }

    fn fade(&mut self) -> bool {
        vic::wait_frames(8);
        DIM.set(DIM.get() + 1);
        DIM.get() == 4
    }
}
```

- `start`: the screen off, so the border's colour fills the whole picture; then the raster table.
- `fade`: one step darker every 8 pictures. `demo::run` calls it until it says `true`, after 4 steps.
- No `prepare`, no `run`: the trait's own do nothing, and `runs()` says `false`.

### Part 2: the wave

```rust
const SCREEN: u16 = 0xC000;
const FONT: u16 = 0xC400;
const SET: u16 = 0xC800;
```

The wave's screen and the character set it draws into, in the VIC's bank 3, and between them the font: the C64's
letters with small ones, copied from the character ROM. Codes 32 to 90 are what the message needs.

```rust
fn prepare(&mut self, _: Option<&mut Loader>) {
    mem::copy_char_rom(mem::CharSet::LowerUpper, FONT);
    mem::fill(SET, 2048, 0);
    let mut dycp = fx::Dycp::new(SET, 6, FONT);
    mem::fill(SCREEN, 1000, 255);
    dycp.show(SCREEN, 8);
    self.dycp = Some(dycp);
    self.paint();
}
```

While the bars show, with the screen off:

- The font: 2 KB from the ROM. Its codes 128 to 255 land in the band's set, which is cleared after them.
- `fx::Dycp::new(SET, 6, FONT)`: a band of 6 rows that draws into `SET`, letters from `FONT`.
  [DYCP](../dycp/README.md) explains the band.
- The rest of the screen shows character 255, which the band never uses (it has 0 to 239): empty.
- `dycp.show(SCREEN, 8)`: the band's codes on the screen, rows 8 to 13.
- `paint`: the rainbow in the colour RAM, `dim` steps darker.

None of this touches the VIC's registers or memory the bars use: the VIC shows nothing but the border.

```rust
fn start(&mut self) {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    VideoLayout::text(SCREEN, SET).apply();
    vic::CONTROL2.write(Control2::empty());
    irq::modify_control1(|_| Control1::DISPLAY_ON | Control1::ROWS25 | Control1::from_bits_truncate(3));
    irq::set_rasters(&QUIET);
}
```

The switch: everything is ready, so the VIC only looks elsewhere. 38 columns, the screen on, 25 rows, vertical
scrolling 3, the C64's usual. A part sets all registers that matter: the part before may have left anything.
`QUIET` is one entry at line 251 that does nothing; with a table running, `irq::frames` counts.

```rust
fn run(&mut self) -> bool {
    let text: &[u8; 40] = LOOPED[self.first..self.first + 40].try_into().unwrap();
    fx::sample(&WAVE, self.phase.wrapping_sub(self.fine), 8, &mut self.heights);
    vic::wait_line(163);
    if let Some(d) = &mut self.dycp {
        d.draw(text, &self.heights);
    }
```

One picture of [DYCP](../dycp/README.md): 40 letters, 40 heights from the wave, drawn below the band (lines 115 to
162), done by line 54 of the next picture. `run` returns `false`: the music's moment 1000 ends the part.

```rust
fn fade(&mut self) -> bool {
    for _ in 0..8 {
        self.run();
    }
    self.dim += 1;
    self.paint();
    self.dim == 4
}
```

The letters go on while the rainbow darkens: 8 pictures, a step darker, 4 times.

### Part 3: the end

```rust
fn put(row: u16, column: u16, text: &str) {
    for (i, b) in text.bytes().enumerate() {
        let code = if b.is_ascii_lowercase() { b - 96 } else { b };
        mem::ram_write(0x0400 + 40 * row + column + i as u16, code);
    }
}
```

Text as screen codes of the set with small letters: there `a` to `z` are codes 1 to 26 (ASCII 97 to 122, less 96);
capitals, digits and signs keep their ASCII codes. End's `prepare` writes to the screen at `$0400` while the wave
fades: the VIC shows the one at `$C000`. Its `start` makes the colour RAM cyan and switches back to
`VideoLayout::START`, the layout every program starts with.

### All three

```rust
fn start() {
    vic::BORDER.write(Color::Black);
    assets::music::TITLE.play();
    irq::set_kernal_tick(false);
    let mut wave = Wave { dycp: None, heights: [0; 40], first: 0, fine: 0, phase: 0, dim: 0 };
    demo::run(
        &mut [
            demo::Step::new(&mut Bars, Until::Music(200)),
            demo::Step::new(&mut wave, Until::Music(1000)),
            demo::Step::new(&mut End, Until::Done),
        ],
        None,
    );
}
```

- `assets::music::TITLE.play()`: the tune from `assets/music.song.ron`; the IDE writes `src/assets.rs` from it. Its
  clock starts here.
- `irq::set_kernal_tick(false)`: the KERNAL's 60 Hz tick (keyboard, clock) would take time from the wave's drawing.
- `demo::run`: the parts in order. `Until::Done` with a part that has no `run`: for ever. `None`: no loader, nothing
  comes from the disk.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the order of the parts, the joins | Rust (`c64::demo`) | a few decisions a picture |
| the bars | Rust, in raster interrupts | a colour every 12 lines needs no exact cycle |
| the wave | the SDK's assembly (`fx::Dycp`, `fx::sample`) | see the example DYCP |
| the music and its clock | the player in 6502 assembly | 50 times a second, whatever the parts do |

After the SDK's example `little_demo`, without its loading from the disk. More in the SDK: `docs/effects/demo.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `demo::run(steps, loader)` | the parts in order, each step at its time |
| `demo::Step::new(part, until)` | a part and when it ends |
| `demo::Part`: `prepare`, `start`, `runs`, `run`, `fade`, `stop` | the five steps; all but `start` may be left out |
| `Until::Music(moment)`, `Until::Done` | until the tune's moment; for ever (or until `run` says so) |
| `demo::darker(color)` | a colour one step darker, at most 4 to black |
| `Raster::new(line, handler)`, `irq::set_rasters(table)` | a raster table, and switching to it |
| `irq::modify_control1`, `Control1::DISPLAY_ON` | the screen off and on, without disturbing the raster interrupt |
| `irq::set_kernal_tick(false)` | no KERNAL tick |
| `mem::zero_page!` | variables in the zero page |
| `mem::copy_char_rom(set, address)` | a copy of the character ROM |
| `mem::fill(address, length, value)`, `mem::ram_write(address, value)` | memory filled, a byte written |
| `fx::Dycp::new`, `show`, `draw` | the wave's band |
| `fx::sine(middle, amplitude)`, `fx::sample(table, angle, step, heights)` | the wave's table, 40 heights from it |
| `color_ram::write`, `screen::cell(column, row)` | a colour at a place of the screen |
| `VideoLayout::text(screen, set).apply()`, `VideoLayout::START` | the VIC's bank, screen and characters |
| `vic::set_scroll_x`, `vic::wait_line`, `vic::wait_frames` | fine scrolling, waiting for a line, for pictures |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

Memory is what a demo runs out of first.

| Address | What |
|---|---|
| `$0400`–`$07E7` | the end's screen |
| below `$A000` | the program, built with `small = true`: it must end where the tune begins |
| from `$A000` | the tune and its player |
| below `$C000` | the program's stack, growing down towards the tune: `c64::main!(start, stack_top = 0xC000)` |
| `$C000`–`$C3E7` | the wave's screen |
| `$C400`–`$C7FF` | the font: codes 0 to 127 of the set with small letters |
| `$C800`–`$CFFF` | the band's characters, drawn in every picture |

## Try this

- **`Until::Space` for the wave**: it shows until somebody presses space.
- **A fourth part**: the plasma or the cube of the other examples, as a `Part` with `run`.
- **Another tune**: open `assets/music.song.ron` in the tracker, and move the moments to its beats.
