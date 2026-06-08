use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Unique identifier for a material.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MaterialId(pub u64);

impl MaterialId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// Enum listing common physical properties of materials.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaterialProperty {
    SpecificHeat,        // J/(kg·K)
    ThermalConductivity, // W/(m·K)
    Density,             // kg/m³ (though this might be a property of the tile itself)
    Viscosity,           // Pa·s
    MeltingPoint,        // Kelvin
    BoilingPoint,        // Kelvin
                         // Add other relevant properties as needed
}

/// Represents a specific material with its physical properties.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Material {
    pub id: MaterialId,
    pub name: String,
    pub properties: HashMap<MaterialProperty, f32>,
    // Other material-specific data can be added here (e.g., color, chemical composition)
}

impl Material {
    pub fn new(id: MaterialId, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            properties: HashMap::new(),
        }
    }

    pub fn set_property(&mut self, prop: MaterialProperty, value: f32) {
        self.properties.insert(prop, value);
    }

    pub fn get_property(&self, prop: MaterialProperty) -> Option<f32> {
        self.properties.get(&prop).copied()
    }
}

/// Registry for storing and managing all registered materials.
#[derive(Debug, Default)]
pub struct MaterialRegistry {
    materials: HashMap<MaterialId, Material>,
    next_id: u64,
}

impl MaterialRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a new material, assigning it a unique ID.
    pub fn register(&mut self, mut material: Material) -> MaterialId {
        let id = MaterialId::new(self.next_id);
        material.id = id;
        self.materials.insert(id, material);
        self.next_id += 1;
        id
    }

    /// Retrieves a material by its ID.
    pub fn get(&self, id: MaterialId) -> Option<&Material> {
        self.materials.get(&id)
    }

    /// Retrieves a mutable reference to a material by its ID.
    pub fn get_mut(&mut self, id: MaterialId) -> Option<&mut Material> {
        self.materials.get_mut(&id)
    }

    /// Returns an iterator over all registered materials.
    pub fn iter(&self) -> impl Iterator<Item = &Material> {
        self.materials.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_material_creation_and_registry() {
        let mut registry = MaterialRegistry::new();

        let mut iron = Material::new(MaterialId::new(0), "Iron");
        iron.set_property(MaterialProperty::SpecificHeat, 450.0);
        iron.set_property(MaterialProperty::Density, 7870.0);
        let iron_id = registry.register(iron);

        let mut water = Material::new(MaterialId::new(0), "Water");
        water.set_property(MaterialProperty::SpecificHeat, 4184.0);
        water.set_property(MaterialProperty::BoilingPoint, 373.15); // 100°C
        let water_id = registry.register(water);

        assert_eq!(registry.materials.len(), 2);

        let fetched_iron = registry.get(iron_id).unwrap();
        assert_eq!(fetched_iron.name, "Iron");
        assert_eq!(
            fetched_iron.get_property(MaterialProperty::SpecificHeat),
            Some(450.0)
        );
        assert_eq!(
            fetched_iron.get_property(MaterialProperty::Density),
            Some(7870.0)
        );
        assert_eq!(fetched_iron.get_property(MaterialProperty::Viscosity), None);

        let fetched_water = registry.get(water_id).unwrap();
        assert_eq!(fetched_water.name, "Water");
        assert_eq!(
            fetched_water.get_property(MaterialProperty::SpecificHeat),
            Some(4184.0)
        );
        assert_eq!(
            fetched_water.get_property(MaterialProperty::BoilingPoint),
            Some(373.15)
        );
    }

    #[test]
    fn test_material_registry_ids() {
        let mut registry = MaterialRegistry::new();
        let id1 = registry.register(Material::new(MaterialId::new(0), "Mat1"));
        let id2 = registry.register(Material::new(MaterialId::new(0), "Mat2"));
        assert_ne!(id1, id2);
        assert_eq!(id1.0, 0);
        assert_eq!(id2.0, 1);
    }
}
