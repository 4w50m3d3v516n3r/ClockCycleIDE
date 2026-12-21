# ClockCycleIDE manual

ClockCycleIDE is for writing Commodore 64 programs in Rust, with the C64 SDK. This manual describes what is there today: projects,
the editor, building, running in VICE, the debugger, the editors for sprites, maps, pictures and music, the examples, the lessons,
and what Claude can do with the IDE.

## Installing

`ClockCycleIDE_<version>_x64-setup.exe` installs the IDE for you alone, without administrator rights, in
`%LOCALAPPDATA%\ClockCycleIDE`, with an entry in the Start menu. With it come the C64 SDK with its guide and reference, the
manual, the C64's hardware reference, the courses and `cc-mcp.exe`, the server for [Claude](#claude). Windows 11 has the WebView2
that the window needs; on Windows 10 the installer downloads it if it is missing. **Settings > Apps** removes the IDE again; your
projects and settings stay.

What the installer can't bring along, [Setup](#setup) gets with a click each: the compiler, Microsoft's C++ build tools and VICE.
The IDE needs no WSL and no Linux.

## Setup

At its first start the IDE shows what it needs and what is missing. You find this page again under **Tools > Setup**.

| | What it is for | If it is missing |
|---|---|---|
| **Compiler** | Turns Rust into a program for the C64: the SDK's compiler (rust-mos-sync, with llvm-mos), and rust-analyzer for the editor. | Click **Download and install**. It downloads about 750 MB, checks each file, and needs about 3.5 GB on the disk, in `%LOCALAPPDATA%\viceboot` (where the SDK's own `cargo c64` puts it, too) and `%LOCALAPPDATA%\clockcycle`. You can cancel and go on later. |
| **C++ build tools** | Each program of the SDK has a build script, a small program for the PC that runs while it is built. On Windows Rust links it with Microsoft's linker and the Windows SDK. | Click **Install**. winget installs Microsoft's *Build Tools for Visual Studio 2022* with only those two parts, about 3 GB. Windows asks for administrator rights, then Visual Studio's installer shows how far it is. Microsoft's licence terms apply (visualstudio.microsoft.com/license-terms). If Visual Studio is there already without C++, add *Desktop development with C++* in the Visual Studio Installer instead. |
| **C64 SDK** | The library for screen, sprites, sound and disk. | It comes with the IDE, in `sdk\c64-rs` beside it: Setup shows the release it was taken from. **Choose…** takes another SDK's folder instead, such as a clone of github.com/4w50m3d3v516n3r/VICEBOOT (its folder `c64-rs`), and **Use the IDE's Own** goes back. The IDE only reads it. |
| **VICE** | The emulator that runs your programs. | Click **Download VICE 3.10**: it comes from vice-emu.sourceforge.io (about 50 MB), its SHA-256 is checked, and it is unpacked into `%LOCALAPPDATA%\clockcycle\vice`. Or click **Choose…** and take the folder of a VICE 3.10 or newer that you have. An older VICE can stay beside it. |

Below them:

- **Language**: English or Deutsch for menus, dialogs, messages, lessons and this manual, or **As Windows**. The IDE starts in
  it next time.

  ![The IDE in German, with a lesson](pictures/german.png)

- **Courses**: where the lessons come from (see [Lessons](#lessons)).

A new project takes the SDK chosen here: its `Cargo.toml` names its folder (`c64 = { path = "…/c64-rs/c64" }`). Choosing
another SDK later doesn't change projects that exist. When you open one whose SDK is another folder, the IDE asks whether
it should use Setup's; only that path in `Cargo.toml` changes. **Project > Use Setup's SDK** does the same later. A folder
behind a link (`F:\src` for `E:\src`) counts as the same. Messages of the program name the SDK's files with the path in
`Cargo.toml`.

VICE gets its own settings from the IDE. They begin as a copy of yours; your own VICE stays as it is. They are in
`%APPDATA%\com.clockcycle.ide\vice.ini`: delete the file, and the next start copies yours again. Whatever ROMs you have chosen,
such as JiffyDOS, VICE puts your program straight into memory and starts it, without the disk drive.

## Your first program

1. Click **New project**, or choose **File > New Project**.
2. Choose **hello**, give it a name and a folder, and click **Create project**.
3. Click **Start Without Debugging** in the toolbar or press Ctrl+F5. With F5 it starts in the [debugger](#the-debugger).

![The IDE after the program was started, with the size view below](pictures/run.png)

The IDE saves your files, builds the program and starts it in VICE. The first build takes some seconds longer, because the SDK is
built, too. Run it again, and it starts in the same VICE window. The finished program is in the project's folder `build`, as a
`.prg` file that also runs on a real C64.

**Stop** in the toolbar or Ctrl+Break ends a build that takes too long.

**Build > Rebuild** (Ctrl+Alt+F7) compiles the program anew. **Build > Clean** takes away what a build made: the folder `build` and
the project's compiled code. The SDK stays compiled, so the next build takes seconds, not minutes.

## The project explorer

On the left are the project's files. The folder `build` is grey: a build made it, with the program as a `.prg` file (and a `.d64`
when `project.toml` asks for a disk). A double click or Enter starts such a file in VICE as it is, without building it first.

A click with the right button on a file or a folder opens this menu:

| Entry | What it does |
|---|---|
| **Start in VICE** | Only for `.prg`, `.d64`, `.t64` and `.crt`: starts the file |
| **Add New File…**, **Add New Folder…** | In this folder |
| **Open Folder in File Explorer** | Windows' File Explorer opens with this file chosen, or in this folder |
| **Copy Full Path** | The file's place on the disk, for other programs |
| **Rename…**, **Delete** | As F2 and Delete do |

![Project Explorer's menu on the program that a build made](pictures/explorer.png)

A click with the right button on a tab above the editor: **Close** (Ctrl+F4), **Close All But This**, **Close All**, **Copy Full
Path** and **Open Containing Folder**.

## Examples

**File > New Project** also offers 35 examples: complete projects that build and run as they are. Each comes with a `README.md`
that opens with it as a page, in the IDE's language: what you learn from it, how it works with drawings of the screen, the lines
and the memory, the program piece by piece, which functions of the SDK it uses, and what to try next. The demo effects' drawings
move as the C64 does; with Windows' animations switched off they stand still.
**Build it and start it in VICE** below the list does that at once, as Ctrl+F5 would.

![The examples in the New Project page](pictures/gallery.png)

| Examples: the SDK step by step | What it shows |
|---|---|
| Hello C64 | Text, the 16 colours, the border and the background |
| Keyboard and joystick | A square that the joystick or the cursor keys move, and what somebody types |
| Sprites | Sprites from the sprite editor: flying, animated, bouncing, colliding |
| Maps and smooth scrolling | A map from the map editor: one screen, then the whole map scrolls by |
| A picture | A multicolor picture from the image editor, shown by the SDK |
| Music and sound effects | A tune and three sound effects from the tracker |
| Two SIDs, twice a frame | Six voices on two SIDs, and a player that runs twice in each frame |
| Raster interrupts | One screen in three parts, and bars that stand still to the dot |
| Disk I/O | Levels loaded from the disk, a high score saved on it |
| Coin cave | A small game made with every editor: picture, map, sprites and music |
| REU and GeoRAM | Four screens kept in a RAM expansion and shown in turn, each in a blink |

| Examples: demo effects | Level | What it shows |
|---|---|---|
| Raster bars | ●○○ | Colour bars, colour cycling and a waving line of text from a copper list |
| Smooth scroller | ●○○ | One line of text that glides by a dot at a time |
| FLD | ●●○ | A logo that bounces without a byte moving |
| Open borders | ●●○ | Sprites in the border above and below the text |
| Sprite multiplexer | ●●○ | 24 balls on the VIC's 8 sprites |
| A demo part | ●●○ | Music, bars, a logo and a scroller at once |
| FLI picture | ●●● | A picture with colours of its own in every line |
| DYCP | ●●○ | A scroll text on a wave: every letter at its own height |
| Sine scroller | ●●● | Letters that bend along a wave, dot by dot |
| DYSP | ●●● | Eight sprites that wave through the side borders |
| Tech-tech | ●●○ | A logo whose every line sways on its own |
| Plasma | ●●○ | Fire that flows over the whole screen |
| Rotozoomer | ●●○ | A tiled floor that turns and zooms |
| Vector cube | ●●● | A cube of lines that tumbles in perspective |
| VSP | ●●● | The whole screen slides sideways, and not a byte is copied |
| AGSP | ●●● | A world four times the screen glides by in every direction |
| A demo | ●●○ | Three parts, their joins and one tune, with the SDK's `c64::demo` |

The demo effects explain with a timing diagram what happens in which line, and which part needs assembly that is exact to the
cycle (the SDK has it) and where Rust is enough. VSP and AGSP can corrupt memory on some real C64s; their READMEs say
what that means.

| Examples: menus, forms and lists | Level | What it shows |
|---|---|---|
| A desk with menus | ●○○ | Menus, a window and a question before something gets lost, drawn with dots as on GEOS |
| A form | ●○○ | Fields for a name, a choice, money, a number, a date and yes or no, each with its rule |
| Stock in a database | ●●○ | A list of articles from a database on the disk: choose one with the cursor keys, sell it or remove it |
| A terminal | ●○○ | The look of the big computers: an action bar, a panel, a command line and the function keys |
| A form in the terminal | ●○○ | The same form in the terminal's look: labels with dots, and messages below the panel |
| 80 columns | ●●○ | The terminal with 80 columns on a C64, with letters 4 dots wide |
| A shop on two drives | ●●● | Articles and customers in one database, the records in drive 8 and the indexes in drive 9, on the desk or in the terminal |

These are the SDK's `ui`: one program can have the desk's look or the terminal's, with the same menus, forms and lists. *A shop
on two drives* shows both: its `TERMINAL` switches between them. *REU and GeoRAM* runs in a VICE with an REU, and *A shop on two
drives* in one with a second 1541 for drive 9; the IDE gives VICE both by itself (see [The file project.toml](#the-file-projecttoml)).

## Lessons

**Help > Courses** opens the lessons on the right, also on the start page before any project; **View > Lessons** shows and hides them.
The lessons are in English and in German, as the IDE's [language](#setup). Five courses teach the C64 and
the SDK from the first program on: *C64 & SDK Basics*, *Graphics & Sprites*, *Making Music*, *Your First Game* and *Raster Tricks
& Demo Effects*. **Continue** goes on where you stopped. A course lists its lessons with their time; a lesson you need first is
named, but nothing is locked.

![A lesson beside its exercise](pictures/lessons.png)

A lesson is a row of steps; the dots at the top and **Next** go through them. A step explains, shows a whole program, asks
something, or gives an exercise:

- **Open it as a project** makes a project of a program in the lesson and starts it in VICE.
- A **quiz** asks which answer is right, which value a register will hold, or which line has the bug. Click the line, or type
  the value: `$D020`, `0xD020` and `53280` are the same.
- **Open the exercise** makes a project with the exercise's start, in the folder for new projects, and opens it. Change it as
  the step asks, then **Build > Check Exercise**, or **Check** in the lesson. The IDE builds the program and runs it in a VICE
  that nobody sees, for some seconds of the C64's time, and then looks at what the C64 has done: its registers, its memory, its
  sprites, the text and the picture on its screen. It says what is right and what isn't: "The border should be red (2), but it is
  blue (6)."
- After a check that fails, a **hint** comes; after the next one, another. When the exercise is done, all are there.

Opening the exercise again opens the same project, with your changes. Your progress, the badges for a course you have finished and
for other things, stay in `%APPDATA%\com.clockcycle.ide\progress.json`.

### Proposed changes

Claude can propose changes to lessons, for example when the SDK has changed (see [Claude](#claude)). Nothing changes by itself:
**Help > Courses** says that proposals wait, and **Review** shows each file's old and new text side by side. **Accept** writes
them, **Reject** throws them away.

![A proposal from Claude](pictures/review.png)

The courses come with the IDE. Under **Tools > Setup** you can choose a folder of your own instead, for example a copy of them that
you change; **Use the IDE's own** goes back.

## Claude

The IDE comes with an MCP server, `cc-mcp`, for Claude Code, Claude Desktop and other programs that speak the Model Context
Protocol. With it Claude can build and run your projects, look at what VICE shows and at the C64's memory, export assets, run the
examples and check the lessons against the SDK. Claude gets its answers in English.

**Tools > Connect Claude** shows where `cc-mcp.exe` is and copies what Claude needs:

- **Copy for Claude Code**: a command, `claude mcp add clockcycle -- "…\cc-mcp.exe"`. Run it once in a terminal.
- **Copy for Claude Desktop**: lines for `%APPDATA%\Claude\claude_desktop_config.json`. Put them into the file (or merge
  them with the `mcpServers` there), then start Claude Desktop again.

`cc-mcp` uses the IDE's settings: set the IDE up first. `docs/MCP.md` in the repository says what each tool does.

## The editor

rust-analyzer helps with Rust while you type: it completes names, explains what is under the mouse, and shows mistakes. It
needs some seconds after a project was opened. The status bar at the bottom says **Rust help: ready**. A click there starts it anew.

![An explanation of println from the SDK](pictures/hover.png)

F12 jumps to where a name comes from, also into the SDK. Such files are to look at only.

**Cycles.** In a `.s` file the margin shows how many cycles each instruction takes, as the SDK's comments count them: `4`, `4+`
when an index can cross a page (one cycle more then), `2/3` for a branch (3 when it jumps, 4 into another page). Select lines,
and the status bar adds them up: the fewest and the most. **View > Cycle Counts** switches the margin off and on.

![Cycles in the margin of a .s file, and their sum in the status bar](pictures/cycles.png)

The count of a line comes from the line alone. An address is in the zero page if it is a number below 256, one of llvm-mos'
registers, declared with `.zeropage`, a label in a `.zp` section, or a constant that is one of those, also one from a file that
`.include` takes from beside it (`.set status, $90` in `drive.inc`). An address from a macro's argument could be either: such a
line shows nothing.

**Markdown.** A `.md` file opens as a page: headings, tables, pictures, code in the editor's colours, and boxes for notes and
warnings (`> [!NOTE]`, `> [!TIP]`, `> [!WARNING]`). A link to another `.md` file opens it, a link to a heading jumps there, a
link to the web opens the browser. **View > Code** (F7) shows the file's text to change it, **View > Preview** (Shift+F7) the
page again; it stands where the editors have **View > Designer**. A place in the text, from a search or a mistake, shows the text.

## When something is wrong

![A mistake in the editor and in the error list](pictures/problem.png)

The **Error List** shows what the compiler and rust-analyzer found. Click a line, and the editor goes there. Keep the mouse on a line to
read the whole explanation. **Output** shows everything the compiler said.

## Finding and going back

### Find in Files

**Edit > Find and Replace > Find in Files** (Ctrl+Shift+F) searches all files of the project at once; **Quick Find** (Ctrl+F)
searches the file in front. The dialog starts with the word at the cursor.

- **Look in**: the entire project, the current document, all open documents, or the SDK, to read how it does something. The folder
  `build` and what tools make (`target`, `.git`) are left out.
- **File types**: for example `*.rs;*.s`. A `!` in front leaves files out: `!*.ron` skips sprites, maps, pictures and music.
- **Match case**, **Match whole word**, and **Use regular expressions** (Rust's: `\d+`, `^fn`, `(\w+) = (\w+)`).

![Find Results: each file with its lines, the match marked](pictures/find.png)

**Find All** lists every line it finds in **Find Results**, file by file. A click on a line shows it in the editor. **F8** goes to the
next line of the list and **Shift+F8** to the one before, through all files: while Find Results is shown below, these keys go through
it instead of the errors. Files that are open count with what is typed in them, also before they are saved.

**Replace in Files** (Ctrl+Shift+H) has **Replace with** as well; with a regular expression, `$1` in it stands for what the first pair
of brackets found. **Find All** shows first what would change, crossed out and new, and changes nothing. **Replace All** changes each
file in the editor, as one step that **Undo** takes back: the files stay open with their changes, and you save them when they are
right. Without **Keep modified files open after Replace All**, they are saved at once, and those that weren't open are closed again;
that can't be undone. The SDK can't be changed.

### Bookmarks

A bookmark marks a line to come back to. **Edit > Bookmarks > Toggle Bookmark** (Ctrl+K, Ctrl+K) puts one on the cursor's line, or
takes it away: a blue mark beside the line numbers. **Next Bookmark** (Ctrl+K, Ctrl+N) and **Previous Bookmark** (Ctrl+K, Ctrl+P) go
from one to the next in all files, in the order of the list, round and round. **Clear Bookmarks** (Ctrl+K, Ctrl+L) deletes all of
them, after asking.

![The Bookmark Window with two bookmarks](pictures/bookmarks.png)

**View > Bookmark Window** (Ctrl+K, Ctrl+W) lists them with their file and line. A click goes there; F2 or a double click gives one
a name of its own; Delete deletes it. Bookmarks move with their lines while you type, and each project keeps its own in
`.clockcycle/bookmarks.json`, also for the next time.

### Navigate Backward and Forward

The IDE remembers where you were: in another file, or ten lines or more away in the same one, after a jump with F12, a click on a find
result or a mistake, a bookmark, or a click with the mouse. **View > Navigate Backward** (Ctrl+-) goes back there and **Navigate
Forward** (Ctrl+Shift+-) forward again; so do the mouse's side buttons and the two arrows at the left of the toolbar. A file with
sprites, a map, a picture or music counts as one place.

While the image editor or the map editor has the focus, its own keys come first, as in Visual Studio's designers: Ctrl+- makes the
picture smaller, and in the image editor Ctrl+Shift+F fixes colors. Elsewhere they navigate and find.

## Options

**Tools > Options** has what changes how the IDE works for you, in all projects. The changes count when you press **OK**.

![Tools > Options with the text editor's settings](pictures/options.png)

| Page | What |
|---|---|
| **Environment** | Open the last project when the IDE starts; the language, as in Setup |
| **Fonts** | The editor's font and its size, with a sample |
| **Text Editor** | Wrap long lines, line numbers, spaces and tabs shown, a map of the file beside the scroll bar, cycles in `.s` files, the guide line at column 100 |
| **Tabs** | The tab size, spaces or tabs, and whether a file keeps the indenting it already has |
| **Projects** | Where new projects go |
| **Debugging** | Just My Code and Step into Interrupts, as in the **Debug** menu |

**Reset Editor Settings** brings the editor back as it comes.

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

**Debug > Detach** ends debugging and lets the program run on. **Debug > Attach to Process…** (Ctrl+Alt+P) takes up a program that
already runs. It asks where:

- **In the VICE that the IDE started**, with Ctrl+F5 or before a Detach.
- **In a VICE at an address**: VICEBOOT, or a VICE started with `-binarymonitor`, on this PC or another one. Write its name or number
  and the port, as in `192.168.1.20:6502`.
- **On an Ultimate 64 or 1541 Ultimate**, with its address in your network and its network password, if it has one. It needs firmware
  3.11 or newer. **Start the program there first** sends it over. An Ultimate can't stop at breakpoints, go step by step or show the
  registers: there you run, look and patch. **Break All** pauses it, and the windows show and change its memory; **Continue** lets
  it go on. Steps and breakpoints are greyed out meanwhile.

In each case the program must be the one that was built last: the debugger takes its names and lines from there.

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
| **Instruction History** | | The last 200 instructions before the stop, with registers. Click a line of yours to go there. Only in VICE |
| **Chips** | | The VIC-II, the SID and both CIAs: each register, and what its value means |
| **Graphics** | | The picture as VICE shows it, the eight sprites and the characters, all read from the C64's memory |
| **Modules** | Ctrl+Alt+U | What the program's debug information has, and what it lacks |

What has changed since the last stop is red. Click a value to change it. In the editor, keep the mouse on a name to see its value.

The SID's registers can't be read back: **Chips** shows what VICE says was written last. **Debug > Save C64 Screen As…** saves the
picture, with the colours chosen in the sprite editor, as a PNG.

![The C64's screen, its sprites and characters while the program stands still](pictures/graphics.png)

Two things in the **Debug** menu change how steps work. **Just My Code** is on at first: steps don't stop in the SDK. **Step into
Interrupts** is off at first: an interrupt runs as a whole between two steps.

### What can look strange

The compiler makes programs small and fast, and the debugger shows what is really there:

- It joins lines and changes their order. A step can skip a line, or go back to one.
- It leaves variables out that it doesn't need. Then they are missing in **Locals**. A `static` variable is mostly there.
- **Call Stack** says *(probably)* where the C64's stack doesn't tell for sure.
- When you type while you debug, the marks move with their lines. New lines get into the program with the next build.

Where the debug information is missing, the debugger shows what it can: the name of the function, the machine code, the memory.
When debugging begins, **Output** lists what is missing, and **Modules** says the same with what it costs you. Each entry is a request
to those who make the compiler or the SDK: **Copy as requests** puts them on the clipboard.

![What the debug information lacks](pictures/modules.png)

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
- **Palette** chooses how the 16 colors look in the editors, here and in the image editor: Colodore (the default), Pepto, or one of the
  palettes of your VICE (its `.vpl` files, from the VICE the IDE uses). A photo is converted with the palette you see.

### Drawing

**Rectangle Selection** (A) chooses a part of the frame. Drag inside it to move it: it counts where you let it go, one step for
Ctrl+Z. Ctrl+C copies it, Ctrl+X cuts it out, Ctrl+V puts it into this frame, another frame or another sprite: it comes loose at the
selection's place; drag it where it belongs, and Enter or a click outside it puts it down. Delete clears the selection, or the frame
when there is none; Escape gives up. Without a selection Ctrl+C and Ctrl+V copy the whole frame.

**Sprite > Mirror While Drawing** draws a second time on the other side: left and right (M), top and bottom (Shift+M), or both, for
shapes that are the same on both sides. Dashed lines show the middle.

**Invert** (I) sets the empty dots and empties the set ones; in multicolor the colors change places in pairs. **Swap Inks** gives
the dots of one multicolor color another one, and the other way round. With **Change All Frames** (Shift+A) on, flips, shifts, Invert,
Swap Inks and Clear change every frame of the sprite, one step for Ctrl+Z. **Clear Sprite** (Ctrl+Delete) empties every frame and keeps
them.

The line below the dots shows the dot under the mouse, its color, and its byte: its number among the 63, in hexadecimal and in bits,
as the C64 has it. **Show Bytes** (Y) shows all 63 beside the dots, three in a row; the one under the mouse is marked.

**Joined Sprites** draws several sprites as one picture: two side by side, two above each other, or four. They are the chosen sprite
and the ones after it in the list, in the same frame; lines show where one ends. What you draw goes into each of them, one step for
Ctrl+Z. They must all be multicolor, or none. In your program put them together yourself: 24 dots apart, and 21 lines (twice that when
they are **Wide** or **Tall**).

![Two sprites side by side, drawn as one, with the bytes of the one under the mouse](pictures/joined.png)

### Animations

**Insert** makes a new frame as a copy of this one, so you only draw what moves. **Show Frame Before** lets the frame before shine through.
**Each frame** says for how many pictures of the screen a frame is shown. Below it, **Frame 3** (the chosen one's number) gives this frame
a time of its own, longer or shorter; empty, it takes **Each frame**. In the row of frames such a frame shows its time after its number.
`animate` in your program plays them as long. Enter plays the animation.

**Sprite > Animation > Turn into Frames** makes 4, 8 or 16 frames after this one, each turned a step further: for a ship or a car that
turns. It turns the sprite as the C64 shows it, with its wide dots; a small shape loses dots at some angles, so look at each frame.
**Mirrored Copy of All Frames** adds a sprite with every frame mirrored: one that walks to the right gets one that walks to the left.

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
| A | Rectangle selection |
| M, Shift+M | Mirror while drawing: left and right, top and bottom |
| 1 to 4 | Color to draw with |
| Arrows, Space | Move over the dots, set one. For lines and shapes: Space at both ends |
| H, V, T | Flip horizontally, flip vertically, turn by a quarter |
| I, Shift+A | Invert; change all frames on or off |
| Ctrl+arrows | Shift all dots. What leaves on one side comes back on the other |
| Delete | Clear the selection, or the frame. In the list on the left: delete the sprite |
| Ctrl+Delete | Clear the sprite: every frame |
| , and . | Frame before, next frame |
| < and > | Move the frame to the left, to the right |
| Insert, Shift+Insert | New frame as a copy, new empty frame |
| Shift+Delete | Delete the frame |
| Ctrl+X, Ctrl+C, Ctrl+V, Ctrl+A | Cut, copy, paste the selection or the whole frame; select everything |
| Enter | Put down a part that moves; else play, stop |
| Escape | Give up the selection, or a part that moves |
| O, G, S, Y | Show the frame before, show the grid, stage, show the bytes |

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

## Pictures

**Project > Add New Image…** makes a picture in the folder `assets` (`title.picture.ron`) and opens it in the image editor. A new
picture is in multicolor; **Image > Convert to Another Mode…** makes it hires, PETSCII, FLI, AFLI, IFLI or one of the modes of characters.

![The image editor](pictures/image.png)

| Mode | Dots | Colors |
|---|---|---|
| **Multicolor** | 160 x 200, twice as wide as high | In each field of 4 x 8 dots three colors, and the background everywhere |
| **Hires** | 320 x 200 | In each field of 8 x 8 dots two colors |
| **PETSCII** | 40 x 25 characters of the C64 | One color for each character, and the background. **Small letters** takes the C64's other set |
| **FLI** | 160 x 200, twice as wide as high | In each piece of 4 x 1 dots three colors, and the line's own background. Each line can have another background |
| **AFLI** | 320 x 200 | In each piece of 8 x 1 dots two colors |
| **IFLI** | Two FLI pictures, 160 x 200 each | As FLI in each picture; both have the same third color in each field (the color RAM) and the same backgrounds of the lines |
| **Characters** | 320 x 200 | In each field of 8 x 8 dots one color on the background. Up to 256 different fields |
| **Multicolor characters** | 160 x 200, twice as wide as high | In each field of 4 x 8 dots the background, two **shared colors** and one of the first eight colors. Up to 256 different fields |
| **ECM** | 320 x 200 | In each field of 8 x 8 dots one color on one of four backgrounds. Up to 64 different fields |

![An FLI picture: a gradient at the top, lines with a blue background, the FLI bug hatched on the left](pictures/fli.png)

**FLI and AFLI** change the colors in every line, where the other modes change them every 8 lines. The C64 can do that only with a
program that tells its graphics chip in each line where the next colors are; the SDK has it (`c64::fx::Fli`). It costs something:

- **The FLI bug.** The 24 dots on the left of each line but the first can't have colors of their own: FLI shows the line's background
  there, AFLI light gray. The editor draws lines over them and keeps them so.
- The last three lines keep the colors of the line above them.
- While the picture is shown, the program has a third of the processor's time, and no sprites in the picture's lines.
- The picture takes the memory from $C000 to $FFFF, so the program starts with `c64::main!(start, stack_top = 0xC000)`. The **Memory Map**
  says so if it doesn't.

**Characters** are pictures made of a character set of their own, as games draw their screens: each field is a character, and the
set has room for 256 of them (ECM: 64). Fields that look the same take one character, so a picture with large areas of one color fits
easily. They need only 3 KB, and the processor has all its time. On the right, **Shared color** 1 and 2 (multicolor) or **Background** 2
to 4 (ECM) choose the colors that all fields share, and the line below says how many characters the picture has. More than the set has
room for count as clashes: **Fix Colors** merges shapes that look alike.

**IFLI** shows two FLI pictures in turn, 25 times a second each, the second one hires dot further right. The eye mixes them: where the
two pictures have different colors it sees a color between them, and the dots look half as wide. It flickers a little, the more the two
colors differ in brightness. **Draw on** on the right chooses whether the tools draw on both
pictures (a color of its own) or on one of them (a mix). The editor shows what the eye sees. Your program can't show IFLI yet, since the
SDK has no IFLI (its effects have FLI and AFLI): **Export** makes it a program of its own, or bytes. IFLI pictures have no layers.

**Image > Tool > Background of Lines** (K, only in FLI and IFLI) gives lines their own background: drag over them with the left button for its
color, with the right one for the other. **All lines** on the right sets the background of every line.

The left button draws with the first color, the right one with the second. Click a color below for the left button, right-click it for the
right one. In PETSCII the tools put the chosen character; **Draws** says whether they put the character, its color or both.

**The C64's rules.** Where you draw, your color wins: if a field gets one color too many, the color that is used least there becomes yours,
so shapes stay as they are. Pictures from other programs or from the text can break the rules: such fields get a red frame (**Image > Show
Clashes**, C), and the program doesn't build until they are right. In FLI and AFLI the frames are one line high: each piece of a line has
its own colors. **Image > Fix Colors** (Ctrl+Shift+F) gives each of them the colors that look nearest.

The C64's characters for PETSCII come from your VICE; the IDE has no copy of them.

### Tools

| Tool | What it does |
|---|---|
| Pencil | Draws where the mouse goes |
| Line, Rectangle, Filled Rectangle, Ellipse, Filled Ellipse | From where you press the button to where you let it go |
| Curve | From where you press the button to where you let it go, bent through the middle of the way the mouse went: draw an arc, get a smooth one |
| Polygon, Filled Polygon | A corner with each click; a double click or Enter ends it with a last corner, Escape gives it up. A filled star has a hole in its middle |
| Fill | All dots around of the same color |
| Gradient Fill | Fills the area of the same color where you press the button, from the left button's color to the right one's, over all colors between them by brightness. **Gradient**: along the line you drag, around the first point, or from the area's edge into its middle. **Dither**: ordered 4 x 4, checkerboard, Floyd–Steinberg, Atkinson, or none for bands. With the right button it runs the other way |
| Airbrush | Dots by chance around the mouse. **Radius** sets how wide |
| Background of Lines | FLI: the lines you drag over get the button's color as their background |
| Pick Color | A click takes the color under the mouse for the left button, a right-click for the right one |
| Rectangle Selection | Takes a part as a **brush**: the second color is empty in it. A click puts it down, as often as you like; Escape drops it |

**Image > Mirror** draws a second time on the other side, left and right (M) or top and bottom (Shift+M), or both. **Without Seams** (W)
lets what goes out on one side come in on the other, for pictures that repeat as tiles.

**Image > Stencil**: the colors in it stay as they are, whatever you draw over them. **Keep Second Color** (Shift+S) puts the right
button's color in or takes it out; the row of colors on the right shows the stencil, and a click there does the same for any color.
**Clear Stencil** empties it. The C64's rules come first: where a field has no room for a color of the stencil, it changes all the same.

Flip Horizontally, Flip Vertically (H, V) turn the brush if there is one, else the whole picture. **Image > Brush**: Rotate 90° (T), and
**Twice as Big** (]) and **Half as Big** ([): a smaller brush mixes the colors of the dots it puts together, and takes the color nearest to
that. Ctrl+X, Ctrl+C, Ctrl+V and Ctrl+A work with the brush; Ctrl+A takes the whole picture.

**Image > Magnifier** (Z) shows the dots around the mouse five times as big, beside the picture.

**Image > Pen** sets how thick the tools draw, 1 to 5 dots, round or square, and a **pattern**: of the dots that a tool reaches only
every other one, one in four, three in four, every other row or every other column get the color, and the others stay as they are. Fill
takes the pattern, not the size. The same settings are on the right while such a tool is chosen.

**Image > Brush > From Text…** (Shift+T) writes text in the C64's own characters as a brush in the left button's color; a click puts it
down. The characters come from your VICE; with small letters in the text it takes the C64's set with small letters. In PETSCII the brush
is the characters themselves.

**Image > Replace Color** gives every dot of the right button's color the left button's: in the selection, or everywhere. The C64's
rules keep the new color where they can. **Image > Move Picture** moves the picture by a dot (Ctrl+arrows) or by a field
(Ctrl+Shift+arrows); what goes out on one side comes in on the other. By a field the colors stay right; by a dot two fields mix, and the
rules decide.

Delete clears the selection in the right button's color, or the whole picture when there is none (on a layer: the layer). **Image >
Export Selection…** saves the selection alone: as PNG, or as the C64's bytes of the fields it touches (hires, multicolor and PETSCII).

**Image > Reference Picture > Open…** lays a photo or a C64 picture over the drawing, see-through, to trace it. **Reference** on the right
sets how much of it you see; **Show** switches it off and on. It stays in the window: nothing of it gets into the file.

The line below the picture shows the dot under the mouse, its field, and the colors that field has; red when there are more than the
C64 can show there. In PETSCII: the character and its color.

### Layers

A picture can have **layers** over its own one: a sun over a sky, a figure that you move around without spoiling what is behind it.
**Image > Layers > New Layer** (Shift+N) puts an empty one over the layer you draw on, and you draw on the new one. The list on the right
shows them, the top one first: a click chooses the one to draw on, a double click renames it, the box shows or hides it. **Picture** is the
picture's own layer, with every dot; the others have dots only where you drew. On them a further color, **Clear** (the checkerboard after the
16), takes dots away, so that the layers below show again.

The C64 shows one picture: what you see, all shown layers one over the other. Its rules are for that one. Where they change a dot, it changes
in the layer that is seen there; hiding or moving a layer can bring clashes, which **Fix Colors** makes right. Export and your program take
what you see. A new background color changes its dots in every layer, as on the C64.

| Layers | What |
|---|---|
| New Layer (Shift+N), Delete Layer, Rename Layer… | Over the one you draw on; delete and rename the one you draw on |
| Show Layer | Shows or hides it. A hidden layer stays in the file |
| Move Up (Ctrl+]), Move Down (Ctrl+[) | Its place among the others. The picture's own stays at the bottom |
| Merge Down (Ctrl+E) | Its dots go into the layer below, and it is gone |
| Layer Above (Alt+]), Layer Below (Alt+[) | Choose the layer to draw on |

In the file each layer has its name and its rows, with `.` where it has no dot. PETSCII pictures have no layers.

### Photos

**Image > Import Picture or Photo…** takes a PNG, JPG, GIF, BMP, WebP or TGA, or a picture of the C64 (see below). A photo opens in a
window: on the left the photo, on the right what the C64 shows. Each change is shown at once.

![Converting a photo](pictures/convert.png)

| Setting | What it does |
|---|---|
| Mode | Multicolor, hires, PETSCII, FLI, AFLI, IFLI or characters. FLI chooses a background for each line, the one most of its dots are nearest to; IFLI makes its first picture as FLI, then the second from what the first lacks, so that both together come nearest; characters choose the shared colors that fit most fields. They come out best with Bayer's patterns, which repeat: Floyd–Steinberg makes nearly every field different, and merging them costs more |
| Fit | **Fill the screen** cuts off what is too much, **Whole photo** puts black around it, **Stretch** changes its shape. The C64's dots are a little narrower than high (PAL); the IDE knows that |
| Dither | Mixes two colors where the C64 has none in between: ordered patterns (2 x 2, 4 x 4, 8 x 8), checker, Floyd–Steinberg or Atkinson. **Strength** says how much. The colors are judged as light mixes them: a dithered pattern of two colors is compared by the color it shows from afar, so bright and saturated parts of a photo keep their colors. |
| Background | Chosen from the photo, or the one you choose |
| Brightness, contrast, saturation | Before the colors are chosen |

**Take it** puts the result into the picture, as one step: Ctrl+Z brings back the old one. After that, it is a picture like any other:
draw on it to clean it up.

### In your program

For a picture in `assets/title.picture.ron`:

```rust
assets::title::PICTURE.show();
```

A picture in multicolor or hires puts its dots at $E000 and its colors at $C000, as the SDK's `Picture` does, and sets the border. The
**Memory Map** shows these places. `show_at` takes another place (`VideoLayout`). A PETSCII picture is on the normal text screen at $0400.
`print!` writes there, too.

A picture of characters is text, as with the SDK's `Characters`: its set goes under the chips at $D800, its screen to $C000.
`vic::set_mode(vic::Mode::Text)` and `Characters::start()` bring the normal text back.

An FLI or AFLI picture is the SDK's `fx::Fli`. `show()` puts its 8 screens at $C000 and its dots at $E000, and starts a raster table that
has only the FLI entry. A program with a raster table of its own calls `place()` instead, and puts `c64::fx::fli()` first in its table:

```rust
c64::main!(start, stack_top = 0xC000);

fn start() {
    assets::sunset::PICTURE.show();
    loop {}
}
```

### Other programs

| File | Import | Export |
|---|---|---|
| Koala Painter (`.koa`, `.kla`, 10003 bytes) | yes | multicolor |
| Advanced Art Studio (`.ocp`, 10018 bytes) | yes | multicolor |
| Art Studio (`.art`, 9009 bytes) | yes | hires |
| Doodle! (`.dd`, `.ddl`, 9218 bytes) | yes | hires |
| Amica Paint (`.ami`, packed) | yes | multicolor |
| FLI Graph 2.2 (`.bml`, `.fli`, 17474 bytes), the file the SDK's `fx::Fli` takes | yes | FLI |
| AFLI-editor 2.0 (`.afl`, 16386 bytes), which `fx::Fli` takes, too | yes | AFLI |
| Bytes (`.bin`): dots, colors of the screen, and in multicolor the color RAM and the background, each in its own file. FLI: the 8 screens in one file, the color RAM, and the background of each line; IFLI: both bitmaps in one file, both pictures' 16 screens in another. Characters: the set, the screen, and the color RAM followed by the background and the shared colors | | all but PETSCII |
| PETSCII bytes (`.bin`, `.pet`, 2002 bytes): characters, colors, border, background | yes | PETSCII |
| PETSCII as Rust (`.rs`): the codes and the colors as tables, for a program of the SDK | | PETSCII |
| A C64 program (`.prg`) that shows the picture: LOAD and RUN, a key ends it | | all |
| PNG, 320 x 200 dots as the C64 shows them | as a photo | all |

The IDE knows a C64 picture by its length (Amica Paint by its name, since packed files differ in length), so a file of one of these lengths
with another name works, too. **Image > Export…** asks for the format by the file's type.

The program that shows the picture is the IDE's own, in `c64/cc64-viewer` (MIT or Apache-2.0, as you like): it is about 30 KB, since the
picture lies in it as the graphics chip reads it, an IFLI picture about 46 KB. Its FLI, AFLI and IFLI work on PAL and NTSC C64s, the
first NTSC ones (6567R56A) too: the program finds out which one it runs on.

### Keys in the image editor

| Keys | What |
|---|---|
| P, L, R, B, E, D, F, A | Pencil, line, rectangle, filled rectangle, ellipse, filled ellipse, fill, airbrush |
| U, O, Shift+O, Shift+F | Curve, polygon, filled polygon, gradient fill |
| K | Background of lines (FLI) |
| I, S | Pick color, rectangle selection |
| M, Shift+M, W | Mirror left and right, top and bottom; without seams |
| Shift+S | Keep the second color (stencil) |
| H, V, T | Flip horizontally, flip vertically, rotate the brush 90° |
| ], [ | The brush twice as big, half as big |
| Shift+T | Text as a brush |
| Ctrl+arrows, Ctrl+Shift+arrows | Move the picture by a dot, by a field |
| Z | Magnifier |
| Enter, double click | End a polygon |
| Delete | Clear the selection, or the picture |
| Ctrl+Shift+F | Fix colors |
| C, G | Show clashes, show the grid |
| Ctrl+=, Ctrl+- | Bigger, smaller. Also Ctrl and the mouse wheel |
| Arrows, Space | Move the mark by one dot; draw there, as a click does |
| Escape | Drop the brush, or stop what is being drawn |
| Ctrl+X, Ctrl+C, Ctrl+V, Ctrl+A | Cut, copy, paste a brush, take the whole picture |
| Shift+N, Ctrl+E | New layer, merge it down |
| Ctrl+], Ctrl+[, Alt+], Alt+[ | Move the layer up, down; draw on the one above, below |

## Music

**Project > Add New Music…** makes a song file in the folder `assets` (`music.song.ron`) and opens it in the tracker. A new file has a
short tune of three voices, three instruments and a sound effect, so that **Music > Play Tune** (Space) has something to play. What you hear
is the C64's own player, running on an emulated 6502 with reSID: the same bytes play in your program.

![The tracker](pictures/tracker.png)

A file holds **tunes**, **patterns**, **instruments** and **sound effects**. A tune has an **orderlist** for each of the C64's three
voices: the patterns that voice plays, one after the other. A pattern is a list of **rows**; at the tune's **tempo** (frames for each row,
6 is 125 rows a minute in Europe) the player goes from row to row. Each voice plays its own patterns, so a bass can repeat one pattern while
the melody goes on.

**Speed** in the song's settings calls the player 2 to 8 times in each frame (multispeed): vibrato, slides and the instruments' tables
step that much more often, and the tempo counts calls, so tempo 12 at twice a frame is as fast as 6 at once. Sound effects still step once
a frame. The player's `init` sets CIA 1's timer for it; the program, the `.sid` and the `.prg` keep it.

**Second SID** gives the song three more voices, 4 to 6, on a second SID at `$D420`, `$D500` or `$DE00`, with a filter of its own: the
patterns get six columns, each tune six orderlists, and a filter command on voices 4 to 6 changes the second SID's filter. Many C64s have
one today (SIDFX, ARM2SID, an Ultimate). When a song of the project has a second SID, the IDE starts VICE with one at the same address. On
a C64 without it, the second SID's addresses are only the first one's again. Switching it off takes voices 4 to 6 away; Ctrl+Z brings them
back.

On the left are the tune, its orderlists and the song's settings; in the middle the patterns that the voices play at the chosen places of
their orderlists; on the right the instrument and what the SID does.

### Patterns

A row has three parts: `C-4 01 425` is the note C in octave 4 with instrument 01 and command 4 with the value 25. `...` is nothing,
`===` ends the note: the gate goes off and the note fades with its release. `+++` switches the gate on again without a new note: the
envelope begins once more, the pitch and the instrument's tables go on.

Click into a pattern, or press Tab to go from voice to voice. In the note's column the keys of the PC are a piano: Z to M are the
octave that the bar shows, S, D, G, H, J the black keys between them, and Q to P with 2, 3, 5, 6, 7, 9, 0 the octave above. 1 ends a note,
Shift+1 writes `+++`.
The note sounds while you hold the key. In the other columns type hexadecimal digits. The cursor goes on by **Step** rows.

| Command | What it does with the value XY |
|---|---|
| 1, 2 | Slide up, down: XY times 4 each frame |
| 3 | Tone portamento: the note isn't played again, the frequency glides to it by XY times 4 each frame. 300: at once, a tied note |
| 4 | Vibrato: X frames up and down, Y deep |
| 5, 6 | Attack/decay, sustain/release |
| 7 | Waveform, until the next note |
| 8 | Pulse width: XY0 |
| 9 | Filter cutoff |
| A | Resonance (X) and the voices that go through the filter (Y: 1, 2, 4 added) |
| B | Filter: 10 low pass, 20 band pass, 40 high pass, added for a mix |
| C | Volume, 0 to F |
| D | The wave, pulse and filter tables of instrument XY begin, those it has; the note stays. For a chord or a pulse sweep in the middle of a note |
| E | Funktempo for all voices: rows of X frames and of Y frames in turn, from this row on. E00: the last ones again |
| F | Tempo: frames for each row. With 80 added only for this voice (F86: this voice 6 frames); F00: funktempo again |

**Tempo and groove.** Each voice counts its own rows, so command F with 80 added gives one voice a tempo of its own. A tune's **Tempo**
can also be a **groove**: several values that the rows take in turn, like `4 4 6` (2 to 8 values). Funktempo (command E) is a groove of two.

**Orderlists.** `00 01 +5 02 loop 0`: pattern 00, then 01, then 02 five semitones higher, then again from the first entry. `-3` and `+0`
transpose the patterns after them, `end` lets the voice stop. A song has up to 190 patterns, `00` to `BD`. Click an entry to see its pattern; **New Pattern** puts an empty one after it,
**Remove Pattern from Orderlist** takes it away.

### Instruments

| Setting | What it does |
|---|---|
| Attack, decay, sustain, release | The envelope, 0 to F each: how fast a note begins, falls to its loudness and fades when it ends |
| Gate off | Frames before the next note in which the gate is off, so that the release is heard |
| Hard restart | In those frames the envelope also gets the song's **Hard restart** values (usually 00 00), so that each note begins clean. Without it, notes can stumble on a real SID |
| First frame | The waveform of each note's first frame, before the wave table begins: 09 resets the oscillator with the test bit, so that each note begins the same; FF keeps the waveform with the gate on; 00 is nothing |
| Vibrato | After **Delay** frames the pitch goes up and down, **Speed** frames each way, **Depth** 0 to F |
| Wave | One step each call of the player: the waveform (11 triangle, 21 saw, 41 pulse, 81 noise, with the gate) and the pitch: `+0` the note, `+12` an octave higher, `=` as before, or a note like `C-7` for drums. `..` keeps the waveform. `wait 3 +12`: 3 frames without a change, then the pitch. `loop 1` goes back to step 1. An arpeggio: `41 +0`, `41 +4`, `41 +7`, `loop 0` |
| Pulse | `set 800` the pulse width (000 to FFF), `sweep +20 30` changes it for 30 frames, `loop 1` |
| Filter | `set low 80 F 1`: low, band, high, a mix like `low+high`, or `off`; the cutoff, the resonance, and the voices. `cutoff 60` only the cutoff. `sweep -2 40` |

**Music > New Instrument from Library** adds an instrument made for one technique, also with a pattern that shows it: the hard-restart
bass, chords as fast arpeggios (major, minor), the pulse-width lead, the filter bass, drums from the noise and a pitch that falls (kick,
snare), a flute with a vibrato that waits, and a lead that glides. The **Library** part of the instrument tells what each one does and who
made the technique known; **Listen** plays its pattern. None of them copies a song.

The piano below the patterns plays the instrument on the voice of the cursor: four octaves around the one of the PC's keys, each key
with the PC key that plays it, in your keyboard's layout. While a tune plays, the notes that the voices play light up in their colors:
voice 1 blue, 2 orange, 3 green, and 4 to 6 as 1 to 3. A MIDI keyboard works like the keys of the PC: **Music > MIDI Input**.

### Sound effects

**Sound Effects** (above the patterns, or Music > New Sound Effect) shows the designer. An effect has one step for each frame: its
frequency, its waveform and its pulse width. Begin with one of the presets (blip, coin, jump, laser, shot, explosion, hit, power-up, alarm,
engine, teleport, menu select, kick, snare, hi-hat), then draw the frequency with the mouse and click the waveforms on and off. **Play** plays
it as your program will. **Random** (Music > Random Sound Effect) makes a new one; **Mutate** (Ctrl+Shift+M) changes the shown one a little,
each time differently: press it until you like what you hear, Ctrl+Z goes back.

![The sound effect designer](pictures/effects.png)

An effect borrows its **voice** from the music while it sounds, and gives it back afterwards. One that sounds is only interrupted by an
effect with the same or a higher **priority**.

### What it costs

While something plays, the right side shows the **raster time**: how many of a frame's 19,656 cycles the player needs, on average and at
most; at a speed above 1, those of all calls in the frame. A raster line has 63 cycles. **Memory** says how many bytes the player and the song take from $A000 on. The oscilloscope, the voices'
loudness and the SID's registers show what the SID does, and the second SID's below them. A click on a voice's name mutes it, Ctrl and a click hears only that one.

### In your program

For a song file `assets/music.song.ron`:

```rust
assets::music::TITLE.play();      // a tune: its name in the file
assets::music::COIN.play();       // a sound effect
c64::sound::stop_tune();
```

The SDK's `SidTune` puts the player and the song at $A000 when the tune begins, and calls it 50 times a second, or as often as
**Speed** says: the IDE gives it a SID file whose tunes set CIA 1's timer. Your program must end
before $A000; the **Memory Map** shows the place and says so if it doesn't. A sound effect starts the player in silence if no tune plays.

### Import and export

**Music > Import Song…** reads a song of GoatTracker 2 (`.sng`), SID Factory II (`.sf2`, its standard driver 11) or CheeseCutter 2 (`.ct`) into
the song file that is open; it takes its place, and Ctrl+Z brings the old one back. What couldn't come over, or only nearly, is listed
afterwards. **Music > Export Song…** writes the song as:

| Ending | What |
|---|---|
| `.sid` | A PSID file with all tunes, which SID players on the PC and on the C64 play: version 2NG, or 3 with a second SID |
| `.prg` | A C64 program that plays the song by itself: load it and RUN |
| `.wav` | The sound of the tune that is shown, ten minutes at most, ending where it begins again |
| `.sng` | A GoatTracker 2 song |

**Music > Song Formats…** shows what each format can do, and how near the songs that were tried sound after the import:

| Format | Import | Export | SID player | How near |
|---|---|---|---|---|
| GoatTracker 2 | yes | yes | — | 99.4 % of GoatTracker's 14 examples; there and back 99.5 % |
| SID Factory II | driver 11 | — | every driver | 89.6 % of 53 songs; 1 song too big for ours |
| CheeseCutter 2 | the tune that was open | — | yes | 94.0 % of 14 songs, the multispeed ones too |
| SID-Wizard | not yet | — | — | — |

"How near" is measured by playing a song for a minute with its own player and, imported, with ours, and comparing the SID's registers frame
by frame: the share of the frames in which a voice sounds the same note, one frame earlier or later allowed. What differs: ours has one
vibrato depth for all notes; it slides between rows, not in a row's first frame (imports make the slides a little faster to make up for it);
filter sweeps finer than ours, tempo programs of more than 8 rows and commands that ours doesn't have (SID Factory II's fret slide,
CheeseCutter's detune) are left out. A song whose instruments need more than 508 steps in their wave tables, or 254 in their pulse or
filter tables, doesn't fit and is refused. GoatTracker has one SID and no multispeed of its own: the export leaves voices 4 to 6 out, and
says which speed to choose when GoatTracker packs the song.

### The SID player

**File > Open SID File…** plays a `.sid` file, and songs of SID Factory II and CheeseCutter with their own player. It shows what the file
says (name, author, addresses, PAL or NTSC, the SID), plays each tune, and shows the voices and registers as the tracker does. **Analyse**
lists the techniques the player uses in a tune (hard restart, arpeggios, pulse and filter sweeps, vibrato, slides, samples) and on which
voices; **Save as WAV** records it. A `.sid` file in the project opens here, too.

### The text behind it

```
patterns: [
    [ // 00
        "E-4 01 ...",
        "... .. ...",
```

Each row is a line, each table step a string. F7 shows the text, Shift+F7 the tracker again.

### Keys in the tracker

| Keys | What |
|---|---|
| Space, Shift+Space | Play the tune, play from the shown patterns on; Space again or Escape stops |
| Scroll Lock | The cursor follows the music |
| Z to M, Q to P | Notes |
| 1 | End the note (`===`) |
| Shift+1 | The gate on again (`+++`) |
| 0 to 9, A to F | Instrument and command |
| Arrows, Page Up, Page Down, Home, End | Move; with Shift choose rows |
| Tab, Shift+Tab | Next voice, previous voice |
| Delete, Insert, Shift+Delete | Clear, insert a row, delete the row |
| Ctrl+Up, Ctrl+Down | Transpose a semitone: the chosen rows, or the whole pattern |
| Ctrl+Shift+Up, Ctrl+Shift+Down | Transpose an octave |
| \*, / | Octave up, down (on the number block) |
| +, - | Next instrument, previous instrument |
| Ctrl+Page Down, Ctrl+Page Up | The voices' next and previous patterns |
| Ctrl+1, Ctrl+2, Ctrl+3 | Mute a voice |
| Ctrl+Alt+1, Ctrl+Alt+2 | Tracker, sound effects |
| Ctrl+Enter | Play the sound effect |
| Ctrl+X, Ctrl+C, Ctrl+V, Ctrl+A | Cut, copy, paste rows, choose the whole pattern |

Not there yet: songs of SID-Wizard.

## Size

A C64 has little memory. **Size** shows after each build:

- how much memory is taken by the program and its variables, and how much is free. Keep the mouse on the bar to see the addresses.
- which parts take the most space, for example your own code or the printing of numbers.
- the biggest functions and tables. Type into **Filter** to find one.

**Memory Map** shows all 64 KB: your program, its variables and stack, and the places where the SDK puts graphics while the program runs,
which Size doesn't know. If two things need the same place, it says so, and it is in the **Error List**. An example: the SDK has room for
32 shapes of sprites at a time. For a program with menus (`ui`) it shows the desk's picture or the terminal's, the pointer's sprites, and
where menus and boxes keep what they cover; the desk and the terminal in 80 columns draw where `under_kernal!` would put code.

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
# true: a third smaller, but an error stops the program without saying why.
small = false

[vice]
# "pal" (Europe, 50 pictures per second) or "ntsc" (America, 60).
model = "pal"
# A RAM expansion in the cartridge port, for the SDK's expansion::find(): "reu" (128 to 16384 KB)
# or "georam" (64 to 4096 KB), and its size in KB. Without these lines: none.
# expansion = "reu"
# expansion-size = 512
```

`expansion` gives the VICE that Run and Debug start a RAM expansion: `"reu"`, Commodore's RAM Expansion Unit, which copies
by itself, one byte in every cycle, or `"georam"`, which shows a page of 256 bytes at `$DE00`. `expansion-size` is its size in KB:
128, 256, 512, 1024, 2048, 4096, 8192 or 16384 for an REU, 64 to 4096 for a GeoRAM. Without `expansion` VICE has none, whatever
its own settings say. A project with an expansion has `format = 2`: older versions of the IDE don't know it. VICE's menu has
the same under Settings > Cartridge.

The disk's name and the files on it are in `Cargo.toml`, with explanations. A disk for drive 9, 10 or 11 is a
`[[package.metadata.c64.disks]]` with its `drive`; a file goes onto it with `drive = 9`. The build makes each disk, and Run and
Debug put each into a 1541 of its own, with its true emulation: VICE keeps such a disk as it was when it went in, so the IDE
starts a new VICE each time. Each build writes the disks anew into `build`: what a program saved on them, a database for
instance, is gone at the next start. Typing `RUN` in VICE starts the program again with what is on them. Projects also build without the IDE, with
`cargo c64 build` (`--small` for `small = true`).

`small` leaves the texts of error messages out and puts code that repeats into subroutines: the example *game* needs it to fit
below its music at `$A000`. Debug information (`debug = 2` in `Cargo.toml`, for the debugger) doesn't make it bigger: the
small build shrinks a program with it as far as one without.

## Help

As in Visual Studio, help opens in the browser, in the IDE's language.

- **Help > View Help** (Ctrl+F1): this manual.
- **Help > C64 Hardware Reference**: memory, the processor, the VIC, the SID, the CIAs, interrupts and their times; what the
  examples use.
- **Help > SDK Guide**: the SDK's own documentation, a website in English and German: your first program, the machine,
  graphics, joystick and keyboard, sound, interrupts, memory, disks, demo effects and finding mistakes; the examples with their
  pictures, and tools to try things out (a sprite editor, the 16 colours, the SID's envelope). It came with the IDE, from the
  SDK's release that its SDK is based on (Setup names it).
- **Help > SDK Reference**: every function, type and constant of the SDK, with its explanation and a sample: the API part of the
  same website, at once. An SDK you chose in Setup brings its own website if it came from the SDK's installer (its folder `doc`
  beside `c64-rs`). A clone of the SDK's repository has none: there **SDK Guide** shows the IDE's own, and **SDK Reference** is
  built with rustdoc from that SDK. The first time takes some seconds; Output shows what happens. The compiler for the C64 has no
  rustdoc, so this needs Rust for the PC as well, with the version the SDK names in its `rust-toolchain.toml`: install `rustup`
  (rustup.rs) and then `rustup toolchain install` with that version. The IDE only reads the SDK; what it builds goes into
  `%LOCALAPPDATA%\clockcycle\reference`.
- **Help > Courses**: the [lessons](#lessons), on the right.

## Menus, toolbar and windows

Everything the IDE can do is in its menus, with the shortcut beside it. The toolbar has what is needed most; keep the mouse on a
button to see its name.

![The Edit menu](pictures/menu.png)

| Menu | What is in it |
|---|---|
| **File** | Projects, also the last ones; saving and closing |
| **Edit** | Undo, clipboard, find and replace, also in all files, bookmarks, and what helps with code: going to a definition, renaming, formatting, comments |
| **View** | Code or designer of a file with sprites, maps, a picture or music; brings back a window you have closed with ×, also Find Results and the Bookmark Window; the lessons; navigate backward and forward; the next and previous location; toolbar and cycle counts on and off |
| **Project** | New sprites, maps, pictures, music, files and folders, the project's settings, Setup's SDK for the project |
| **Sprite** | Only while the sprite editor is in front: everything for sprites and their frames |
| **Map** | Only while the map editor is in front: characters, tiles, maps, objects, tools, preview |
| **Image** | Only while the image editor is in front: import, export, modes, tools, pens, mirror, flips, moving, text, colors, a picture to trace, clashes |
| **Music** | Only while the tracker is in front: playing, patterns, tunes, instruments, sound effects, voices, MIDI, export |
| **Build** | Build without running, rebuild, clean, check a lesson's exercise, stop a build |
| **Debug** | Starting a program with and without the debugger, steps, breakpoints, and the debugger's windows |
| **Tools** | Setup with the language, starting the Rust help anew, connecting Claude, Options |
| **Window** | The open files |
| **Help** | This manual, the C64's hardware, the SDK's reference: in the browser; the courses |

With the keyboard: Alt and the underlined letter open a menu, for example Alt+F for **File**. Then the underlined letters or the
arrow keys go on, Enter chooses, and Escape closes. Alt alone goes to the menu bar. A click with the right button on a file or
in the editor opens a menu with what fits there.

Tab reaches every window, also those that only show something, such as **Size** or **Output**; the arrow keys then scroll them.
Lists, tabs and the tracker's patterns tell a screen reader what they are and what is chosen.

## Keys

Those of the debugger are in [its chapter](#the-debugger), those of the sprite editor in [theirs](#keys-in-the-sprite-editor), those of the map editor [there](#keys-in-the-map-editor), those of the image editor [in its chapter](#keys-in-the-image-editor), those of the tracker [with the music](#keys-in-the-tracker). They are those of Visual Studio. Ctrl+K, Ctrl+D means: one after the other.

| Keys | What |
|---|---|
| F5 | Save all, build, and debug in VICE |
| Ctrl+F5 | The same without the debugger |
| F9, Ctrl+F9, Ctrl+Shift+F9 | Breakpoint on or off in this line, switch it off and on, delete all |
| Ctrl+Alt+P | Attach the debugger to a program that runs already |
| Ctrl+Alt+U | What the debug information lacks (Modules) |
| Ctrl+Shift+B | Save all and build |
| Ctrl+Alt+F7 | Save all and build anew: the project's compiled code first goes away |
| Ctrl+Break | Stop the build |
| Ctrl+Shift+N, Ctrl+Shift+O | New project, open project |
| Ctrl+Shift+A | Add a new file |
| Ctrl+S, Ctrl+Shift+S | Save this file, save all |
| Ctrl+F4 | Close the file |
| Ctrl+Tab, Ctrl+Shift+Tab | Next file, previous file |
| Ctrl+Alt+L, Ctrl+Alt+O | Project explorer, output |
| Ctrl+Z, Ctrl+Y | Undo, redo |
| Ctrl+F, Ctrl+H, Ctrl+G | Find, replace in this file; go to a line |
| Ctrl+Shift+F, Ctrl+Shift+H | Find in files, replace in files |
| Ctrl+-, Ctrl+Shift+- | Navigate backward, navigate forward; also the mouse's side buttons |
| Ctrl+K, Ctrl+K | A bookmark on this line, or none |
| Ctrl+K, Ctrl+N and Ctrl+K, Ctrl+P | Next bookmark, previous bookmark |
| Ctrl+K, Ctrl+L | Delete all bookmarks |
| Ctrl+K, Ctrl+W | Bookmark Window |
| Ctrl+Space | Complete a name |
| F12, Shift+F12 | Go to where a name comes from, show where it is used |
| Ctrl+R, Ctrl+R | Rename, in all files |
| Ctrl+. | Suggestions for a mistake (light bulb) |
| Ctrl+K, Ctrl+D | Format the file (with rustfmt, which comes with Rust from rustup.rs; the compiler for the C64 has none) |
| Ctrl+K, Ctrl+C and Ctrl+K, Ctrl+U | Make comments of the chosen lines, and take that back |
| F7, Shift+F7 | Sprites, maps, pictures, music: show the text, show the editor. Markdown: show the text, show the page |
| F8, Shift+F8 | Next and previous line of Find Results while it is shown; else next and previous error |
| F2, Delete | In the project explorer: rename, move to the recycle bin |
| Ctrl+F1 | This manual |
