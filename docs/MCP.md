# ClockCycleIDE for Claude: the MCP server

`cc-mcp` gives Claude, or any other program that speaks the Model Context Protocol, what the IDE can do without its window. It
builds and runs projects, looks into VICE, exports assets, runs the gallery and keeps the lessons up to date with the SDK. It
speaks JSON-RPC on its standard input and output and uses the same crates as the IDE: what it builds is what the IDE builds.

## Where it is

The installer puts it beside the IDE: `%LOCALAPPDATA%\ClockCycleIDE\cc-mcp.exe`, with the courses and the tool host (`cc-toolhost.exe`,
which runs the compiler) in the same folder. **Tools > Connect Claude** in the IDE shows the path and copies the command for Claude
Code or the lines for Claude Desktop.

It needs what the IDE needs (the compiler, the SDK, VICE 3.10) and takes them from the IDE's settings in
`%APPDATA%\com.clockcycle.ide\settings.json`: set the IDE up first (**Tools > Setup**).

To build it from the repository:

```powershell
cargo build --release -p cc-mcp
```

That one is `target\release\cc-mcp.exe`. It takes the courses and the tool host from the repository it was built in
(`app\src-tauri\resources\cc-toolhost`, from `scripts\build-toolhost.ps1`).

| Argument | What |
|---|---|
| `--courses DIR` | The courses to read and propose changes to. Default: the folder chosen in the IDE's Setup, else the repository's `courses` when it was built there, else those beside it |
| `--settings DIR` | Another folder with a `settings.json`, as the IDE writes it |
| `--toolhost FILE` | Another `cc-toolhost` |
| `api-snapshot` | Instead of the server: writes `courses/sdk-api.txt`, the SDK's public items that the lessons are written against |

## Claude Code

```powershell
claude mcp add clockcycle -- "$env:LOCALAPPDATA\ClockCycleIDE\cc-mcp.exe"
```

With `--scope project` the server is in the project's `.mcp.json` for everybody who works on it. `claude mcp list` shows whether
it answers.

## Claude Desktop

In `%APPDATA%\Claude\claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "clockcycle": {
      "command": "C:\\Users\\you\\AppData\\Local\\ClockCycleIDE\\cc-mcp.exe",
      "args": []
    }
  }
}
```

Then start Claude Desktop again.

## The tools

| Tool | What it does |
|---|---|
| `sdk_inventory` | The SDK's version, commit and crates; which public items are new or gone since `courses/sdk-api.txt`; lessons whose `sdk` the version doesn't fit. With `items`, all items |
| `learning_list` | Courses and lessons: ids, files, SDK versions, steps; problems in the courses; proposals that wait |
| `learning_read` | A lesson's Markdown and its exercise's files, with their paths |
| `learning_update` | Proposes new text for a lesson's files. Nothing changes: see below |
| `learning_create` | Proposes a new lesson in a course |
| `docs_check_drift` | Builds and runs what depends on the SDK: the lessons' programs; each exercise, whose start must fail its check and whose solution must pass; the examples in VICE, dot for dot against their pictures; the code in READMEs and lessons. `parts`, `lessons` and `examples` narrow it down |
| `examples_list` | The gallery |
| `examples_run` | Builds an example, runs it in a VICE nobody sees, and gives its picture and whether it is the expected one |
| `project_build` | Builds a project: errors, warnings, size |
| `project_run_vice` | Builds a project and runs it in VICE, minimised and silent unless `show` |
| `vice_screenshot` | What that VICE shows, as a PNG |
| `vice_read_memory` | Bytes of that C64, up to 4096 |
| `vice_stop` | Ends that VICE |
| `assets_list` | A project's sprites, maps, pictures and songs |
| `assets_export` | An asset as another program's file: PNG, Koala, Art Studio, SpritePad, SID, PRG, bytes; an existing file only with `overwrite` |

The server starts at most one VICE, and ends it when Claude ends the connection.

## Changes to lessons are proposals

`learning_update` and `learning_create` never write a lesson. They check the new text as the IDE reads it: the lesson must
parse, its quizzes and `check.toml` must be valid, and every line of code in its text must be in its programs. Then they put it
aside in `courses/.proposals/` and answer with the difference. In the IDE, **Help > Courses** shows that proposals wait;
**Review** shows each file's old and new text side by side, and **Accept** or **Reject** decides. A file that has changed since
the proposal was made isn't overwritten: Accept refuses, and Claude must propose again.

A proposal is checked without the compiler. Whether its programs build and its exercise passes in VICE, `docs_check_drift`
with the lesson's id tells, after it was accepted.

## When the SDK changes

1. `sdk_inventory` says what is new and gone, and which lessons were written for an older version.
2. `docs_check_drift` says what no longer builds or behaves.
3. `learning_read`, then `learning_update` with the repaired files. Somebody reviews them in the IDE.
4. When all is well again: `cc-mcp api-snapshot`, so the next comparison begins here.
