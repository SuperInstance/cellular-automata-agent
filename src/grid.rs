//! 2D cellular world representation.

use std::fmt;

/// Cell state: alive or dead.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CellState {
    #[default]
    Dead,
    Alive,
}

impl CellState {
    pub fn is_alive(self) -> bool {
        matches!(self, CellState::Alive)
    }

    pub fn toggle(self) -> Self {
        match self {
            CellState::Dead => CellState::Alive,
            CellState::Alive => CellState::Dead,
        }
    }

    pub fn to_u8(self) -> u8 {
        match self {
            CellState::Dead => 0,
            CellState::Alive => 1,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        if v == 0 { CellState::Dead } else { CellState::Alive }
    }
}

/// 2D grid of cells with toroidal (wrapping) boundaries.
#[derive(Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<CellState>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Grid {
            width,
            height,
            cells: vec![CellState::Dead; width * height],
        }
    }

    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }

    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn get(&self, x: usize, y: usize) -> CellState {
        self.cells[self.idx(x, y)]
    }

    pub fn set(&mut self, x: usize, y: usize, state: CellState) {
        if x < self.width && y < self.height {
            let idx = y * self.width + x;
            self.cells[idx] = state;
        }
    }

    pub fn set_cell(&mut self, x: usize, y: usize, state: CellState) {
        self.set(x, y, state);
    }

    pub fn get_wrapped(&self, x: isize, y: isize) -> CellState {
        let wx = ((x % self.width as isize) + self.width as isize) as usize % self.width;
        let wy = ((y % self.height as isize) + self.height as isize) as usize % self.height;
        self.cells[self.idx(wx, wy)]
    }

    pub fn alive_count(&self) -> usize {
        self.cells.iter().filter(|c| c.is_alive()).count()
    }

    pub fn dead_count(&self) -> usize {
        self.cells.iter().filter(|c| !c.is_alive()).count()
    }

    pub fn population_density(&self) -> f64 {
        if self.cells.is_empty() { return 0.0; }
        self.alive_count() as f64 / self.cells.len() as f64
    }

    pub fn clear(&mut self) {
        self.cells.fill(CellState::Dead);
    }

    pub fn fill(&mut self) {
        self.cells.fill(CellState::Alive);
    }

    pub fn toggle_cell(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            let idx = self.idx(x, y);
            self.cells[idx] = self.cells[idx].toggle();
        }
    }

    pub fn set_row(&mut self, row: usize, state: CellState) {
        if row < self.height {
            let w = self.width;
            for x in 0..w {
                self.cells[row * w + x] = state;
            }
        }
    }

    pub fn set_col(&mut self, col: usize, state: CellState) {
        if col < self.width {
            let w = self.width;
            for y in 0..self.height {
                self.cells[y * w + col] = state;
            }
        }
    }

    pub fn from_cells(width: usize, height: usize, cells: Vec<CellState>) -> Option<Self> {
        if cells.len() != width * height { return None; }
        Some(Grid { width, height, cells })
    }

    pub fn from_bools(width: usize, height: usize, bools: &[Vec<bool>]) -> Option<Self> {
        if bools.len() != height { return None; }
        for row in bools { if row.len() != width { return None; } }
        let cells: Vec<CellState> = bools.iter().flat_map(|row| {
            row.iter().map(|&b| if b { CellState::Alive } else { CellState::Dead })
        }).collect();
        Some(Grid { width, height, cells })
    }

    pub fn cells(&self) -> &[CellState] {
        &self.cells
    }

    pub fn equals_pattern(&self, pattern: &[(usize, usize)]) -> bool {
        for &(x, y) in pattern {
            if x >= self.width || y >= self.height { return false; }
            if !self.get(x, y).is_alive() { return false; }
        }
        self.alive_count() == pattern.len()
    }

    pub fn resize(&mut self, new_width: usize, new_height: usize) {
        let mut new_grid = Grid::new(new_width, new_height);
        let min_w = self.width.min(new_width);
        let min_h = self.height.min(new_height);
        for y in 0..min_h {
            for x in 0..min_w {
                new_grid.set_cell(x, y, self.get(x, y));
            }
        }
        *self = new_grid;
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                let ch = if self.get(x, y).is_alive() { '█' } else { '·' };
                write!(f, "{}", ch)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_grid_all_dead() {
        let g = Grid::new(5, 5);
        assert_eq!(g.alive_count(), 0);
    }

    #[test]
    fn test_grid_dimensions() {
        let g = Grid::new(10, 7);
        assert_eq!(g.width(), 10);
        assert_eq!(g.height(), 7);
    }

    #[test]
    fn test_set_and_get() {
        let mut g = Grid::new(5, 5);
        g.set_cell(2, 3, CellState::Alive);
        assert!(g.get(2, 3).is_alive());
        assert!(!g.get(2, 2).is_alive());
    }

    #[test]
    fn test_set_out_of_bounds_ignored() {
        let mut g = Grid::new(5, 5);
        g.set_cell(10, 10, CellState::Alive);
        assert_eq!(g.alive_count(), 0);
    }

    #[test]
    fn test_alive_and_dead_count() {
        let mut g = Grid::new(3, 3);
        g.set_cell(0, 0, CellState::Alive);
        g.set_cell(1, 1, CellState::Alive);
        assert_eq!(g.alive_count(), 2);
        assert_eq!(g.dead_count(), 7);
    }

    #[test]
    fn test_population_density() {
        let mut g = Grid::new(4, 4);
        assert_eq!(g.population_density(), 0.0);
        g.set_cell(0, 0, CellState::Alive);
        assert!((g.population_density() - 0.0625).abs() < 1e-10);
    }

    #[test]
    fn test_clear() {
        let mut g = Grid::new(3, 3);
        g.fill();
        g.clear();
        assert_eq!(g.alive_count(), 0);
    }

    #[test]
    fn test_fill() {
        let mut g = Grid::new(3, 3);
        g.fill();
        assert_eq!(g.alive_count(), 9);
    }

    #[test]
    fn test_toggle_cell() {
        let mut g = Grid::new(3, 3);
        g.toggle_cell(1, 1);
        assert!(g.get(1, 1).is_alive());
        g.toggle_cell(1, 1);
        assert!(!g.get(1, 1).is_alive());
    }

    #[test]
    fn test_wrapped_coordinates() {
        let mut g = Grid::new(5, 5);
        g.set_cell(0, 0, CellState::Alive);
        assert!(g.get_wrapped(5, 0).is_alive());
        assert!(g.get_wrapped(0, 5).is_alive());
        // (-1,-1) wraps to (4,4) which is dead
        assert!(!g.get_wrapped(-1, -1).is_alive());
        // (-5,-5) wraps to (0,0)
        assert!(g.get_wrapped(-5, -5).is_alive());
    }

    #[test]
    fn test_from_cells() {
        let cells = vec![CellState::Alive, CellState::Dead, CellState::Dead, CellState::Alive];
        let g = Grid::from_cells(2, 2, cells).unwrap();
        assert!(g.get(0, 0).is_alive());
        assert!(!g.get(1, 0).is_alive());
    }

    #[test]
    fn test_from_cells_wrong_size() {
        let cells = vec![CellState::Alive];
        assert!(Grid::from_cells(2, 2, cells).is_none());
    }

    #[test]
    fn test_from_bools() {
        let bools = vec![vec![true, false], vec![false, true]];
        let g = Grid::from_bools(2, 2, &bools).unwrap();
        assert!(g.get(0, 0).is_alive());
        assert!(g.get(1, 1).is_alive());
    }

    #[test]
    fn test_from_bools_wrong_dims() {
        let bools = vec![vec![true]];
        assert!(Grid::from_bools(2, 2, &bools).is_none());
    }

    #[test]
    fn test_set_row() {
        let mut g = Grid::new(3, 3);
        g.set_row(1, CellState::Alive);
        assert!(g.get(0, 1).is_alive());
        assert!(g.get(1, 1).is_alive());
        assert!(g.get(2, 1).is_alive());
        assert!(!g.get(0, 0).is_alive());
    }

    #[test]
    fn test_set_col() {
        let mut g = Grid::new(3, 3);
        g.set_col(2, CellState::Alive);
        assert!(g.get(2, 0).is_alive());
        assert!(g.get(2, 1).is_alive());
        assert!(!g.get(1, 0).is_alive());
    }

    #[test]
    fn test_cell_state_toggle() {
        assert_eq!(CellState::Dead.toggle(), CellState::Alive);
        assert_eq!(CellState::Alive.toggle(), CellState::Dead);
    }

    #[test]
    fn test_cell_state_to_u8() {
        assert_eq!(CellState::Dead.to_u8(), 0);
        assert_eq!(CellState::Alive.to_u8(), 1);
    }

    #[test]
    fn test_cell_state_from_u8() {
        assert_eq!(CellState::from_u8(0), CellState::Dead);
        assert_eq!(CellState::from_u8(1), CellState::Alive);
        assert_eq!(CellState::from_u8(99), CellState::Alive);
    }

    #[test]
    fn test_equals_pattern() {
        let mut g = Grid::new(5, 5);
        g.set_cell(1, 1, CellState::Alive);
        g.set_cell(1, 2, CellState::Alive);
        assert!(g.equals_pattern(&[(1, 1), (1, 2)]));
        assert!(!g.equals_pattern(&[(1, 1), (2, 2)]));
    }

    #[test]
    fn test_resize_larger() {
        let mut g = Grid::new(2, 2);
        g.set_cell(0, 0, CellState::Alive);
        g.resize(4, 4);
        assert_eq!(g.width(), 4);
        assert!(g.get(0, 0).is_alive());
        assert!(!g.get(3, 3).is_alive());
    }

    #[test]
    fn test_resize_smaller() {
        let mut g = Grid::new(4, 4);
        g.set_cell(3, 3, CellState::Alive);
        g.resize(2, 2);
        assert_eq!(g.width(), 2);
        assert_eq!(g.alive_count(), 0);
    }

    #[test]
    fn test_display() {
        let mut g = Grid::new(2, 1);
        g.set_cell(0, 0, CellState::Alive);
        let s = format!("{}", g);
        assert!(s.contains('█'));
        assert!(s.contains('·'));
    }
}
