# ClockCycleIDE manual

ClockCycleIDE is for writing Commodore 64 programs in Rust, with the C64 SDK. This manual describes what is there today: projects,
the editor, building, running in VICE, the debugger, and the sprite editor. The editors for other graphics and for music come later.

## Setup

At its first start the IDE shows what it needs and what is missing. You find this page again under **Tools > Setup**.

| | What it is for | If it is missing |
|---|---|---|
| **Linux** | The compiler for the C64 is a Linux program. WSL runs it on Windows. | Open PowerShell as administrator, type `wsl --install -d Ubuntu-24.04`, restart the PC. It must be Ubuntu 24.04 or newer. |
| **Compiler** | Turns Rust into a program for the C64. | Click **Download and install**. It needs about 1.2 GB on the disk. You can cancel and go on later. |
| **C64 SDK** | The library for screen, sprites, sound and disk. | Click **Choose…** and take the SDK's folder. The IDE only reads it. |
| **VICE** | The emulator that runs your programs. | Get version 3.10 or newer from vice-emu.sourceforge.io, unpack it anywhere, click **Choose…** and take its folder. An older VICE can stay beside it. |

VICE gets its own settings from the IDE. They begin as a copy of yours; your own VICE stays as it is.

## Your first program

1. Click **New project**, or choose **File > New Project**.
2. Choose **hello**, give it a name and a folder, and click **Create project**.
3. Click **Start Without Debugging** in the toolbar or press Ctrl+F5. With F5 it starts in the [debugger](#the-debugger).

![The IDE after the program was started, with the size view below](pictures/run.png)

The IDE saves your files, builds the program and starts it in VICE. The first build takes some seconds longer, because the SDK is
built, too. Run it again, and it starts in the same VICE window. The finished program is in the project's folder `build`, as a
`.prg` file that also runs on a real C64.

**Stop** in the toolbar or Ctrl+Break ends a build that takes too long.

## The editor

rust-analyzer helps with Rust while you type: it completes names, explains what is under the mouse, and shows mistakes. It
needs some seconds after a project was opened. The status bar at the bottom says **Rust help: ready**. A click there starts it anew.

![An explanation of println from the SDK](pictures/hover.png)

F12 jumps to where a name comes from, also into the SDK. Such files are to look at only.

## When something is wrong

![A mistake in the editor and in the error list](pictures/problem.png)

The **Error List** shows what the compiler and rust-analyzer found. Click a line, and the editor goes there. Keep the mouse on a line to
read the whole explanation. **Output** shows everything the compiler said.

## The debugger

The debugger stops your program wherever you like and shows what is in the C64 at that moment. VICE stands still meanwhile.

Press F5 to build and start the program. Or press F10: then it stops at its first line. While you debug, the status bar is orange.

![The debugger at the first line of a program](pictures/debugger.png)

The yellow arrow is at the line that comes next. From there:

| Keys | What |
|---|---|
| F5 | Go on, to the next breakpoint |
| F10 | One line further. A function that is called runs as a whole |
| F11 | One line further, also into a function that is called |
| Shift+F11 | Run until the function is done |
| Ctrl+F10 | Run to the line with the cursor |
| Ctrl+Alt+Break | Stop at once, wherever the program is |
| Shift+F5 | End debugging, and VICE with it |
| Ctrl+Shift+F5 | Build and start again |

**Debug > Detach** ends debugging and lets the program run on. **Debug > Attach to VICE** takes up a program that the IDE has
started without the debugger.

### Breakpoints

Click beside a line number, or press F9 in the line: a red dot appears, and the program stops there. A hollow dot is switched off, or the
line has no machine code; keep the mouse on it to see why. Click it with the right button for its settings.

**Debug > New Breakpoint…** makes the other kinds:

![A breakpoint at a line of the picture](pictures/breakpoint.png)

| Stop | What for |
|---|---|
| **when memory is used** | Finds out who changes a variable or an address: `PLAYER.lives`, `$D020`, `$0400-$07E7` |
| **at a line of the picture** | Stops when the picture is drawn up to there. Good for raster effects |
| **at an address** | For machine code |

Every breakpoint can have a condition and a hit count:

- **Only if** `lives == 0 && X > 10`. You can use variables, the registers `A X Y SP PC`, `LINE` and `CYCLE` of the picture, and memory,
  as in `[$D012]`.
- **Hit count**: stop only at the fifth time, from the fifth time on, or every fifth time.

If VICE can't check a condition itself, the IDE does. The program then halts for a moment each time, and runs slower.

Breakpoints are kept in the project's folder, in `.clockcycle/debug.json`.

### What the windows show

| Window | Keys | What is in it |
|---|---|---|
| **Locals** | Ctrl+Alt+V, L | The variables of this function, and the program's `static` variables |
| **Watch** | Ctrl+Alt+W, 1 | What you write there: a variable, or a calculation like `[$0400] + X` |
| **Registers** | Ctrl+Alt+G | The processor, its flags, and where the picture is being drawn |
| **Memory** | Ctrl+Alt+M, 1 | All 64 KB. Choose what to show: what the processor sees, RAM, ROM, or the chips |
| **Call Stack** | Ctrl+Alt+C | Who has called whom. Click a line to go there |
| **Breakpoints** | Ctrl+Alt+B | All breakpoints, and how often each was hit |
| **Disassembly** | Ctrl+Alt+D | The machine code with your lines between it. In it F10 and F11 go by instruction |

What has changed since the last stop is red. Click a value to change it. In the editor, keep the mouse on a name to see its value.

Two things in the **Debug** menu change how steps work. **Just My Code** is on at first: steps don't stop in the SDK. **Step into
Interrupts** is off at first: an interrupt runs as a whole between two steps.

### What can look strange

The compiler makes programs small and fast, and the debugger shows what is really there:

- It joins lines and changes their order. A step can skip a line, or go back to one.
- It leaves variables out that it doesn't need. Then they are missing in **Locals**. A `static` variable is mostly there.
- **Call Stack** says *(probably)* where the C64's stack doesn't tell for sure.
- When you type while you debug, the marks move with their lines. New lines get into the program with the next build.

## Sprites

**Project > Add New Sprites…** makes a file for sprites in the folder `assets` and opens it in the sprite editor. One file can have many
sprites, for example all of one level.

![The sprite editor](pictures/sprites.png)

| Part | What you do there |
|---|---|
| Left | Choose a sprite, or add one. Its name is the name in your program: `space ship` becomes `SPACE_SHIP`. |
| Middle | Draw. The left button sets dots in the chosen color, the right button takes them away. |
| Below | The frames of the animation |
| Right | Name, size, colors, and how the animation plays. The small picture shows the sprite in its real proportions. |

- **Multicolor**: dots are twice as wide, and there are three colors. Two of them are shared by all multicolor sprites of the file, because
  the C64 has them only once for the whole screen. Switching multicolor on or off keeps the bytes, so the picture looks different.
- **Overlay**: a second sprite in front of the first, with fine dots in one color. It is good for outlines and eyes. Such a sprite takes two
  of the C64's eight.
- **Background** is only for looking at the sprite in the editor. In the program the sprite is transparent there.
- To change a color, choose it above the palette, then click the new one.

### Animations

**Insert** makes a new frame as a copy of this one, so you only draw what moves. **Show Frame Before** lets the frame before shine through.
**Each frame** says for how many pictures of the screen a frame is shown. Enter plays the animation.

### In your program

The IDE writes `src/assets.rs` from the files in `assets`, at every build and whenever you save sprites. Don't change it. For a sprite
`SPACE_SHIP` in `assets/game.sprites.ron`:

```rust
let mut ship = assets::game::SPACE_SHIP.load().figure(Sprite::S0);
ship.show_at(0, 100);
loop {
    vic::wait_frames(1);
    ship.move_by(1, 0);
    ship.animate();
}
```

- `load` puts the shapes where the C64's graphics chip sees them. Once is enough for several figures with the same shapes.
- `figure` sets colors and size. With an overlay it also takes the next sprite, here `S1`.
- `animate` plays the animation as in the editor. Call it once for each picture.
- There are also `hide`, `move_to`, `set_frame`, `touches` and `set_behind`. `actor()` gives you the SDK's `Actor` for everything else.
- The shapes alone are there, too: `assets::game::SPACE_SHIP_SHAPES`.

### Changes while the program runs

If you save a sprite while the program runs in VICE, its new dots appear there at once. Colors, a new size and new frames need a new start.

### The stage

The C64 has eight sprites, and shows no more than eight on one line. **Sprite > Stage** shows the screen: put sprites there and move them
with the mouse or the arrow keys (with Shift: 8 dots at a time). Lines with too many sprites become red. With more than eight sprites in
all, the program must use some of them again further down the screen. The stage is only a plan; it doesn't get into your program.

![Too many sprites on some lines](pictures/stage.png)

### Other programs

**Sprite > Import…** and **Sprite > Export…** know these files:

| File | What it has |
|---|---|
| `.png` | Sprites side by side without gaps, 24 x 21 dots each. They become the frames of one sprite. Colors become the nearest ones of the C64; transparent dots, or else the color of the upper left corner, are the background. Export writes the frames in a row, and an overlay in a second row below. |
| `.bin`, `.prg` | Only bytes, 64 or 63 for each shape. Export writes `.bin`, also with the overlay's shapes behind the others. |
| `.spd` | SpritePad, only its format version 1. If it has several animations, each shape becomes its own sprite. |

### The text behind it

**View > Code** (F7) shows the file as text, **View > Designer** (Shift+F7) goes back. The text is made for people: you can read it, change it,
and see in Git what has changed. Undo works across both.

### Keys in the sprite editor

| Keys | What |
|---|---|
| P, L, F | Pencil, line, fill |
| R, B, E, D | Rectangle, filled rectangle, ellipse, filled ellipse |
| 1 to 4 | Color to draw with |
| Arrows, Space | Move over the dots, set one. For lines and shapes: Space at both ends |
| H, V, T | Flip horizontally, flip vertically, turn by a quarter |
| Ctrl+arrows | Shift all dots. What leaves on one side comes back on the other |
| Delete | Clear the frame. In the list on the left: delete the sprite |
| , and . | Frame before, next frame |
| < and > | Move the frame to the left, to the right |
| Insert, Shift+Insert | New frame as a copy, new empty frame |
| Shift+Delete | Delete the frame |
| Ctrl+C, Ctrl+V | Copy the frame, put it into another one |
| Enter | Play, stop |
| O, G, S | Show the frame before, show the grid, stage |

## Maps

**Project > Add New Map…** makes a file for characters, tiles and maps in the folder `assets` (`world.tiles.ron`) and opens it in the
map editor. All maps of a file share its characters and tiles, for example all levels of a game.

![The map editor](pictures/maps.png)

| Part | What you do there |
|---|---|
| Left | The characters: choose one above, draw it below. The left button draws in the chosen color, the right one takes dots away. **Multicolor** makes dots twice as wide, with three colors. The **flags** say what a character is for your program, for example `SOLID` or `LADDER`; write their names into the field below, separated by spaces. |
| Middle | The maps, one tab each, and the chosen one. The dashed frame is what the screen shows at the beginning. |
| Right | The tiles: choose one, or several with Ctrl for the tool **Random**. Below that the chosen tile: a click puts the chosen character there, a click with the right button takes the character from there. Then the map's name and size, the colors, and the kinds of objects. |

A tile has 2 x 2 characters, or more: **Map > Tile Size…** (2, 4, 6 or 8 on each side). Its colors belong to blocks of 2 x 2 characters,
because the C64 scrolls a map smoothly only so: click a place in the tile to choose its block, then a color. Below the map the editor says
what the C64 can't show like this, for example multicolor and other characters in one block. Then the program doesn't build.

### Tools

| Tool | What it does |
|---|---|
| Pencil | Puts the chosen tile there. With a stamp, the whole stamp |
| Line, Filled Rectangle | From where you press the button to where you let it go |
| Fill | All places around with the same tile |
| Random | A rectangle, with one of the chosen tiles at each place by chance |
| Objects | A click puts an object of the chosen kind there, or chooses one. Drag it to move it, Delete takes it away |

The right button takes the tile under the mouse. With Shift, dragging takes a part of the map as a **stamp**, which the pencil then puts
down in one piece.

### Objects

Enemies, coins, doors: **Map > New Kind of Objects…** makes a kind, **+ New field** gives it values, such as `speed` (a number) or `boss`
(yes or no). The tool **Objects** puts them on the map. In your program each kind is a struct, and each map has a list of its objects:

```rust
for coin in assets::world::LEVEL_1_COIN.iter() {
    // coin.x, coin.y: where it is on the map, in dots; coin.value
}
```

### Preview

**Map > Preview Scrolling** (S) shows the map as the C64 does: 38 x 24 characters. The arrow keys move it, with Shift faster. Escape goes
back.

![As the C64 shows it](pictures/preview.png)

### In your program

For a map `LEVEL_1` in `assets/world.tiles.ron`:

```rust
let mut view = assets::world::LEVEL_1.show(0, 0);
let mut x = 0;
loop {
    x += 2;
    view.scroll_to(x, 0); // waits for the next picture
    view.place(&mut ship, x + 100, 60);
    if view.flags_at(x + 100, 81) & assets::world::flags::SOLID != 0 {
        // the ship stands on something
    }
}
```

- `show` puts the characters into memory, sets the colors and draws the map from that place on. The map covers the whole screen.
- `scroll_to` moves it smoothly, up to 8 dots each time. At 4 dots to the side and 2 diagonally (PAL) there is still time for your own
  code.
- `place` puts a sprite at a place of the map, and hides it while it isn't on the screen. Sprites work as always, with up to 32 shapes.
- `flags_at` tells the flags of the character at a place of the map; `width` and `height` its size in dots.
- `leave` gives the screen back to text.

The IDE turns your tiles into the SDK's (`c64::tiles`): each different block of 2 x 2 characters becomes one. The C64 can scroll 256 of
them; below the map the editor says how many your maps take.

### Other programs

**Map > Import Characters or Picture…**:

| File | What happens |
|---|---|
| `.bin`, `.64c`, `.chr`, `.prg` | Characters as bytes, 8 for each. They take the place of the first characters. Two bytes more at the beginning, the address, don't matter. |
| `.png` | A picture of a whole map. It becomes characters and tiles, behind those that are there already, and the chosen map. Each character may have one color besides the background, and each block one; the background is the color that is there most. Pictures in multicolor can't be read yet. |

**Export Characters…** writes 8 bytes for each character, **Export Map Bytes…** a byte for each tile of the map, row by row.

### Keys in the map editor

| Keys | What |
|---|---|
| P, L, B, F, R, O | Pencil, line, filled rectangle, fill, random, objects |
| 1 to 4 | Color to draw characters with |
| S | Preview scrolling. Arrows move, Shift is faster, Escape goes back |
| G | Show the grid |
| Ctrl+=, Ctrl+- | Bigger, smaller |
| Delete | Delete the chosen object |
| Ctrl+C, Ctrl+V | Copy the character, put it into another one |

Not there yet: extended color mode, rules that choose tiles by their neighbors (auto-tiling), packing maps smaller, and CharPad's files.

## Size

A C64 has little memory. **Size** shows after each build:

- how much memory is taken by the program and its variables, and how much is free. Keep the mouse on the bar to see the addresses.
- which parts take the most space, for example your own code or the printing of numbers.
- the biggest functions and tables. Type into **Filter** to find one.

**Memory Map** shows all 64 KB: your program, its variables and stack, and the places where the SDK puts graphics while the program runs,
which Size doesn't know. If two things need the same place, it says so, and it is in the **Error List**. An example: the SDK has room for
32 shapes of sprites at a time.

![The memory map](pictures/memory.png)

## Your work is safe

- A file with a dot ● in its tab has changes that aren't saved. Building saves all files.
- If the IDE or the PC crashes, the IDE offers to bring unsaved changes back when you open the project again.
- If another program changes a file that is open, the IDE loads it anew. If you have changed it, too, it asks which one to keep.
- Deleted files go to the recycle bin.

## The file project.toml

```toml
format = 1

[target]
# "prg": a program. "d64": also a disk with it, which Run then starts.
output = ["prg"]

[vice]
# "pal" (Europe, 50 pictures per second) or "ntsc" (America, 60).
model = "pal"
```

The disk's name and the files on it are in `Cargo.toml`, with explanations. Projects also build without the IDE, with
`cargo c64 build`.

## Menus, toolbar and windows

Everything the IDE can do is in its menus, with the shortcut beside it. The toolbar has what is needed most; keep the mouse on a
button to see its name.

![The Edit menu](pictures/menu.png)

| Menu | What is in it |
|---|---|
| **File** | Projects, also the last ones; saving and closing |
| **Edit** | Undo, clipboard, search, and what helps with code: going to a definition, renaming, formatting, comments |
| **View** | Code or designer of a file with sprites or maps; brings back a window you have closed with ×; next and previous error; toolbar on and off |
| **Project** | New sprites, maps, files and folders, the project's settings |
| **Sprite** | Only while the sprite editor is in front: everything for sprites and their frames |
| **Map** | Only while the map editor is in front: characters, tiles, maps, objects, tools, preview |
| **Build** | Build without running, stop a build |
| **Debug** | Starting a program with and without the debugger, steps, breakpoints, and the debugger's windows |
| **Tools** | Setup, starting the Rust help anew |
| **Window** | The open files |

With the keyboard: Alt and the underlined letter open a menu, for example Alt+F for **File**. Then the underlined letters or the
arrow keys go on, Enter chooses, and Escape closes. Alt alone goes to the menu bar. A click with the right button on a file or
in the editor opens a menu with what fits there.

## Keys

Those of the debugger are in [its chapter](#the-debugger), those of the sprite editor in [theirs](#keys-in-the-sprite-editor), those of the map editor [there](#keys-in-the-map-editor). They are those of Visual Studio. Ctrl+K, Ctrl+D means: one after the other.

| Keys | What |
|---|---|
| F5 | Save all, build, and debug in VICE |
| Ctrl+F5 | The same without the debugger |
| F9, Ctrl+F9, Ctrl+Shift+F9 | Breakpoint on or off in this line, switch it off and on, delete all |
| Ctrl+Alt+P | Attach the debugger to VICE |
| Ctrl+Shift+B | Save all and build |
| Ctrl+Break | Stop the build |
| Ctrl+Shift+N, Ctrl+Shift+O | New project, open project |
| Ctrl+Shift+A | Add a new file |
| Ctrl+S, Ctrl+Shift+S | Save this file, save all |
| Ctrl+F4 | Close the file |
| Ctrl+Tab, Ctrl+Shift+Tab | Next file, previous file |
| Ctrl+Alt+L, Ctrl+Alt+O | Project explorer, output |
| Ctrl+Z, Ctrl+Y | Undo, redo |
| Ctrl+F, Ctrl+H, Ctrl+G | Find, replace, go to a line |
| Ctrl+Space | Complete a name |
| F12, Shift+F12 | Go to where a name comes from, show where it is used |
| Ctrl+R, Ctrl+R | Rename, in all files |
| Ctrl+. | Suggestions for a mistake (light bulb) |
| Ctrl+K, Ctrl+D | Format the file |
| Ctrl+K, Ctrl+C and Ctrl+K, Ctrl+U | Make comments of the chosen lines, and take that back |
| F7, Shift+F7 | Sprites: show the text, show the editor |
| F8, Shift+F8 | Next error, previous error |
| F2, Delete | In the project explorer: rename, move to the recycle bin |
