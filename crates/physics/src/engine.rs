use crate::material::{Material, MaterialId, MaterialRegistry};
use crate::neighborhood::{von_neumann_2d, Neighborhood};
use crate::rules::{Rule, RuleSet};
use crate::tile::{Temperature, Tile, TileId};
use std::collections::HashMap;

/// Represents the result of a physics simulation step.
#[derive(Debug, Clone)]
pub struct StepResult {
    pub step_count: u64,
    pub tiles_updated: usize,
    pub max_temperature: f32,
    pub min_temperature: f32,
    pub total_energy: f32,
}

/// The main physics engine that simulates tile-based physics.
pub struct PhysicsEngine {
    pub tiles: HashMap<TileId, Tile>,
    pub material_registry: MaterialRegistry,
    pub rule_set: RuleSet,
    pub neighborhood: Neighborhood,
    pub step_count: u64,
    pub width: u32,
    pub height: u32,
}

impl PhysicsEngine {
    /// Create a new physics engine with default settings.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            tiles: HashMap::new(),
            material_registry: MaterialRegistry::new(),
            rule_set: RuleSet::new(),
            neighborhood: von_neumann_2d(),
            step_count: 0,
            width,
            height,
        }
    }

    /// Create a physics engine with a custom neighborhood.
    pub fn with_neighborhood(width: u32, height: u32, neighborhood: Neighborhood) -> Self {
        Self {
            tiles: HashMap::new(),
            material_registry: MaterialRegistry::new(),
            rule_set: RuleSet::new(),
            neighborhood,
            step_count: 0,
            width,
            height,
        }
    }

    /// Add a new tile to the simulation.
    pub fn add_tile(&mut self, tile: Tile) {
        self.tiles.insert(tile.id, tile);
    }

    /// Create a new tile and add it to the simulation.
    pub fn create_tile(&mut self, x: u32, y: u32, material: MaterialId) -> TileId {
        let id = TileId::new((y * self.width + x) as u64);
        let tile = Tile::new(id, material);
        self.add_tile(tile);
        id
    }

    /// Register a new material with the engine.
    pub fn register_material(&mut self, name: &str) -> MaterialId {
        let material = Material::new(MaterialId::new(0), name);
        self.material_registry.register(material)
    }

    /// Add a physics rule to the engine.
    pub fn add_rule<R: Rule + 'static>(&mut self, rule: R) {
        self.rule_set.add_rule(rule);
    }

    /// Get a reference to a tile by its ID.
    pub fn get_tile(&self, tile_id: TileId) -> Option<&Tile> {
        self.tiles.get(&tile_id)
    }

    /// Get a mutable reference to a tile by its ID.
    pub fn get_tile_mut(&mut self, tile_id: TileId) -> Option<&mut Tile> {
        self.tiles.get_mut(&tile_id)
    }

    /// Get the current step count.
    pub fn step_count(&self) -> u64 {
        self.step_count
    }

    /// Get the number of tiles in the simulation.
    pub fn tile_count(&self) -> usize {
        self.tiles.len()
    }

    /// Set the neighborhood pattern to use for simulation.
    pub fn set_neighborhood(&mut self, neighborhood: Neighborhood) {
        self.neighborhood = neighborhood;
    }

    /// Get the current neighborhood pattern.
    pub fn neighborhood(&self) -> &Neighborhood {
        &self.neighborhood
    }

    /// Perform one simulation step.
    pub fn step(&mut self) -> StepResult {
        self.step_count += 1;

        // Apply all rules to the tiles
        self.rule_set.apply(&mut self.tiles, &self.neighborhood);

        // Calculate simulation statistics
        let mut max_temp = 0.0;
        let mut min_temp = f32::MAX;
        let mut total_energy = 0.0;
        let mut tiles_updated = 0;

        for (_, tile) in self.tiles.iter() {
            if tile.temperature.0 > max_temp {
                max_temp = tile.temperature.0;
            }
            if tile.temperature.0 < min_temp {
                min_temp = tile.temperature.0;
            }
            total_energy += tile.total_energy();
            tiles_updated += 1;
        }

        // Ensure min_temp is valid
        if min_temp == f32::MAX {
            min_temp = 0.0;
        }

        StepResult {
            step_count: self.step_count,
            tiles_updated,
            max_temperature: max_temp,
            min_temperature: min_temp,
            total_energy,
        }
    }

    /// Create a simple demonstration grid with temperature gradients.
    pub fn create_demo_grid(&mut self) {
        let air_id = self.register_material("Air");
        let water_id = self.register_material("Water");
        let iron_id = self.register_material("Iron");

        // Add some default materials with properties
        if let Some(air) = self.material_registry.get_mut(air_id) {
            air.set_property(crate::material::MaterialProperty::SpecificHeat, 1005.0);
            air.set_property(
                crate::material::MaterialProperty::ThermalConductivity,
                0.026,
            );
        }
        if let Some(water) = self.material_registry.get_mut(water_id) {
            water.set_property(crate::material::MaterialProperty::SpecificHeat, 4184.0);
            water.set_property(crate::material::MaterialProperty::ThermalConductivity, 0.6);
        }
        if let Some(iron) = self.material_registry.get_mut(iron_id) {
            iron.set_property(crate::material::MaterialProperty::SpecificHeat, 450.0);
            iron.set_property(crate::material::MaterialProperty::ThermalConductivity, 80.0);
        }

        // Create a 10x10 grid with different materials and temperatures
        for y in 0..10 {
            for x in 0..10 {
                let material = if (x + y) % 3 == 0 {
                    iron_id
                } else if (x + y) % 3 == 1 {
                    water_id
                } else {
                    air_id
                };

                let tile_id = self.create_tile(x, y, material);
                if let Some(tile) = self.get_tile_mut(tile_id) {
                    // Create a temperature gradient
                    let temp = 200.0 + (x * 10 + y * 5) as f32;
                    tile.temperature = Temperature::new(temp);
                    tile.mass = 1.0;
                    tile.volume = 1.0;
                }
            }
        }

        // Add diffusion rule
        self.add_rule(crate::rules::DiffusionRule::new(0.1));
    }

    /// Get the material registry.
    pub fn material_registry(&self) -> &MaterialRegistry {
        &self.material_registry
    }

    /// Get the material registry mutably.
    pub fn material_registry_mut(&mut self) -> &mut MaterialRegistry {
        &mut self.material_registry
    }

    /// Clear all tiles from the simulation.
    pub fn clear_tiles(&mut self) {
        self.tiles.clear();
    }

    /// Remove a specific tile from the simulation.
    pub fn remove_tile(&mut self, tile_id: TileId) -> Option<Tile> {
        self.tiles.remove(&tile_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::MaterialId;

    #[test]
    fn test_engine_creation() {
        let engine = PhysicsEngine::new(10, 10);
        assert_eq!(engine.tile_count(), 0);
        assert_eq!(engine.step_count(), 0);
        assert_eq!(engine.width, 10);
        assert_eq!(engine.height, 10);
    }

    #[test]
    fn test_tile_creation() {
        let mut engine = PhysicsEngine::new(10, 10);
        let material_id = engine.register_material("TestMaterial");
        let tile_id = engine.create_tile(5, 5, material_id);

        assert_eq!(engine.tile_count(), 1);
        assert_eq!(tile_id.0, 55); // 5 * 10 + 5

        let tile = engine.get_tile(tile_id).unwrap();
        assert_eq!(tile.material, material_id);
        assert_eq!(tile.temperature.0, 293.15); // Default temperature
    }

    #[test]
    fn test_step_simulation() {
        let mut engine = PhysicsEngine::new(5, 5);
        let material_id = engine.register_material("TestMaterial");

        // Create two tiles with different temperatures
        engine.create_tile(0, 0, material_id);
        engine.create_tile(1, 0, material_id);

        // Set different temperatures
        if let Some(tile) = engine.get_tile_mut(TileId::new(0)) {
            tile.temperature = Temperature::new(300.0);
        }
        if let Some(tile) = engine.get_tile_mut(TileId::new(1)) {
            tile.temperature = Temperature::new(400.0);
        }

        // Add diffusion rule
        engine.add_rule(crate::rules::DiffusionRule::new(0.5));

        // Perform a step
        let result = engine.step();

        assert_eq!(result.step_count, 1);
        assert_eq!(result.tiles_updated, 2);
        assert!(result.max_temperature > 300.0);
        assert!(result.min_temperature < 400.0);
    }

    #[test]
    fn test_demo_grid() {
        let mut engine = PhysicsEngine::new(10, 10);
        engine.create_demo_grid();

        assert_eq!(engine.tile_count(), 100); // 10x10 grid
        assert!(engine.material_registry().iter().count() >= 3); // Air, Water, Iron
    }
}
