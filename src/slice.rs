use std::collections::HashMap;

use crate::{generation::PrintableObject, geometry::Triangle, io::{gcode, ModelLoadOutput}, ordering::GPUPrintLineOrganizer, settings::PrintSettings};

pub fn slice_model(model: ModelLoadOutput, settings: PrintSettings)  {
    println!("Slicing model");

    // let mut triangles = Vec::with_capacity(model.indices.len() / 3);
    // for i in 0..model.indices.len() / 3 {
    //     let a = model.vertices[model.indices[i * 3]];
    //     let b = model.vertices[model.indices[i * 3 + 1]];
    //     let c = model.vertices[model.indices[i * 3 + 2]];
    //     triangles.push(Triangle(a, b, c));
    // }

    println!("Model has {} triangles", model.indices.len() / 3);
    let mut object = PrintableObject::new(model.vertices, model.indices);
    let lines = object.generate_lines(&settings);
    println!("Generated {} lines, ordering...", lines.len());
    let unused = 0;
    let mut gpu_orginizer = GPUPrintLineOrganizer::new(lines);
    let sorted_lines = gpu_orginizer.sort();
    println!("Finished sorting lines, generating GCode and writing to {}", settings.output_path);

    gcode::write_to_file(&sorted_lines, &settings, &HashMap::new());
}