use crate::geometry::Vec3;

pub mod gcode;

mod threemf;

pub struct ModelLoadOutput {
    pub vertices: Vec<Vec3>,
    pub indices: Vec<usize>,
}

pub fn load_model(path: String) -> ModelLoadOutput {
    let mut output = threemf::load_model(path).unwrap().pop().unwrap();

    let mut min = Vec3::new(f64::MAX, f64::MAX, f64::MAX);
    for vertex in &output.vertices {
        min.x = min.x.min(vertex.x);
        min.y = min.y.min(vertex.y);
        min.z = min.z.min(vertex.z);
    }

    for vertex in &mut output.vertices {
        *vertex -= min;
    }

    output

}
