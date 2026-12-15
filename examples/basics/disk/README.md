# Disk I/O

Three levels are files on the disk; the program loads them one after the other and draws them. The high
score is a file on the disk too: it is read at the start, and a new one is saved and read back.

![What it shows](picture.png)

## Why it works

A C64 doesn't load from its own memory but from the **1541**, a disk drive with a processor of its own,
over a slow serial cable. The KERNAL in ROM knows how to talk to it: open a file by its name, read bytes,
close it. `file::load` does all three.

The build makes a disk image, `build/disk.d64`, with the program and the files from `levels/`.
`example.toml` lists them, and the IDE writes them into `Cargo.toml`:

```toml
[package.metadata.c64]
disk-name = "levels"

[[package.metadata.c64.files]]
path = "levels/level1.txt"
name = "level1"
type = "data"
```

Run starts the disk, not only the program, so the files are there. The drive's light is on while it
loads: that takes a few seconds, as on a real C64.

Saving is `file::replace`: a disk can't have two files with the same name, so the old high score goes
first. The second start of the program finds it.

## Memory

| Address | What |
|---|---|
| in the program | 200 bytes for a level, 2 for the high score: the files are loaded there |
| `$0400`–`$07E7` | the text screen, where the levels are drawn |
| on the disk | 35 tracks of 17 to 21 blocks of 256 bytes: 664 blocks free on an empty disk |

## The SDK and the IDE

| What | Does |
|---|---|
| `file::load(name, &mut bytes)` | reads a file; how many bytes |
| `file::replace(name, &bytes)` | writes a file, in place of the old one |
| `file::Error` | what went wrong, as text: no disk, no such file, the disk is full |
| `[package.metadata.c64]` in `Cargo.toml` | the disk's name and files |

## Try this

- Draw a fourth level in `levels/`, add it to `Cargo.toml` and to `LEVELS`.
- Save the time it took instead of the points.
- Keep the three best scores in one file of 6 bytes.
