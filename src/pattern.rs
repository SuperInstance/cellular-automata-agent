//! Pattern detection: still lifes, oscillators, spaceships.

use crate::grid::{CellState, Grid};

/// Known pattern types.
#[derive(Debug, PartialEq)]
pub enum PatternType {
    StillLife,
    Oscillator { period: u64 },
    Spaceship,
    Unknown,
}

/// Check if a 2x2 block exists centered around (x, y).
pub fn has_block(grid: &Grid, x: usize, y: usize) -> bool {
    if x + 1 >= grid.width() || y + 1 >= grid.height() { return false; }
    grid.get(x, y).is_alive() && grid.get(x+1, y).is_alive()
        && grid.get(x, y+1).is_alive() && grid.get(x+1, y+1).is_alive()
}

/// Check for beehive pattern at position.
pub fn has_beehive(grid: &Grid, x: usize, y: usize) -> bool {
    if x + 3 >= grid.width() || y + 2 >= grid.height() { return false; }
    let pattern = [
        (x+1, y), (x+2, y),
        (x, y+1), (x+3, y+1),
        (x+1, y+2), (x+2, y+2),
    ];
    pattern.iter().all(|&(px, py)| grid.get(px, py).is_alive())
        && grid.get(x, y).is_dead()
        && grid.get(x+3, y).is_dead()
        && grid.get(x, y+2).is_dead()
        && grid.get(x+3, y+2).is_dead()
}

/// Check for blinker (3 in a line).
pub fn has_blinker_h(grid: &Grid, x: usize, y: usize) -> bool {
    if x + 2 >= grid.width() { return false; }
    grid.get(x, y).is_alive() && grid.get(x+1, y).is_alive() && grid.get(x+2, y).is_alive()
}

/// Check for glider pattern.
pub fn has_glider(grid: &Grid, x: usize, y: usize) -> bool {
    if x + 2 >= grid.width() || y + 2 >= grid.height() { return false; }
    // Standard glider:
    // .X.
    // ..X
    // XXX
    grid.get(x+1, y).is_alive()
        && grid.get(x+2, y+1).is_alive()
        && grid.get(x, y+2).is_alive()
        && grid.get(x+1, y+2).is_alive()
        && grid.get(x+2, y+2).is_alive()
}

impl CellState {
    pub fn is_dead(self) -> bool {
        !self.is_alive()
    }
}

/// Count total live cells in a region.
pub fn count_region(grid: &Grid, x: usize, y: usize, w: usize, h: usize) -> usize {
    let mut count = 0;
    for dy in 0..h {
        for dx in 0..w {
            let px = x + dx;
            let py = y + dy;
            if px < grid.width() && py < grid.height() && grid.get(px, py).is_alive() {
                count += 1;
            }
        }
    }
    count
}

/// Find all positions of a specific 2x2 pattern (block detection).
pub fn find_blocks(grid: &Grid) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    for y in 0..grid.height().saturating_sub(1) {
        for x in 0..grid.width().saturating_sub(1) {
            if has_block(grid, x, y) {
                blocks.push((x, y));
            }
        }
    }
    blocks
}

/// Check if the grid is completely empty.
pub fn is_empty_grid(grid: &Grid) -> bool {
    grid.alive_count() == 0
}

/// Count the bounding box of alive cells: returns (min_x, min_y, max_x, max_y) or None.
pub fn bounding_box(grid: &Grid) -> Option<(usize, usize, usize, usize)> {
    let mut min_x = grid.width();
    let mut min_y = grid.height();
    let mut max_x = 0;
    let mut max_y = 0;
    let mut found = false;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if grid.get(x, y).is_alive() {
                found = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if found { Some((min_x, min_y, max_x, max_y)) } else { None }
}

/// Check for loaf pattern (still life with 7 cells).
pub fn has_loaf(grid: &Grid, x: usize, y: usize) -> bool {
    if x + 3 >= grid.width() || y + 3 >= grid.height() { return false; }
    // Loaf:
    // .XX.
    // X..X
    // .X.X
    // ..X.
    grid.get(x+1, y).is_alive() && grid.get(x+2, y).is_alive()
        && grid.get(x, y+1).is_alive() && grid.get(x+3, y+1).is_alive()
        && grid.get(x+1, y+2).is_alive() && grid.get(x+3, y+2).is_alive()
        && grid.get(x+2, y+3).is_alive()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_grid(w: usize, h: usize, cells: &[(usize, usize)]) -> Grid {
        let mut g = Grid::new(w, h);
        for &(x, y) in cells {
            g.set_cell(x, y, CellState::Alive);
        }
        g
    }

    #[test]
    fn test_block_detected() {
        let g = make_grid(5, 5, &[(1,1),(2,1),(1,2),(2,2)]);
        assert!(has_block(&g, 1, 1));
    }

    #[test]
    fn test_block_not_detected() {
        let g = make_grid(5, 5, &[(1,1),(2,1)]);
        assert!(!has_block(&g, 1, 1));
    }

    #[test]
    fn test_find_blocks() {
        let g = make_grid(5, 5, &[(1,1),(2,1),(1,2),(2,2)]);
        let blocks = find_blocks(&g);
        assert!(!blocks.is_empty());
    }

    #[test]
    fn test_has_blinker_h() {
        let g = make_grid(5, 5, &[(1,2),(2,2),(3,2)]);
        assert!(has_blinker_h(&g, 1, 2));
    }

    #[test]
    fn test_no_blinker() {
        let g = make_grid(5, 5, &[(1,1),(2,2)]);
        assert!(!has_blinker_h(&g, 1, 1));
    }

    #[test]
    fn test_glider_detected() {
        let g = make_grid(5, 5, &[(1,0),(2,1),(0,2),(1,2),(2,2)]);
        assert!(has_glider(&g, 0, 0));
    }

    #[test]
    fn test_no_glider() {
        let g = make_grid(5, 5, &[(0,0),(1,0),(2,0)]);
        assert!(!has_glider(&g, 0, 0));
    }

    #[test]
    fn test_count_region() {
        let g = make_grid(5, 5, &[(1,1),(2,2),(3,3)]);
        assert_eq!(count_region(&g, 0, 0, 5, 5), 3);
    }

    #[test]
    fn test_count_region_partial() {
        let g = make_grid(5, 5, &[(1,1),(4,4)]);
        assert_eq!(count_region(&g, 0, 0, 3, 3), 1);
    }

    #[test]
    fn test_is_empty_grid() {
        let g = Grid::new(3, 3);
        assert!(is_empty_grid(&g));
    }

    #[test]
    fn test_not_empty_grid() {
        let g = make_grid(3, 3, &[(1,1)]);
        assert!(!is_empty_grid(&g));
    }

    #[test]
    fn test_bounding_box() {
        let g = make_grid(5, 5, &[(1,1),(3,3)]);
        assert_eq!(bounding_box(&g), Some((1, 1, 3, 3)));
    }

    #[test]
    fn test_bounding_box_empty() {
        let g = Grid::new(3, 3);
        assert_eq!(bounding_box(&g), None);
    }

    #[test]
    fn test_bounding_box_single_cell() {
        let g = make_grid(5, 5, &[(2,3)]);
        assert_eq!(bounding_box(&g), Some((2, 3, 2, 3)));
    }

    #[test]
    fn test_has_beehive() {
        let g = make_grid(5, 5, &[(1,0),(2,0),(0,1),(3,1),(1,2),(2,2)]);
        assert!(has_beehive(&g, 0, 0));
    }

    #[test]
    fn test_has_loaf() {
        let g = make_grid(5, 5, &[(1,0),(2,0),(0,1),(3,1),(1,2),(3,2),(2,3)]);
        assert!(has_loaf(&g, 0, 0));
    }
}
