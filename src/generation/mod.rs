use std::collections::HashMap;

use crate::{geometry::*, settings::PrintSettings};
mod nonplanar_walls;
mod walls;
mod top_bottom;
mod skin;
mod island;
mod infill;
mod classify;
mod planar;

pub struct PrintableObject {
    pub num_tris: usize,
    pub points: Vec<Vec3>,
    pub indicies: Vec<usize>,
    pub aabb: AABB,
    pub face_normals: Vec<Vec3>,
    pub vertex_normals: Vec<Vec3>,
    // Stable line to triangle mapping (first one is smaller)
    pub lines_to_triangles: HashMap<(usize, usize), [usize; 2]>,
    pub planar_islands: HashMap<u64, Vec<island::Island>>,
}

impl PrintableObject {

    pub fn new(points: Vec<Vec3>, indicies: Vec<usize>) -> PrintableObject {
        let mut face_normals = Vec::new();
        let mut vertex_normals = vec![Vec3::new(0.0, 0.0, 0.0); points.len()];
        let mut lines_to_triangles = HashMap::new();

        let mut aabb = AABB::new(Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY), Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY));

        for (i, chunk) in indicies.chunks(3).enumerate() {
            let a = points[chunk[0]];
            let b = points[chunk[1]];
            let c = points[chunk[2]];

            for point in [a, b, c].iter() {
                aabb.min = aabb.min.min(point);
                aabb.max = aabb.max.max(point);
            }

            let normal = (b - a).cross(c - a).normalize();
            face_normals.push(normal);
            vertex_normals[chunk[0]] += normal;
            vertex_normals[chunk[1]] += normal;
            vertex_normals[chunk[2]] += normal;

            for (a, b) in [(chunk[0], chunk[1]), (chunk[1], chunk[2]), (chunk[2], chunk[0])].iter() {
                let key = if a < b { 
                    (*a, *b) 
                } else { 
                    (*b, *a) 
                };
                
                if lines_to_triangles.contains_key(&key) {
                    let value: &mut [usize; 2] = lines_to_triangles.get_mut(&key).unwrap();
                    value[1] = i;
                } else {
                    lines_to_triangles.insert(key, [i, i]);
                }
            }
        }

        for normal in vertex_normals.iter_mut() {
            *normal = normal.normalize();
        }

        println!("Min: {:?}, Max: {:?}", aabb.min, aabb.max);

        PrintableObject {
            num_tris: indicies.len() / 3,
            points,
            indicies,
            aabb,
            face_normals,
            vertex_normals,
            lines_to_triangles,
            planar_islands: HashMap::new(),
        }
    }

    pub fn get_triangles_connecting(&self, a_idx: usize, b_idx: usize) -> [usize; 2] {
        return self.lines_to_triangles.get(& if a_idx < b_idx { 
            (a_idx, b_idx) 
        } else { 
            (b_idx, a_idx) 
        }).unwrap().clone();
    }

    pub fn get_trianlge_connecting(&self, a_idx: usize, b_idx: usize, ignore_idx: usize) -> usize{
        return *self.get_triangles_connecting(a_idx, b_idx).iter().find(|&&x| x != ignore_idx).unwrap();
    } 

    pub fn triangles(&self) -> impl Iterator<Item = Triangle> + '_ {
        return self.indicies.chunks(3).map(|chunk| Triangle(self.points[chunk[0]], self.points[chunk[1]], self.points[chunk[2]]));
    }

    pub fn get_triangle(&self, idx: usize) -> Triangle {
        let start_idx = idx * 3;
        Triangle(self.points[self.indicies[start_idx]], self.points[self.indicies[start_idx + 1]], self.points[self.indicies[start_idx + 2]])
    }
    
    pub fn get_point_idxs(&self, triangle_idx: usize) -> [usize; 3] {
        [self.indicies[triangle_idx * 3], self.indicies[triangle_idx * 3 + 1], self.indicies[triangle_idx * 3 + 2]]
    }

    // Returns a triangle offset by that much on the mesh
    pub fn get_offset_trianlge(&self, idx: usize, offset: f64) -> Option<Triangle> {
        let idxes = [
            self.indicies[idx * 3],
            self.indicies[idx * 3 + 1],
            self.indicies[idx * 3 + 2],
        ];

        let res = Triangle(
            self.points[idxes[0]] + self.vertex_normals[idxes[0]] * offset,
            self.points[idxes[1]] + self.vertex_normals[idxes[1]] * offset,
            self.points[idxes[2]] + self.vertex_normals[idxes[2]] * offset,
        );
        // // We need to do this to see if the triangle flips (we dont want it then)
        let a = self.points[idxes[0]] - self.points[idxes[1]];
        let b = res.0 - res.1;

        if a.dot(b) < 0.0 || res.0.x.is_nan() {
            return None;
        }
        return Some(res);
    }

    pub fn get_islands(&mut self, height: f64) -> &Vec<island::Island> {
        let key = height.to_bits();

        if self.planar_islands.contains_key(&key) {
            return self.planar_islands.get(&key).unwrap();
        }

        let islands = self.generate_islands_at_height(height);
        self.planar_islands.insert(key, islands);
        return self.planar_islands.get(&key).unwrap();
    }
}

#[derive(Hash, PartialEq, Eq)]
pub enum TriangleType {
    Wall,
    Top,
    Bottom
}

fn classify_triangle(triangle: Triangle) -> TriangleType {
    let normal = (triangle.1 - triangle.0).cross(triangle.2 - triangle.0);
    // normal dot (0, 0, 1) / 1 * normal.mag()
    if (normal.z / normal.length()).acos() < std::f64::consts::FRAC_PI_8 {
        return TriangleType::Top
    }

    if (-normal.z / normal.length()).acos() < std::f64::consts::FRAC_PI_8 {
        return TriangleType::Top
    }

    TriangleType::Wall

}


impl PrintableObject {
    pub fn generate_lines(&mut self, settings: &PrintSettings) -> Vec<Line> {
        let mut lines = Vec::new();

        // let mut triangles_by_type = HashMap::<TriangleType, Vec<Triangle>>::new();
        // for triangle in self.triangles() {
        //     let triangle_type = classify_triangle(triangle);
        //     let entry = triangles_by_type.entry(triangle_type).or_insert(Vec::new());
        //     entry.push(triangle);
        // }

        println!("Generating lines");
        // self.generate(triangles_by_type.get_mut(&TriangleType::Top).unwrap(), settings, &mut lines);
        // self.generate_island_walls(&mut lines, settings);
        self.generate_nonplanar_skin(&mut lines, settings);
        self.generate_planar_structures(&mut lines, settings);
        // self.generate_walls(&mut lines, settings);
        // self.generate_infill(&mut lines, settings);

        println!("Finished generating lines, verifying...");
        lines.retain(|line| self.line_is_valid(line, settings));

        println!("Finished verifying lines, returning...");
        // Self::generate_planar_walls(&mut triangles_by_type.get(&TriangleType::Wall).unwrap().clone(), &mut lines, settings);

        lines
    }
}