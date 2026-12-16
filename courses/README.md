# Writing lessons

The IDE's courses, MIT or Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`): the code in them ends up in the learners' programs.
Each folder is a course; `sdk-api.txt` lists the SDK's public items the lessons were written against (`cc-mcp api-snapshot`).

## A course

`<course>/course.toml`:

```toml
title = "Graphics & Sprites"
about = "One sentence for the course list."
order = 2                # the place among the courses
badge = "Pixel Pusher"   # earned when every lesson of the course is done
```

Its lessons are `<course>/NN-<id>.md`, in the order of their numbers.

## A lesson

```markdown
+++
id = "moving"                       # unique in all courses: small letters, digits, -
title = "Flying"
sdk = "0.1"                         # the SDK versions it is for, as Cargo reads them
requires = ["first-sprite"]         # lessons to do first; they are named, nothing is locked
minutes = 25
+++

The text before the first heading is the first step.

## A step

Each `## ` heading begins a step. Markdown as usual; HTML is shown as text.
```

Code in ```` ```rust ```` blocks must be lines of the lesson's programs: the exercise's start or solution, or a program block.
A block with `...` in a line is free.

A step becomes something else with one of these blocks:

- ```` ```rust program ````: a whole `src/main.rs`. **Open it as a project** builds it and runs it in VICE.
- ```` ```quiz ````, in TOML:

  ```toml
  ask = "choice"            # or "value": a number ($D020, 0xD020, %1010, 53280), or "line": the line with the bug
  question = "Which ...?"
  choices = ["A", "B"]      # for choice
  code = """..."""          # for value and line: the code it is about; for line, the lines to choose from
  answer = 1                # choice: from 0; line: from 1; value: the number
  why = "Shown after the right answer."
  ```

- ```` ```exercise ````: the lesson's exercise, at most one, with `hints = ["...", "..."]`: one more after each failed check.

## An exercise

`<course>/<id>/`:

| File | What |
|---|---|
| `src/main.rs` and others | the start, as the learner gets it; `assets/` and `project.toml` too, if it needs them |
| `solution/...` | the same files, solved |
| `check.toml` | what the C64 must show |

```toml
frames = 50                  # when to look: frames since the program began, 50 a second

[[expect]]
what = "the border"          # for the messages: "The border should be red (2), but it is blue (6)."
at = "$d020"                 # a byte as the processor reads it ($D000-$DFFF: the chips); word = true for two
mask = 15
show = "color"               # how values are written: number, hex, color, on
equals = 2                   # or not = 2, between = [1, 5], changed_since = 20, same_since = 20
frame = 50                   # another frame than frames, for this expectation
say = "Own words; {value} is what was found."

[[expect]]
what = "sprite 0's X"
sprite = 0
field = "x"                  # x and y as the VIC counts (the screen begins at 24, 50), on, color, shape

[[expect]]
what = "the text"
text = "I can code"          # capitals or not; wherever the screen is
row = 2                      # without row: anywhere on the screen
column = 0

[[expect]]
what = "the background"
dot = [160, 20]              # a dot of the picture, from the screen's top left corner; minus: the border
equals = 0
```

The C64 is the same on every run: the same frame shows the same memory. `cargo test -p cc-learn --test courses -- --ignored`
(with `CC_LESSONS=id`) wants every exercise's start to fail its check and its solution to pass.

## In German

Every lesson is also in German, and `cargo test -p cc-learn --test courses` fails while one isn't. The learner chooses the
language in **Tools > Setup**; a lesson without a translation would be shown in English.

- `<course>/NN-<id>.de.md` beside the lesson: the same `+++` settings but `title`, the same steps in the same order, the same
  programs and quiz code, the same answers and as many choices and hints. Only the words change. Code stays as it is, its
  comments too: the exercise's files are the same in both languages.
- `course.toml` gets `[de]` with `title`, `about` and `badge`.
- Each `[[expect]]` of `check.toml` gets `[expect.de]` with `what` and, if it has one, `say`.
- Menus are named as the German IDE names them: **Erstellen > Übung prüfen**, **Als Projekt öffnen**.

The IDE checks all of this when it reads the courses, and so does a proposal from Claude: a change to a lesson changes its
translation too.
