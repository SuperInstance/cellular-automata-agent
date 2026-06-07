//! Transition rules for cellular automata.

use crate::grid::{CellState, Grid};
use crate::neighborhood::{NeighborhoodType, count_alive_neighbors};

/// A transition rule: (current_alive, neighbor_count) -> new_state.
pub type TransitionFn = Box<dyn Fn(bool, usize) -> CellState>;

/// Classic Conway's Game of Life rule.
pub fn conway_rule() -> TransitionFn {
    Box::new(|alive, neighbors| {
        if alive {
            if neighbors == 2 || neighbors == 3 { CellState::Alive } else { CellState::Dead }
        } else {
            if neighbors == 3 { CellState::Alive } else { CellState::Dead }
        }
    })
}

/// HighLife rule (B36/S23).
pub fn highlife_rule() -> TransitionFn {
    Box::new(|alive, neighbors| {
        if alive {
            if neighbors == 2 || neighbors == 3 { CellState::Alive } else { CellState::Dead }
        } else {
            if neighbors == 3 || neighbors == 6 { CellState::Alive } else { CellState::Dead }
        }
    })
}

/// Seeds rule (B2/S) — cells only appear with exactly 2 neighbors, never survive.
pub fn seeds_rule() -> TransitionFn {
    Box::new(|alive, neighbors| {
        if alive {
            CellState::Dead // alive cells always die in Seeds
        } else {
            if neighbors == 2 { CellState::Alive } else { CellState::Dead }
        }
    })
}

/// Day & Night rule (B3678/S34678).
pub fn day_night_rule() -> TransitionFn {
    Box::new(|alive, neighbors| {
        let birth = [3,6,7,8].contains(&neighbors);
        let survive = [3,4,6,7,8].contains(&neighbors);
        if alive {
            if survive { CellState::Alive } else { CellState::Dead }
        } else {
            if birth { CellState::Alive } else { CellState::Dead }
        }
    })
}

/// Custom B/S notation rule.
pub fn custom_rule(birth: Vec<usize>, survive: Vec<usize>) -> TransitionFn {
    Box::new(move |alive, neighbors| {
        if alive {
            if survive.contains(&neighbors) { CellState::Alive } else { CellState::Dead }
        } else {
            if birth.contains(&neighbors) { CellState::Alive } else { CellState::Dead }
        }
    })
}

/// Apply a rule to compute the next state of a single cell.
pub fn apply_rule(rule: &TransitionFn, grid: &Grid, x: usize, y: usize, ntype: NeighborhoodType) -> CellState {
    let alive = grid.get(x, y).is_alive();
    let neighbors = count_alive_neighbors(grid, x, y, ntype);
    rule(alive, neighbors)
}

/// Rule from B/S notation string like "B3/S23".
pub fn parse_bs_notation(s: &str) -> Option<(Vec<usize>, Vec<usize>)> {
    let s = s.to_uppercase();
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() != 2 { return None; }
    let birth_str = parts[0].strip_prefix('B')?;
    let survive_str = parts[1].strip_prefix('S')?;
    let birth: Vec<usize> = birth_str.chars().filter_map(|c| c.to_digit(10).map(|d| d as usize)).collect();
    let survive: Vec<usize> = survive_str.chars().filter_map(|c| c.to_digit(10).map(|d| d as usize)).collect();
    Some((birth, survive))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Grid;

    #[test]
    fn test_conway_survive_2() {
        let rule = conway_rule();
        assert_eq!(rule(true, 2), CellState::Alive);
    }

    #[test]
    fn test_conway_survive_3() {
        let rule = conway_rule();
        assert_eq!(rule(true, 3), CellState::Alive);
    }

    #[test]
    fn test_conway_die_underpopulation() {
        let rule = conway_rule();
        assert_eq!(rule(true, 1), CellState::Dead);
    }

    #[test]
    fn test_conway_die_overpopulation() {
        let rule = conway_rule();
        assert_eq!(rule(true, 4), CellState::Dead);
    }

    #[test]
    fn test_conway_birth() {
        let rule = conway_rule();
        assert_eq!(rule(false, 3), CellState::Alive);
    }

    #[test]
    fn test_conway_no_birth() {
        let rule = conway_rule();
        assert_eq!(rule(false, 2), CellState::Dead);
    }

    #[test]
    fn test_highlife_birth_6() {
        let rule = highlife_rule();
        assert_eq!(rule(false, 6), CellState::Alive);
    }

    #[test]
    fn test_highlife_birth_3() {
        let rule = highlife_rule();
        assert_eq!(rule(false, 3), CellState::Alive);
    }

    #[test]
    fn test_seeds_birth_2() {
        let rule = seeds_rule();
        assert_eq!(rule(false, 2), CellState::Alive);
    }

    #[test]
    fn test_seeds_no_survive() {
        let rule = seeds_rule();
        // Seeds: alive cells always die, only birth on exactly 2
        assert_eq!(rule(true, 2), CellState::Dead);
        assert_eq!(rule(true, 3), CellState::Dead);
        assert_eq!(rule(true, 0), CellState::Dead);
    }

    #[test]
    fn test_day_night_birth() {
        let rule = day_night_rule();
        assert_eq!(rule(false, 7), CellState::Alive);
    }

    #[test]
    fn test_day_night_survive() {
        let rule = day_night_rule();
        assert_eq!(rule(true, 4), CellState::Alive);
    }

    #[test]
    fn test_custom_rule() {
        let rule = custom_rule(vec![3], vec![2, 3]);
        assert_eq!(rule(true, 2), CellState::Alive);
        assert_eq!(rule(false, 3), CellState::Alive);
        assert_eq!(rule(false, 2), CellState::Dead);
    }

    #[test]
    fn test_apply_rule_on_grid() {
        let mut g = Grid::new(5, 5);
        // Place a blinker (3 horizontal)
        g.set_cell(1, 2, CellState::Alive);
        g.set_cell(2, 2, CellState::Alive);
        g.set_cell(3, 2, CellState::Alive);
        let rule = conway_rule();
        let new_center = apply_rule(&rule, &g, 2, 2, NeighborhoodType::Moore);
        assert!(new_center.is_alive());
    }

    #[test]
    fn test_parse_bs_notation_valid() {
        let result = parse_bs_notation("B3/S23");
        assert_eq!(result, Some((vec![3], vec![2, 3])));
    }

    #[test]
    fn test_parse_bs_notation_invalid() {
        assert_eq!(parse_bs_notation("invalid"), None);
    }

    #[test]
    fn test_parse_bs_notation_missing_prefix() {
        assert_eq!(parse_bs_notation("3/23"), None);
    }

    #[test]
    fn test_parse_bs_notation_lowercase() {
        let result = parse_bs_notation("b3/s23");
        assert_eq!(result, Some((vec![3], vec![2, 3])));
    }
}
