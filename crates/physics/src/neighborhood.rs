use crate::tile::TileId;
use std::collections::HashMap;

/// Represents the relative positions of a tile's neighbors.
/// Each position is a tuple (dx, dy, dz) relative to the center tile.
/// dz is included for future 3D support, though initially 2D is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NeighborOffset((i8, i8, i8));

/// Defines a neighborhood pattern (which relative positions are considered neighbors).
#[derive(Debug, Clone)]
pub struct Neighborhood {
    pub offsets: Vec<NeighborOffset>,
}

impl Neighborhood {
    /// Creates a new neighborhood with a given set of offsets.
    pub fn new(offsets: Vec<NeighborOffset>) -> Self {
        Self { offsets }
    }
}

impl NeighborOffset {
    pub fn get_offset(self) -> (i8, i8, i8) {
        self.0
    }
}

/// Von Neumann neighborhood: includes only direct orthogonal neighbors (up, down, left, right).
/// In 2D: (0, 1, 0), (0, -1, 0), (1, 0, 0), (-1, 0, 0).
pub fn von_neumann_2d() -> Neighborhood {
    Neighborhood::new(vec![
        NeighborOffset((0, 1, 0)),
        NeighborOffset((0, -1, 0)),
        NeighborOffset((1, 0, 0)),
        NeighborOffset((-1, 0, 0)),
    ])
}

/// Moore neighborhood: includes orthogonal and diagonal neighbors.
/// In 2D: All 8 adjacent cells + the center cell (which we usually exclude when iterating).
/// We define it as all 8 neighbors excluding the center.
pub fn moore_2d() -> Neighborhood {
    Neighborhood::new(vec![
        NeighborOffset((0, 1, 0)),
        NeighborOffset((0, -1, 0)),
        NeighborOffset((1, 0, 0)),
        NeighborOffset((-1, 0, 0)),
        NeighborOffset((1, 1, 0)),
        NeighborOffset((1, -1, 0)),
        NeighborOffset((-1, 1, 0)),
        NeighborOffset((-1, -1, 0)),
    ])
}

/// A map from TileId to its relative offsets for a given neighborhood.
/// This would be used during simulation steps to efficiently access neighbors.
pub type TileNeighborhoodMap = HashMap<TileId, Vec<NeighborOffset>>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_von_neumann_2d_offsets() {
        let neighborhood = von_neumann_2d();
        assert_eq!(neighborhood.offsets.len(), 4);
        assert!(neighborhood.offsets.contains(&NeighborOffset((0, 1, 0))));
        assert!(neighborhood.offsets.contains(&NeighborOffset((0, -1, 0))));
        assert!(neighborhood.offsets.contains(&NeighborOffset((1, 0, 0))));
        assert!(neighborhood.offsets.contains(&NeighborOffset((-1, 0, 0))));
    }

    #[test]
    fn test_moore_2d_offsets() {
        let neighborhood = moore_2d();
        assert_eq!(neighborhood.offsets.len(), 8);
        assert!(neighborhood.offsets.contains(&NeighborOffset((0, 1, 0))));
        assert!(neighborhood.offsets.contains(&NeighborOffset((-1, -1, 0))));
        assert!(!neighborhood.offsets.contains(&NeighborOffset((0, 0, 0)))); // Center not included
    }
}
