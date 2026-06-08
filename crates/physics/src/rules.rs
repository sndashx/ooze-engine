use crate::material::MaterialId;
use crate::neighborhood::Neighborhood;
use crate::tile::{Tile, TileId};
use std::collections::HashMap;

/// Trait representing a physics rule that can be applied to a set of tiles.
pub trait Rule {
    /// Apply the rule, potentially mutating the provided tiles.
    /// Implementations should update tiles in place.
    fn apply(&self, tiles: &mut HashMap<TileId, Tile>, neighborhood: &Neighborhood);
}

/// Simple diffusion rule that equalizes temperature between a tile and its neighbors.
/// The `rate` determines how aggressively temperature spreads (0.0 = no diffusion, 1.0 = instant equalization).
pub struct DiffusionRule {
    pub rate: f32,
}

impl DiffusionRule {
    pub fn new(rate: f32) -> Self {
        Self {
            rate: rate.clamp(0.0, 1.0),
        }
    }
}

impl Rule for DiffusionRule {
    fn apply(&self, tiles: &mut HashMap<TileId, Tile>, neighborhood: &Neighborhood) {
        // Clone current temperatures to avoid order dependence.
        let current_temps: HashMap<TileId, f32> = tiles
            .iter()
            .map(|(&id, tile)| (id, tile.temperature.0))
            .collect();

        for (&tile_id, tile) in tiles.iter_mut() {
            let mut sum = current_temps[&tile_id];
            let mut count = 1usize;

            for offset in &neighborhood.offsets {
                // Simple neighbor ID calculation: treat TileId.0 as linear coordinate.
                // Only 2D offsets are considered (dx, dy). We'll ignore dz.
                let (dx, dy, _dz) = offset.get_offset();
                // Assuming a width of 100 tiles per row for demo purposes.
                // This is a heuristic; in a real engine we'd store coordinates.
                let neighbor_id_val = tile_id.0 as i64 + (dx as i64) + (dy as i64) * 100i64;
                if neighbor_id_val >= 0 {
                    let neighbor_id = TileId::new(neighbor_id_val as u64);
                    if let Some(&neighbor_temp) = current_temps.get(&neighbor_id) {
                        sum += neighbor_temp;
                        count += 1;
                    }
                }
            }

            let avg = sum / count as f32;
            // Blend towards the average based on diffusion rate.
            let new_temp = tile.temperature.0 * (1.0 - self.rate) + avg * self.rate;
            tile.temperature = crate::tile::Temperature::new(new_temp);
        }
    }
}

/// Represents a chemical reaction between materials.
/// Placeholder implementation - can be expanded with actual reaction logic.
pub struct Reaction {
    pub name: String,
    pub reactants: Vec<(MaterialId, f32)>, // (material_id, required_amount)
    pub products: Vec<(MaterialId, f32)>,  // (material_id, produced_amount)
    pub rate: f32,                         // Reaction probability per tick
    pub activation_temp: f32,              // Minimum temperature for reaction
}

impl Reaction {
    pub fn new(
        name: &str,
        reactants: Vec<(MaterialId, f32)>,
        products: Vec<(MaterialId, f32)>,
        rate: f32,
        activation_temp: f32,
    ) -> Self {
        Self {
            name: name.to_string(),
            reactants,
            products,
            rate: rate.clamp(0.0, 1.0),
            activation_temp: activation_temp.max(0.0),
        }
    }
}

impl Rule for Reaction {
    fn apply(&self, tiles: &mut HashMap<TileId, Tile>, _neighborhood: &Neighborhood) {
        // Placeholder: just log that reactions aren't fully implemented yet
        // In a real implementation, this would:
        // 1. Check if neighboring tiles have reactants
        // 2. Apply reaction based on temperature and rate
        // 3. Convert reactants to products
        for (_, tile) in tiles.iter_mut() {
            if tile.temperature.0 >= self.activation_temp {
                // Simple placeholder: increase temperature slightly for active reactions
                tile.temperature = crate::tile::Temperature::new(tile.temperature.0 + 0.1);
            }
        }
    }
}

/// A collection of rules to be applied in order.
pub struct RuleSet {
    pub rules: Vec<Box<dyn Rule>>,
}

impl RuleSet {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn add_rule<R: Rule + 'static>(&mut self, rule: R) {
        self.rules.push(Box::new(rule));
    }

    pub fn apply(&self, tiles: &mut HashMap<TileId, Tile>, neighborhood: &Neighborhood) {
        for rule in &self.rules {
            rule.apply(tiles, neighborhood);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Material, MaterialId, MaterialRegistry};
    use crate::tile::{Temperature, Tile};

    #[test]
    fn test_diffusion_simple() {
        let mut registry = MaterialRegistry::new();
        let water_id = registry.register(Material::new(MaterialId::new(0), "Water"));

        // Create two tiles with different temperatures.
        let mut tiles = HashMap::new();
        let tile_a = Tile::new(TileId::new(0), water_id);
        let tile_b = Tile::new(TileId::new(1), water_id);
        let mut tile_a = tile_a;
        let mut tile_b = tile_b;
        tile_a.temperature = Temperature::new(300.0);
        tile_b.temperature = Temperature::new(400.0);
        tiles.insert(tile_a.id, tile_a);
        tiles.insert(tile_b.id, tile_b);

        let mut ruleset = RuleSet::new();
        ruleset.add_rule(DiffusionRule::new(0.5));
        let neighborhood = crate::neighborhood::von_neumann_2d();
        ruleset.apply(&mut tiles, &neighborhood);

        // After diffusion with rate 0.5, temperatures should move towards each other.
        let t0 = tiles[&TileId::new(0)].temperature.0;
        let t1 = tiles[&TileId::new(1)].temperature.0;
        assert!((t0 - 350.0).abs() < 1.0);
        assert!((t1 - 350.0).abs() < 1.0);
    }

    #[test]
    fn test_reaction_placeholder() {
        let mut registry = MaterialRegistry::new();
        let water_id = registry.register(Material::new(MaterialId::new(0), "Water"));
        let oxygen_id = registry.register(Material::new(MaterialId::new(1), "Oxygen"));
        let hydrogen_id = registry.register(Material::new(MaterialId::new(2), "Hydrogen"));

        let mut tiles = HashMap::new();
        let mut tile = Tile::new(TileId::new(0), water_id);
        tile.temperature = Temperature::new(400.0); // Above activation temp
        tiles.insert(tile.id, tile);

        let mut ruleset = RuleSet::new();
        let reaction = Reaction::new(
            "WaterDecomposition",
            vec![(water_id, 1.0)],
            vec![(oxygen_id, 0.5), (hydrogen_id, 2.0)],
            0.1,
            373.0,
        );
        ruleset.add_rule(reaction);
        let neighborhood = crate::neighborhood::von_neumann_2d();
        ruleset.apply(&mut tiles, &neighborhood);

        // Placeholder should increase temperature slightly
        let tile = tiles[&TileId::new(0)];
        assert!(tile.temperature.0 > 400.0);
    }
}
