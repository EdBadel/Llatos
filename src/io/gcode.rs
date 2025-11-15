use std::{collections::HashMap, fs::File, io::Write};

use zip::unstable::write;

use crate::{geometry::*, settings::PrintSettings};

pub fn write_to_file(lines: &Vec<Line>, settings: &PrintSettings, line_data: &HashMap<usize, ()>) {
    let mut file = File::create(settings.output_path.clone()).unwrap();
    file.write_all(settings.gcode_prelude.as_bytes());
    
    let filament_cross_sectional_area =
    settings.filament_diameter * settings.filament_diameter * std::f64::consts::PI / 4.0;

    let mut line_num = 0;
    let mut current_point = Vec3::new(0.0, 0.0, 0.0);
    let mut current_extrusion_val = 0.0;
    for line in lines {
        // Travel
        if line.start.dist_sq(&current_point) > settings.min_detail_size {
            write!(file, "G0 X{:.3} Y{:.3} Z{:.3} F{};\n", line.start.x, line.start.y, line.start.z, settings.travel_speed);
            current_point = line.start;
        }

        let extrusion_multiplier = 1.0;

        // Line_length = 1.306336
        // Nozzle diameter = 0.4
        // Layer height = 1 mm
        // Crossectional area = 2.4052818754046854481979613403234
        // Extrusion amount = .21724455887819147530133476823144

        let extrusion_amount = line.length()
        * settings.nozzle_diameter
        * settings.layer_height
        * extrusion_multiplier
        / filament_cross_sectional_area;

        current_extrusion_val += extrusion_amount;

        // if(current_extrusion_val > 1024.0) {
        //     write!(file, "G92 E0;\n");
        //     current_extrusion_val = extrusion_amount;
        // }

        // Need flow rate (mm^3/s)
        // speed = 1mm/s
        // amount = extrusion_amount (mm^3)
        // numsecodns for line = line_length / speed = line_length

        // println!("{}", extrusion_amount / line.length());

        // if extrusion_amount / line.length() >= 0.1664 {
        //     println!("Extrusion amount too high, reducing, {:?}", line);
        // }

        write!(file, "G1 X{:.3} Y{:.3} Z{:.3} E{:.7} F{};\n", line.end.x, line.end.y, line.end.z, current_extrusion_val, settings.base_speed * 60.0);
    }
    file.flush();
}