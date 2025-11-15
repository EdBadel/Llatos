  
pub struct PrintSettings {
    // Skin stuff
    pub skin_angle: f64,
    pub skin_num_layers: u32,
    pub max_overhang_angle: f64,
    
    // Wall stuff
    pub num_walls: u32,

    // Infill stuff
    pub infill_density: f64,

    pub layer_height: f64,
    pub nozzle_diameter: f64,
    pub filament_diameter: f64,

    pub base_speed: f64,
    pub wall_speed: f64,
    pub infill_speed: f64,
    pub travel_speed: f64,

    pub bed_temperature: f64,
    pub extruder_temperature: f64,

    pub min_detail_size: f64,

    // File ops
    pub gcode_prelude: String,
    pub output_path: String,   
}

impl Default for PrintSettings {
    fn default() -> Self {
        PrintSettings {
            skin_angle: f64::to_radians(45.),
            skin_num_layers: 3,
            max_overhang_angle: f64::to_radians(30.),

            num_walls: 4,

            infill_density: 0.2,

            layer_height: 0.2,
            nozzle_diameter: 0.4,
            filament_diameter: 1.75,

            base_speed: 60.0,
            wall_speed: 30.0,
            infill_speed: 60.0,
            travel_speed: 120.0,

            bed_temperature: 60.0,
            extruder_temperature: 200.0,

            min_detail_size: 0.01,

            gcode_prelude: String::from(
                "\nG28;\nG21;\nG90;\nG92 E0;\nM82;\n"
            ),
            output_path: String::from("output.gcode"),
        }
    }
}
