# Keyboard and joystick

A square that the joystick in port 2 moves, or the cursor keys; fire or the space bar gives it another
colour. Letters you type appear below.

![What it shows](picture.png)

## Why it works

The program runs in a loop that waits for each new picture: `vic::wait_frames(1)` returns 50 times a
second on a European C64, 60 times on an American one. In each round it asks what is pressed **now**.
That is how games read their controls: not "tell me when a key comes", but "what is down at this moment".

The joystick is five switches, read through the **CIA** chip at `$DC00`: up, down, left, right and
fire. `joystick::port2()` gives all five at once.

Fire changes the colour once when it goes down, not in every picture while it is held: the program
keeps what fire was in the last round (`fire_before`) and reacts only to the change. Without that the
colour would race through all 16 while you hold the button.

The keyboard is a matrix of 8 × 8 wires, also on the CIA. The KERNAL scans it in its interrupt and
puts each new key into a buffer of 10; `keyboard::key()` takes the next one, as a `Key`: `Key::Left`,
`Key::Char('a')` and so on. So the keys are a queue, unlike the joystick: none gets lost when the
program is busy for a moment.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07E7` | the text screen; the square is character 160 |
| `$D800`–`$DBE7` | the colour of each place |
| `$DC00`, `$DC01` | CIA 1: the joystick in port 2, the keyboard's rows |
| `$0277`–`$0280`, `$C6` | the KERNAL's keyboard buffer and how many keys are in it |

## The SDK

| What | Does |
|---|---|
| `joystick::port2()` | `.up()`, `.down()`, `.left()`, `.right()`, `.fire()` |
| `keyboard::key()` | the next key from the buffer, or `None` |
| `vic::wait_frames(1)` | waits for the next picture |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | a character and its colour at a place |

## Try this

- Let the square leave a trail: don't clear its old place.
- Move it diagonally faster than straight: what does `left && up` need?
- Port 1 is `joystick::port1()`. Let two squares move, one for each port.
