use crate::material::{MaterialId, MaterialProperty};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Unique identifier for a tile in the world grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TileId(pub u64);

impl TileId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// Temperature in Kelvin (internal physics unit).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Temperature(pub f32);

impl Temperature {
    pub fn new(kelvin: f32) -> Self {
        Self(kelvin.max(0.0))
    }

    pub fn celsius(&self) -> f32 {
        self.0 - 273.15
    }

    pub fn from_celsius(c: f32) -> Self {
        Self::new(c + 273.15)
    }

    pub fn kelvin(&self) -> f32 {
        self.0
    }
}

impl Default for Temperature {
    fn default() -> Self {
        Self(293.15) // 20°C
    }
}

/// Pressure in Pascals.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pressure(pub f32);

impl Pressure {
    pub fn new(pascal: f32) -> Self {
        Self(pascal.max(0.0))
    }

    pub fn atmospheres(&self) -> f32 {
        self.0 / 101325.0
    }

    pub fn from_atm(atm: f32) -> Self {
        Self::new(atm * 101325.0)
    }
}

impl Default for Pressure {
    fn default() -> Self {
        Self(101325.0) // 1 atm
    }
}

/// A single tile in the cellular automaton grid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tile {
    pub id: TileId,
    pub material: MaterialId,
    pub temperature: Temperature,
    pub pressure: Pressure,
    pub mass: f32,   // kg
    pub volume: f32, // m³
    pub properties: HashMap<MaterialProperty, f32>,
    pub velocity: (f32, f32, f32), // m/s (x, y, z)
    pub metadata: TileMetadata,
}

impl Tile {
    pub fn new(id: TileId, material: MaterialId) -> Self {
        Self {
            id,
            material,
            temperature: Temperature::default(),
            pressure: Pressure::default(),
            mass: 1.0,
            volume: 1.0,
            properties: HashMap::new(),
            velocity: (0.0, 0.0, 0.0),
            metadata: TileMetadata::default(),
        }
    }

    pub fn density(&self) -> f32 {
        if self.volume > 0.0 {
            self.mass / self.volume
        } else {
            0.0
        }
    }

    pub fn kinetic_energy(&self) -> f32 {
        let (vx, vy, vz) = self.velocity;
        0.5 * self.mass * (vx * vx + vy * vy + vz * vz)
    }

    pub fn internal_energy(&self) -> f32 {
        // Simplified: mass * specific_heat * temperature
        let specific_heat = self
            .properties
            .get(&MaterialProperty::SpecificHeat)
            .copied()
            .unwrap_or(1000.0);
        self.mass * specific_heat * self.temperature.0
    }

    pub fn total_energy(&self) -> f32 {
        self.kinetic_energy() + self.internal_energy()
    }

    pub fn set_property(&mut self, prop: MaterialProperty, value: f32) {
        self.properties.insert(prop, value);
    }

    pub fn get_property(&self, prop: MaterialProperty) -> f32 {
        self.properties.get(&prop).copied().unwrap_or(0.0)
    }
}

/// Additional metadata for tiles (non-physics data).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TileMetadata {
    pub age: u64,                // Ticks since creation
    pub provenance: Vec<TileId>, // Parent tiles (for lineage)
    pub tags: Vec<String>,       // Arbitrary tags
    pub custom: HashMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tile_creation() {
        let id = TileId::new(42);
        let tile = Tile::new(id, MaterialId::new(1));
        assert_eq!(tile.id, id);
        assert_eq!(tile.material, MaterialId::new(1));
        assert_eq!(tile.temperature.0, 293.15);
        assert_eq!(tile.pressure.0, 101325.0);
    }

    #[test]
    fn test_temperature_conversion() {
        let t = Temperature::from_celsius(100.0);
        assert!((t.kelvin() - 373.15).abs() < 0.01);
        assert!((t.celsius() - 100.0).abs() < 0.01);
    }
}
