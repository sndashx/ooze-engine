use physics::{DiffusionRule, MaterialId, PhysicsEngine, Reaction, RuleSet, Temperature, TileId};
use std::io::{self, Write};
use std::time::Duration;

fn main() {
    println!("🧪 OOZE Physics Engine Simulation");
    println!("================================");

    // Create physics engine
    let mut engine = PhysicsEngine::new(20, 20);

    // Register basic materials
    let air_id = engine.register_material("Air");
    let water_id = engine.register_material("Water");
    let iron_id = engine.register_material("Iron");
    let fire_id = engine.register_material("Fire");

    // Set up material properties
    if let Some(air) = engine.material_registry_mut().get_mut(air_id) {
        air.set_property(physics::MaterialProperty::SpecificHeat, 1005.0);
        air.set_property(physics::MaterialProperty::ThermalConductivity, 0.026);
    }
    if let Some(water) = engine.material_registry_mut().get_mut(water_id) {
        water.set_property(physics::MaterialProperty::SpecificHeat, 4184.0);
        water.set_property(physics::MaterialProperty::ThermalConductivity, 0.6);
    }
    if let Some(iron) = engine.material_registry_mut().get_mut(iron_id) {
        iron.set_property(physics::MaterialProperty::SpecificHeat, 450.0);
        iron.set_property(physics::MaterialProperty::ThermalConductivity, 80.0);
    }
    if let Some(fire) = engine.material_registry_mut().get_mut(fire_id) {
        fire.set_property(physics::MaterialProperty::MeltingPoint, 1000.0);
        fire.set_property(physics::MaterialProperty::BoilingPoint, 2000.0);
    }

    // Add physics rules
    let mut ruleset = RuleSet::new();
    ruleset.add_rule(DiffusionRule::new(0.1)); // Temperature diffusion
    ruleset.add_rule(Reaction::new(
        "FireSpread",
        vec![(fire_id, 1.0)],
        vec![(fire_id, 1.0)],
        0.05,
        300.0,
    ));
    ruleset.add_rule(Reaction::new(
        "WaterEvaporation",
        vec![(water_id, 1.0)],
        vec![(air_id, 1.0)],
        0.02,
        373.0,
    ));

    // Copy rules to engine
    for rule in ruleset.rules {
        engine.add_rule(rule);
    }

    // Create initial configuration
    setup_initial_state(&mut engine);

    println!("Starting simulation with {} tiles...", engine.tile_count());
    println!("Press Ctrl+C to stop the simulation\n");

    // Main simulation loop
    let mut step = 0;
    loop {
        // Perform simulation step
        let result = engine.step();

        // Display results every 10 steps
        if step % 10 == 0 {
            display_simulation_state(&engine, &result, step);
        }

        step += 1;

        // Small delay for visualization
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn setup_initial_state(engine: &mut PhysicsEngine) {
    let width = engine.width;
    let height = engine.height;

    // Create a grid pattern
    for y in 0..height {
        for x in 0..width {
            let material = if x == width / 2 && y == height / 2 {
                // Hot center (fire)
                let fire_id = *engine
                    .material_registry()
                    .iter()
                    .find(|mat| mat.name == "Fire")
                    .map(|mat| mat.id)
                    .unwrap_or_else(|| MaterialId::new(0));
                fire_id
            } else if x % 4 == 0 && y % 4 == 0 {
                // Iron grid
                let iron_id = *engine
                    .material_registry()
                    .iter()
                    .find(|mat| mat.name == "Iron")
                    .map(|mat| mat.id)
                    .unwrap_or_else(|| MaterialId::new(0));
                iron_id
            } else if (x + y) % 6 < 3 {
                // Water patches
                let water_id = *engine
                    .material_registry()
                    .iter()
                    .find(|mat| mat.name == "Water")
                    .map(|mat| mat.id)
                    .unwrap_or_else(|| MaterialId::new(0));
                water_id
            } else {
                // Air (default)
                let air_id = *engine
                    .material_registry()
                    .iter()
                    .find(|mat| mat.name == "Air")
                    .map(|mat| mat.id)
                    .unwrap_or_else(|| MaterialId::new(0));
                air_id
            };

            let tile_id = engine.create_tile(x, y, material);
            if let Some(tile) = engine.get_tile_mut(tile_id) {
                // Set temperature based on position and material
                let base_temp = if material.name == "Fire" {
                    1000.0
                } else if material.name == "Iron" {
                    400.0
                } else if material.name == "Water" {
                    300.0
                } else {
                    293.15
                };

                // Add some variation
                let variation = ((x + y) % 100) as f32 * 2.0;
                tile.temperature = Temperature::new(base_temp + variation);
                tile.mass = 1.0;
                tile.volume = 1.0;
            }
        }
    }
}

fn display_simulation_state(engine: &PhysicsEngine, result: &physics::StepResult, step: u64) {
    println!("\n=== Step {} ===", step);
    println!("Tiles: {}", result.tiles_updated);
    println!(
        "Temperature: {:.1}K - {:.1}K",
        result.min_temperature, result.max_temperature
    );
    println!("Total Energy: {:.1} J", result.total_energy);

    // Display a small 10x10 grid visualization
    println!("\nGrid visualization (10x10 sample):");
    for y in 0..10.min(engine.height) {
        for x in 0..10.min(engine.width) {
            let tile_id = TileId::new((y * engine.width + x) as u64);
            if let Some(tile) = engine.get_tile(tile_id) {
                let temp = tile.temperature.0;
                let mat_name = &tile.material.name;
                let icon = match mat_name.as_str() {
                    "Fire" => "🔥",
                    "Water" => "💧",
                    "Iron" => "⚫",
                    _ => "·",
                };
                print!(
                    "{}{} ",
                    icon,
                    if temp > 400 {
                        "🔴"
                    } else if temp > 350 {
                        "🟡"
                    } else {
                        "🔵"
                    }
                );
            } else {
                print!("·  ");
            }
        }
        println!();
    }

    // Flush output to make it visible immediately
    io::stdout().flush().unwrap();
}
