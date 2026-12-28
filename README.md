# Cellular Automata

A framework for cellular automata, generic over the cell type and the rule, with a terminal app (TUI) that runs it.
Included automata: Game of Life, Brian's Brain and Langton's Ant.

## Demo

### Game of Life

![Game of Life running in the terminal](docs/gol.gif)

### Brian's Brain

![Brian's Brain running in the terminal](docs/bb.gif)

### Langton's Ant

![Langton's Ant running in the terminal](docs/langton.gif)

## Running

```bash
cargo run --release -- --rule gol --file-path patterns/gol_showcase.txt --steps 100 --delay 100
cargo run --release -- -r bb --width 60 --height 20 --edge-mode wrap --delay 50 --steps 100
cargo run --release -- -r langton -f patterns/langton_showcase.txt -d 50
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

## Libraries

| Library     | Used for                                              |
| ----------- | ----------------------------------------------------- |
| `ratatui`   | drawing the terminal interface                        |
| `crossterm` | keyboard and mouse input                              |
| `clap`      | parsing command-line options                          |
| `rand`      | random starting grid when no pattern file is given    |
| `thiserror` | the `Error` enum                                      |
