# ClockCycleIDE manual

ClockCycleIDE is for writing Commodore 64 programs in Rust, with the C64 SDK. This manual describes what is there today: projects,
the editor, building, running in VICE, and the debugger. The editors for graphics and music come later.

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

## Size

A C64 has little memory. **Size** shows after each build:

- how much memory is taken by the program and its variables, and how much is free. Keep the mouse on the bar to see the addresses.
- which parts take the most space, for example your own code or the printing of numbers.
- the biggest functions and tables. Type into **Filter** to find one.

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
| **View** | Brings back a window you have closed with ×; next and previous error; toolbar on and off |
| **Project** | New files and folders, the project's settings |
| **Build** | Build without running, stop a build |
| **Debug** | Starting a program with and without the debugger, steps, breakpoints, and the debugger's windows |
| **Tools** | Setup, starting the Rust help anew |
| **Window** | The open files |

With the keyboard: Alt and the underlined letter open a menu, for example Alt+F for **File**. Then the underlined letters or the
arrow keys go on, Enter chooses, and Escape closes. Alt alone goes to the menu bar. A click with the right button on a file or
in the editor opens a menu with what fits there.

## Keys

Those of the debugger are in [its chapter](#the-debugger). They are those of Visual Studio. Ctrl+K, Ctrl+D means: one after the other.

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
| F8, Shift+F8 | Next error, previous error |
| F2, Delete | In the project explorer: rename, move to the recycle bin |
