//! Time step evolution of cellular automata.

use crate::grid::Grid;
use crate::neighborhood::NeighborhoodType;
use crate::rule::TransitionFn;

/// A generation is a snapshot of the grid at a point in time.
#[derive(Clone)]
pub struct Generation {
    pub step: u64,
    pub grid: Grid,
}

impl Generation {
    pub fn new(grid: Grid) -> Self {
        Generation { step: 0, grid }
    }

    pub fn advance(&self, rule: &TransitionFn, ntype: NeighborhoodType) -> Generation {
        let w = self.grid.width();
        let h = self.grid.height();
        let mut new_grid = Grid::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let new_state = crate::rule::apply_rule(rule, &self.grid, x, y, ntype);
                new_grid.set_cell(x, y, new_state);
            }
        }
        Generation { step: self.step + 1, grid: new_grid }
    }

    pub fn population(&self) -> usize {
        self.grid.alive_count()
    }

    pub fn is_empty(&self) -> bool {
        self.grid.alive_count() == 0
    }

    pub fn is_stable(&self, other: &Generation) -> bool {
        self.grid == other.grid
    }
}

/// Run a simulation for N steps.
pub fn simulate(grid: Grid, rule: TransitionFn, ntype: NeighborhoodType, steps: u64) -> Vec<Generation> {
    let mut gens = Vec::new();
    let mut current = Generation::new(grid);
    gens.push(current.clone());
    for _ in 0..steps {
        current = current.advance(&rule, ntype);
        gens.push(current.clone());
    }
    gens
}

/// Find when the simulation stabilizes (oscillation period or still life).
/// Returns (step_where_stable, period).
pub fn find_stabilization(grid: Grid, rule: TransitionFn, ntype: NeighborhoodType, max_steps: u64) -> Option<(u64, u64)> {
    let gens = simulate(grid, rule, ntype, max_steps);
    for i in 0..gens.len() {
        for period in 1..=4 {
            if i + period < gens.len() && gens[i].grid == gens[i + period].grid {
                return Some((i as u64, period as u64));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::CellState;
    use crate::rule::conway_rule;

    fn make_grid(w: usize, h: usize, cells: &[(usize, usize)]) -> Grid {
        let mut g = Grid::new(w, h);
        for &(x, y) in cells {
            g.set_cell(x, y, CellState::Alive);
        }
        g
    }

    #[test]
    fn test_generation_step_zero() {
        let g = Generation::new(Grid::new(3, 3));
        assert_eq!(g.step, 0);
    }

    #[test]
    fn test_generation_advance_increments() {
        let g = Generation::new(Grid::new(3, 3));
        let next = g.advance(&conway_rule(), NeighborhoodType::Moore);
        assert_eq!(next.step, 1);
    }

    #[test]
    fn test_generation_population() {
        let g = Generation::new(make_grid(5, 5, &[(1,1),(2,2)]));
        assert_eq!(g.population(), 2);
    }

    #[test]
    fn test_generation_is_empty() {
        let g = Generation::new(Grid::new(3, 3));
        assert!(g.is_empty());
    }

    #[test]
    fn test_generation_not_empty() {
        let g = Generation::new(make_grid(3, 3, &[(1,1)]));
        assert!(!g.is_empty());
    }

    #[test]
    fn test_is_stable_same() {
        let g1 = Generation::new(make_grid(3, 3, &[(1,1)]));
        let g2 = Generation::new(make_grid(3, 3, &[(1,1)]));
        assert!(g1.is_stable(&g2));
    }

    #[test]
    fn test_is_stable_different() {
        let g1 = Generation::new(make_grid(3, 3, &[(1,1)]));
        let g2 = Generation::new(make_grid(3, 3, &[(2,2)]));
        assert!(!g1.is_stable(&g2));
    }

    #[test]
    fn test_simulate_length() {
        let gens = simulate(Grid::new(3, 3), conway_rule(), NeighborhoodType::Moore, 5);
        assert_eq!(gens.len(), 6);
    }

    #[test]
    fn test_simulate_empty_stays_empty() {
        let gens = simulate(Grid::new(5, 5), conway_rule(), NeighborhoodType::Moore, 10);
        for g in &gens {
            assert!(g.is_empty());
        }
    }

    #[test]
    fn test_blinker_oscillates() {
        // Blinker: period 2 oscillator
        let grid = make_grid(5, 5, &[(1,2),(2,2),(3,2)]);
        let gens = simulate(grid, conway_rule(), NeighborhoodType::Moore, 2);
        assert_eq!(gens[0].population(), 3);
        assert_eq!(gens[1].population(), 3);
        assert_eq!(gens[2].population(), 3);
        // gen 0 and gen 2 should be the same
        assert!(gens[0].is_stable(&gens[2]));
    }

    #[test]
    fn test_block_still_life() {
        let grid = make_grid(5, 5, &[(1,1),(2,1),(1,2),(2,2)]);
        let gens = simulate(grid, conway_rule(), NeighborhoodType::Moore, 3);
        assert!(gens[0].is_stable(&gens[1]));
    }

    #[test]
    fn test_find_stabilization_block() {
        let grid = make_grid(5, 5, &[(1,1),(2,1),(1,2),(2,2)]);
        let result = find_stabilization(grid, conway_rule(), NeighborhoodType::Moore, 10);
        assert!(result.is_some());
        let (step, period) = result.unwrap();
        assert_eq!(step, 0);
        assert_eq!(period, 1);
    }

    #[test]
    fn test_find_stabilization_blinker() {
        let grid = make_grid(5, 5, &[(1,2),(2,2),(3,2)]);
        let result = find_stabilization(grid, conway_rule(), NeighborhoodType::Moore, 20);
        assert!(result.is_some());
    }

    #[test]
    fn test_advance_preserves_size() {
        let g = Generation::new(Grid::new(7, 5));
        let next = g.advance(&conway_rule(), NeighborhoodType::Moore);
        assert_eq!(next.grid.width(), 7);
        assert_eq!(next.grid.height(), 5);
    }
}
