# ClockCycleIDE manual

ClockCycleIDE is for writing Commodore 64 programs in Rust, with the C64 SDK. This manual describes what is there today: projects,
the editor, building, and running in VICE. The debugger and the editors for graphics and music come later.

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
3. Click **Run in VICE** in the toolbar or press F5.

![The IDE after a click on Run in VICE, with the size view below](pictures/run.png)

The IDE saves your files, builds the program and starts it in VICE. The first build takes some seconds longer, because the SDK is
built, too. Run it again, and it starts in the same VICE window. The finished program is in the project's folder `build`, as a
`.prg` file that also runs on a real C64.

**Stop** in the toolbar or Shift+F5 ends a build that takes too long.

## The editor

rust-analyzer helps with Rust while you type: it completes names, explains what is under the mouse, and shows mistakes. It
needs some seconds after a project was opened. The status bar at the bottom says **Rust help: ready**. A click there starts it anew.

![An explanation of println from the SDK](pictures/hover.png)

F12 jumps to where a name comes from, also into the SDK. Such files are to look at only.

## When something is wrong

![A mistake in the editor and in the error list](pictures/problem.png)

The **Error List** shows what the compiler and rust-analyzer found. Click a line, and the editor goes there. Keep the mouse on a line to
read the whole explanation. **Output** shows everything the compiler said.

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
| **Debug** | Run in VICE |
| **Tools** | Setup, starting the Rust help anew |
| **Window** | The open files |

With the keyboard: Alt and the underlined letter open a menu, for example Alt+F for **File**. Then the underlined letters or the
arrow keys go on, Enter chooses, and Escape closes. Alt alone or F10 goes to the menu bar. A click with the right button on a file or
in the editor opens a menu with what fits there.

## Keys

They are those of Visual Studio. Ctrl+K, Ctrl+D means: one after the other.

| Keys | What |
|---|---|
| F5 | Save all, build, and run in VICE |
| Ctrl+Shift+B | Save all and build |
| Ctrl+Break, Shift+F5 | Stop the build |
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
