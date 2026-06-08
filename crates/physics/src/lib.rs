//! Physics engine — cellular automaton for tile-based world simulation.

pub mod engine;
pub mod material;
pub mod neighborhood;
pub mod rules;
pub mod tile;

pub use engine::{PhysicsEngine, StepResult};
pub use material::{Material, MaterialId, MaterialProperty, MaterialRegistry};
pub use neighborhood::{moore_2d as Moore, von_neumann_2d as VonNeumann, Neighborhood};
pub use rules::{DiffusionRule, Reaction, RuleSet};
pub use tile::{Pressure, Temperature, Tile, TileId};
