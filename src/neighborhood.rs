//! Neighborhood definitions: Moore and Von Neumann.

use crate::grid::Grid;

/// Neighborhood type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NeighborhoodType {
    Moore,
    VonNeumann,
}

/// Returns the 8 Moore neighborhood offsets.
pub fn moore_offsets() -> Vec<(isize, isize)> {
    vec![(-1,-1),(0,-1),(1,-1),(-1,0),(1,0),(-1,1),(0,1),(1,1)]
}

/// Returns the 4 Von Neumann neighborhood offsets.
pub fn von_neumann_offsets() -> Vec<(isize, isize)> {
    vec![(0,-1),(-1,0),(1,0),(0,1)]
}

/// Extended Moore neighborhood with given radius.
pub fn moore_offsets_radius(r: usize) -> Vec<(isize, isize)> {
    let mut offsets = Vec::new();
    let r = r as isize;
    for dy in -r..=r {
        for dx in -r..=r {
            if dx == 0 && dy == 0 { continue; }
            offsets.push((dx, dy));
        }
    }
    offsets
}

/// Extended Von Neumann neighborhood with Manhattan distance <= r.
pub fn von_neumann_offsets_radius(r: usize) -> Vec<(isize, isize)> {
    let mut offsets = Vec::new();
    let r = r as isize;
    for dy in -r..=r {
        for dx in -r..=r {
            if dx == 0 && dy == 0 { continue; }
            if dx.abs() + dy.abs() <= r {
                offsets.push((dx, dy));
            }
        }
    }
    offsets
}

/// Count alive neighbors using the specified neighborhood.
pub fn count_alive_neighbors(grid: &Grid, x: usize, y: usize, ntype: NeighborhoodType) -> usize {
    let offsets = match ntype {
        NeighborhoodType::Moore => moore_offsets(),
        NeighborhoodType::VonNeumann => von_neumann_offsets(),
    };
    count_alive_with_offsets(grid, x, y, &offsets)
}

/// Count alive neighbors using custom offsets.
pub fn count_alive_with_offsets(grid: &Grid, x: usize, y: usize, offsets: &[(isize, isize)]) -> usize {
    offsets.iter().filter(|&&(dx, dy)| {
        grid.get_wrapped(x as isize + dx, y as isize + dy).is_alive()
    }).count()
}

/// Get neighbor positions (wrapped).
pub fn get_neighbor_positions(x: usize, y: usize, width: usize, height: usize, ntype: NeighborhoodType) -> Vec<(usize, usize)> {
    let offsets = match ntype {
        NeighborhoodType::Moore => moore_offsets(),
        NeighborhoodType::VonNeumann => von_neumann_offsets(),
    };
    offsets.iter().map(|&(dx, dy)| {
        let nx = ((x as isize + dx).rem_euclid(width as isize)) as usize;
        let ny = ((y as isize + dy).rem_euclid(height as isize)) as usize;
        (nx, ny)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{Grid, CellState};

    #[test]
    fn test_moore_offsets_count() {
        assert_eq!(moore_offsets().len(), 8);
    }

    #[test]
    fn test_von_neumann_offsets_count() {
        assert_eq!(von_neumann_offsets().len(), 4);
    }

    #[test]
    fn test_moore_offsets_no_center() {
        assert!(!moore_offsets().contains(&(0, 0)));
    }

    #[test]
    fn test_von_neumann_offsets_no_center() {
        assert!(!von_neumann_offsets().contains(&(0, 0)));
    }

    #[test]
    fn test_moore_radius_1_equals_moore() {
        assert_eq!(moore_offsets_radius(1).len(), 8);
    }

    #[test]
    fn test_moore_radius_2() {
        let offsets = moore_offsets_radius(2);
        assert_eq!(offsets.len(), 24);
    }

    #[test]
    fn test_von_neumann_radius_1_equals_basic() {
        assert_eq!(von_neumann_offsets_radius(1).len(), 4);
    }

    #[test]
    fn test_von_neumann_radius_2() {
        let offsets = von_neumann_offsets_radius(2);
        assert_eq!(offsets.len(), 12);
    }

    #[test]
    fn test_count_alive_moore_all_dead() {
        let g = Grid::new(5, 5);
        assert_eq!(count_alive_neighbors(&g, 2, 2, NeighborhoodType::Moore), 0);
    }

    #[test]
    fn test_count_alive_moore_surrounded() {
        let mut g = Grid::new(5, 5);
        for &(dx, dy) in &moore_offsets() {
            g.set_cell(((2isize+dx) as usize), ((2isize+dy) as usize), CellState::Alive);
        }
        assert_eq!(count_alive_neighbors(&g, 2, 2, NeighborhoodType::Moore), 8);
    }

    #[test]
    fn test_count_alive_von_neumann() {
        let mut g = Grid::new(5, 5);
        g.set_cell(2, 1, CellState::Alive);
        g.set_cell(1, 2, CellState::Alive);
        assert_eq!(count_alive_neighbors(&g, 2, 2, NeighborhoodType::VonNeumann), 2);
    }

    #[test]
    fn test_count_alive_wrapping() {
        let mut g = Grid::new(5, 5);
        g.set_cell(4, 4, CellState::Alive);
        assert_eq!(count_alive_neighbors(&g, 0, 0, NeighborhoodType::Moore), 1);
    }

    #[test]
    fn test_count_alive_custom_offsets() {
        let g = Grid::new(5, 5);
        assert_eq!(count_alive_with_offsets(&g, 2, 2, &[(0,1),(1,0)]), 0);
    }

    #[test]
    fn test_get_neighbor_positions_moore() {
        let positions = get_neighbor_positions(2, 2, 5, 5, NeighborhoodType::Moore);
        assert_eq!(positions.len(), 8);
    }

    #[test]
    fn test_get_neighbor_positions_von_neumann() {
        let positions = get_neighbor_positions(2, 2, 5, 5, NeighborhoodType::VonNeumann);
        assert_eq!(positions.len(), 4);
    }

    #[test]
    fn test_get_neighbor_positions_wrap() {
        let positions = get_neighbor_positions(0, 0, 5, 5, NeighborhoodType::VonNeumann);
        assert!(positions.contains(&(4, 0))); // left wraps
        assert!(positions.contains(&(0, 4))); // top wraps
    }
}
