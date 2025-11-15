#![allow(warnings)]

use std::env;

pub mod generation;
pub mod geometry;
pub mod io;
pub mod ordering;
pub mod settings;

mod slice;
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        println!("Usage: llatos <model_path> <output_path>");
        return;
    }

    let model_path = args[1].clone();
    let output_path = args[2].clone();

    let model = io::load_model(model_path);
    let settings = settings::PrintSettings {
        output_path,
        ..Default::default()
    };

    slice::slice_model(model, settings);
}

