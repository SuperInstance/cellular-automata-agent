# Cellular Automata Agent

[![crates.io](https://img.shields.io/crates/v/cellular-automata-agent.svg)](https://crates.io/crates/cellular-automata-agent)
[![docs.rs](https://docs.rs/cellular-automata-agent/badge.svg)](https://docs.rs/cellular-automata-agent)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> **Agent behavior modeled as cellular automata — Conway's Game of Life, custom rules, neighborhoods, and pattern detection.**

---

## The Problem

Agent cognition doesn't have to be continuous and numerical. Some of the most powerful emergent behaviors arise from simple local rules applied across a grid — exactly like cellular automata. But most agent frameworks don't provide CA primitives, forcing you to choose between full neural networks and trivial state machines.

## Why This Exists

Cellular Automata Agent bridges the gap between simple rules and emergent behavior. By modeling agent cognition on a 2D grid with configurable transition rules, neighborhoods, and pattern detection, you get the emergent complexity of CA with the type safety and composability of Rust.

## Architecture

```
  ┌──────────────────────────────────┐
  │           Grid (2D toroidal)      │
  │   ┌───┬───┬───┬───┬───┬───┐     │
  │   │ 0 │ 1 │ 0 │ 1 │ 0 │ 1 │     │
  │   ├───┼───┼───┼───┼───┼───┤     │
  │   │ 1 │ 1 │ 0 │ 0 │ 1 │ 0 │     │  CellState: Dead | Alive
  │   ├───┼───┼───┼───┼───┼───┤     │
  │   │ 0 │ 0 │ 1 │ 1 │ 0 │ 1 │     │  Neighborhood: Moore | VonNeumann
  │   └───┴───┴───┴───┴───┴───┘     │
  └──────────┬───────────────────────┘
             │
  ┌──────────▼───────────────────────┐
  │        Transition Rules           │
  │  • Conway (B3/S23)               │
  │  • HighLife (B36/S23)            │
  │  • Seeds (B2/S)                  │
  │  • Custom closure                │
  └──────────┬───────────────────────┘
             │
  ┌──────────▼───────────────────────┐
  │       Pattern Detection           │
  │  Still lifes: Block, Beehive      │
  │  Oscillators: Blinker             │
  │  Spaceships: (extensible)         │
  └──────────────────────────────────┘
```

## Installation

```toml
[dependencies]
cellular-automata-agent = "0.1"
```

## API Reference

### `Grid`

2D toroidal grid with cell state management:

```rust
use cellular_automata_agent::grid::{Grid, CellState};

let mut grid = Grid::new(10, 10);
grid.set_cell(5, 5, CellState::Alive);
assert!(grid.get(5, 5).is_alive());
```

### `TransitionFn` & Rules

Configurable transition rules:

```rust
use cellular_automata_agent::rule::*;

let conway = conway_rule();       // Classic B3/S23
let highlife = highlife_rule();   // B36/S23
let seeds = seeds_rule();         // B2/S
```

### `NeighborhoodType`

Moore (8 neighbors) and Von Neumann (4 neighbors):

```rust
use cellular_automata_agent::neighborhood::NeighborhoodType;

let moore = NeighborhoodType::Moore;
let von_neumann = NeighborhoodType::VonNeumann;
```

### `Generation`

Time-step evolution:

```rust
use cellular_automata_agent::generation::Generation;
use cellular_automata_agent::rule::conway_rule;
use cellular_automata_agent::neighborhood::NeighborhoodType;

let gen = Generation::new(grid);
let next = gen.advance(&conway_rule(), NeighborhoodType::Moore);
println!("Population: {}", next.population());
```

### Pattern Detection

```rust
use cellular_automata_agent::pattern::*;

let has_block = has_block(&grid, 3, 3);
let has_beehive = has_beehive(&grid, 2, 2);
let has_blinker = has_blinker_h(&grid, 5, 5);
```

## Usage Examples

### Example 1: Conway's Game of Life

```rust
use cellular_automata_agent::grid::{Grid, CellState};
use cellular_automata_agent::generation::Generation;
use cellular_automata_agent::rule::conway_rule;
use cellular_automata_agent::neighborhood::NeighborhoodType;

let mut grid = Grid::new(20, 20);
// Place a glider
grid.set_cell(1, 0, CellState::Alive);
grid.set_cell(2, 1, CellState::Alive);
grid.set_cell(0, 2, CellState::Alive);
grid.set_cell(1, 2, CellState::Alive);
grid.set_cell(2, 2, CellState::Alive);

let mut gen = Generation::new(grid);
for _ in 0..100 {
    gen = gen.advance(&conway_rule(), NeighborhoodType::Moore);
}
println!("Population after 100 steps: {}", gen.population());
```

### Example 2: Custom Rules

```rust
use cellular_automata_agent::grid::CellState;
use cellular_automata_agent::rule::TransitionFn;

// Day & Night rule (B3678/S34678)
let day_night: TransitionFn = Box::new(|alive, neighbors| {
    if alive {
        if matches!(neighbors, 3|4|6|7|8) { CellState::Alive } else { CellState::Dead }
    } else {
        if matches!(neighbors, 3|6|7|8) { CellState::Alive } else { CellState::Dead }
    }
});
```

### Example 3: Pattern Detection

```rust
use cellular_automata_agent::grid::{Grid, CellState};
use cellular_automata_agent::pattern::*;

// Check for stable patterns
if has_block(&grid, 3, 3) {
    println!("Found a block (still life) at (3,3)");
}
```

## Performance

| Operation | Complexity |
|-----------|-----------|
| Grid cell access | O(1) |
| Generation advance | O(W × H) |
| Pattern detection | O(n) per pattern |
| Neighbor counting | O(k) k=4 or 8 |

## License

Licensed under the [MIT License](LICENSE).

## Contributing

1. Fork the repository
2. Create a feature branch
3. Write tests
4. Push and open a Pull Request
