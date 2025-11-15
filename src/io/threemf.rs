use crate::geometry::*;

// use super::ModelLoadOutput;
// use std::fs::File;
use std::io::*;

use regex::Regex;

use super::ModelLoadOutput;

pub fn load_model(path: String) -> Result<Vec<ModelLoadOutput>> {
    
    let reader = BufReader::new(std::fs::File::open(path).unwrap());
    let result = threemf::read::read(reader).expect("Threemf error");
    let mut models = vec![];

    for m in result {
        m.resources.object.iter().for_each(|o| {
            match &o.object {
                threemf::model::ObjectData::Mesh(mesh) => {
                    let vertices = mesh.vertices.vertex.iter().map(|v| Vec3::new(v.x, v.y, v.z) * 1000.0 ).collect();
                    let indices = mesh.triangles.triangle.iter().flat_map(|t| vec![t.v1 as usize, t.v2 as usize, t.v3 as usize]).collect();
                    models.push(ModelLoadOutput { vertices, indices });
                }
                _ => {}
            }
        });
    }
    return Ok(models);


    // let mut zip = zip::ZipArchive::new(reader).expect("Error reading zip file");

    // let mut models = vec![];

    // for i in 0..zip.len() {
    //     let mut file = zip.by_index(i).expect("Error reading file in zip");
    //     println!("File: {}", file.name());
    //     if !file.name().ends_with(".model") {
    //         continue;
    //     }

    //     let mut contents = String::new();
    //     file.read_to_string(&mut contents).expect("Error reading file contents");

    //     let regex = Regex::new("(?s)<mesh>(.*)<\\/mesh>").expect("Bad regex");
    //     let matches = regex.find_iter(contents.as_str());

    //     // println!("Contents {:?}", matches.count());

    //     //r"<vertex x=\\"(\d+\.\d+)\\" y=\"(\\d+\\.\\d+)\" z=\"(\d+\.\d+)\" />"
    //     let vertex_regex = Regex::new(r#"<vertex x="(\d+\.?\d*)" y="(\d+\.?\d*)" z="(\d+\.?\d*)""#).expect("Bad regex");
    //     let triangle_regex = Regex::new(r#"<triangle v1="(\d+)" v2="(\d+)" v3="(\d+)" />"#).expect("Bad regex");

    //     for m in matches {
    //         let contents = m.as_str();

    //         // println!("verts {}", vertex_regex.captures_iter(contents).count());

    //         models.push(ModelLoadOutput {
    //             vertices: vertex_regex.captures_iter(contents).map(|cap| {
    //                 let x = cap.get(1).unwrap().as_str().parse::<f64>().expect("Bad x cord");
    //                 let y = cap.get(2).unwrap().as_str().parse::<f64>().expect("Bad y cord");
    //                 let z = cap.get(3).unwrap().as_str().parse::<f64>().expect("Bad z cord");
    //                 Vec3::new(x, y, z)
    //             }).collect(),
    //             indices: triangle_regex.captures_iter(contents).flat_map(|cap| {
    //                 // println!("Cap: {:?}", cap.get(1));
    //                 let v1 = cap.get(1).unwrap().as_str().parse::<usize>().expect("Bad v1 cord") ;
    //                 let v2 = cap.get(2).unwrap().as_str().parse::<usize>().expect("Bad v2 cord") ;
    //                 let v3 = cap.get(3).unwrap().as_str().parse::<usize>().expect("Bad v3 cord") ;
    //                 vec![v1, v2, v3]
    //             }).collect()
    //         });
    //     }
    // }

    // println!("Models: {:?}", models.len());
    // Ok(models)
}

// pub fn load_model(path: String) -> ModelLoadOutput {
//     let f = File::open(path).unwrap();
//     let mut reader = BufReader::new(f);
//     let models = threemf::read(reader).unwrap();
//     let mut vertices: Vec<Vec3> = vec![]; // Add type annotation to `vertices` vector
//     let mut indices: Vec<usize> = vec![]; // Add type annotation to `indices` vector

//     match &models[0].resources.object[0].object {
//         threemf::model::ObjectData::Components { component } => {}
//         threemf::model::ObjectData::Mesh(mesh) => {
//             for vertex in &mesh.vertices.vertex {
//                 vertices.push(vertex.into());
//             }
//             for triangle in &mesh.triangles.triangle {
//                 indices.push(triangle.v1 as usize);
//                 indices.push(triangle.v2 as usize);
//                 indices.push(triangle.v3 as usize);
//             }
//         }
//     };

//     ModelLoadOutput { vertices, indices }
// }

// impl From<&threemf::model::Vertex> for Vec3 {
//     fn from(vertex: &threemf::model::Vertex) -> Self {
//         Vec3::new(vertex.x, vertex.y, vertex.z)
//     }
// }
