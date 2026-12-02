# Cellular Automata

A framework for cellular automata, generic over the cell type and the rule, with a terminal app (TUI) that runs it.
Included automata: Game of Life, Brian's Brain and Langton's Ant.

## Running

```bash
cargo run -- --rule gol --file-path patterns/gol_showcase.txt
cargo run -- -r langton -f patterns/langton_showcase.txt -d 50
cargo run -- -r bb --width 60 --height 20 --edge-mode wrap
```

| Option              | Default | Description                                       |
| ------------------- | ------- | ------------------------------------------------- |
| `-r`, `--rule`      | –       | `gol`, `bb` or `langton`                          |
| `-f`, `--file-path` | random  | pattern placed in the middle of the grid          |
| `--width`           | `90`    | grid width                                        |
| `--height`          | `25`    | grid height                                       |
| `-e`, `--edge-mode` | `dead`  | `dead` (empty cells outside) or `wrap` (torus)    |
| `-s`, `--steps`     | `1000`  | number of generations                             |
| `-d`, `--delay`     | `500`   | delay between generations in ms                   |

## Controls

| Key            | Action                                  |
| -------------- | --------------------------------------- |
| `Space` / `p`  | pause / resume                          |
| `n`            | one step (when paused)                  |
| `+` / `-`      | delay ±50 ms                            |
| `Click`        | next state of the clicked cell          |
| `Ctrl+s`       | save the grid as RLE                    |
| `q` / `Esc`    | quit                                    |

## Pattern Files

Every line is a row and every character is a cell. RLE files (`.rle`) use the same characters.

| Automaton     | Symbols                                                                     |
| ------------- | --------------------------------------------------------------------------- |
| Game of Life  | `.` dead, `#` alive                                                         |
| Brian's Brain | `.` off, `#` on, `o` dying                                                  |
| Langton's Ant | `.` white, `#` black, `^ > v <` ant on white, `N E S W` ant on black        |

`patterns/` contains a showcase for each automaton (`*_showcase.txt`, 90×25) and the Gosper glider gun in RLE.

## Beyond the Specification

- **RLE.** The header is `x = <width>, y = <height>`, optionally followed by `, rule = <rule>`. If a rule is given, it must match `--rule`. Lines starting with `#` before the header are comments. Cells use the symbols above, not RLE's usual `b`/`o`.
- **Saving.** `Ctrl+s` asks for a file name in the side panel, and `Enter` saves the current grid as RLE (`.rle` is added if missing). The simulation waits while you type, and errors are shown in the panel.
- **Clicking** cycles a cell through the states in the order of the symbols in the table above. For Langton, clicking a cell with several ants leaves just its colour.
- **Several ants in one cell.** When ants walk into the same cell at once, the cell keeps all of them and shows their count (`2`–`4`). The cell changes colour once when they leave. Such cells cannot be saved as RLE.
- **Neighbour order** passed to a rule goes clockwise, starting from north: `N NE E SE S SW W NW` (Moore) and `N E S W` (von Neumann).
- **Colours.** Each automaton has its own colours in the TUI.

## Structure

```
src/
├── lib.rs              library: formats, proj_core
├── main.rs             app: chooses the cell type and rule, starts the TUI
├── cli.rs              command-line options (clap)
├── formats/
│   ├── mod.rs          parse_file: picks the format by extension
│   ├── text.rs         plain text patterns
│   └── rle.rs          reading and writing RLE
├── proj_core/
│   ├── cell.rs         Cell trait
│   ├── rule.rs         Rule trait
│   ├── neighbourhood.rs
│   ├── edge_mode.rs
│   ├── position.rs
│   ├── pattern.rs      a rectangle of cells to paste onto a grid
│   ├── grid.rs         Grid: cells, pasting, next generation, Display
│   ├── simulation.rs   grid + rule + generation counter
│   ├── error.rs        Error enum (thiserror)
│   └── automata/       gol.rs, bb.rs, langton.rs
└── tui/
    ├── app.rs          main loop, state and input
    ├── grid_view.rs    draws the grid and maps clicks to cells
    ├── info_widget.rs  side panel
    └── cell_view/      symbols and colours of each automaton
```

| Part           | Description                                                                                         |
| -------------- | --------------------------------------------------------------------------------------------------- |
| `proj_core/`   | The framework itself. It doesn't read files or draw anything.                                       |
| `formats/`     | Turns text into a `Pattern` and a `Grid` back into RLE. Depends only on `proj_core`.                |
| `cli.rs`, `tui/` | The app part (modules of `main.rs`): parsing arguments, the main loop and drawing.                |

Libraries: `clap`, `rand`, `thiserror`, `ratatui`, `crossterm`.

## Favourite Module

`tui/grid_view.rs`. Its implementation isn't complicated: it draws a frame, centres the cells inside it and puts each cell's symbol and colour into the buffer. Yet it gives really nice results, since every automaton looks good on screen without any extra code. It also remembers where the cells were drawn, so a click can be mapped back to a cell.
