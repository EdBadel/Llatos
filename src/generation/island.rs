// A closed surface, useful for infill and other stuff

use super::{NormalPolyLine, PolyLine, PrintableObject, Vec3};

#[derive(Clone)]
pub struct Island {
    pub triangles: Vec<usize>,
    pub polyline: NormalPolyLine
}

impl Island {
    pub fn simplify(&mut self, tolerance: f64) {
        let removed = self.polyline.simplify(tolerance);
        removed.iter().rev().for_each(|f| {
            self.triangles.remove(*f);
        });
    }
}


impl PrintableObject {
    pub fn generate_islands_at_height(&self, height: f64) -> Vec<Island> {
        let mut usable_triangles: Vec<usize> = (0..self.num_tris).filter(|&idx| {
            let t = self.get_triangle(idx);
            t.min_z() <= height && t.max_z() >= height
        }).collect();

        let mut islands = vec![];
        while usable_triangles.len() > 0 {
            
            let mut current_triangle = *usable_triangles.last().unwrap();
            let mut start_triangle = current_triangle;
            let [mut current_line, start_line] = self.get_triangle_lines_in_z_range(current_triangle, height);

            let mut current_island = Island {
                triangles: vec![],
                polyline: NormalPolyLine {
                    normal: vec![],
                    points: vec![]
                }
            };

            
            let (point, t) = self.lerp_between_points_at_z_height(start_line[0], start_line[1], height);
            current_island.polyline.points.push(point);
            current_island.polyline.normal.push(self.intermediate_normal_no_z(start_line[0], start_line[1], t));

            let (point, t) = self.lerp_between_points_at_z_height(current_line[0], current_line[1], height);
            current_island.polyline.points.push(point);
            current_island.polyline.normal.push(self.intermediate_normal_no_z(current_line[0], current_line[1], t));


            while current_line != start_line {
                // Remove the last used triangle
                current_island.triangles.push(current_triangle);
                usable_triangles.retain(|&x| x != current_triangle);

                let next_triangle = self.get_trianlge_connecting(current_line[0], current_line[1], current_triangle);
                if next_triangle == start_triangle {
                    current_island.polyline.points.push(current_island.polyline.points[0]);
                    current_island.polyline.normal.push(current_island.polyline.normal[0]);
                    current_island.triangles.push(start_triangle);
                    break;
                }

                let [next_line_a, next_line_b] = self.get_triangle_lines_in_z_range(next_triangle, height);
                let next_line = if next_line_a == current_line { next_line_b } else { next_line_a };

                let (point, t) = self.lerp_between_points_at_z_height(next_line[0], next_line[1], height);
                current_island.polyline.points.push(point);
                current_island.polyline.normal.push(self.intermediate_normal_no_z(next_line[0], next_line[1], t));

                current_triangle = next_triangle;
                current_line = next_line;
            }

            current_island.triangles.push(start_triangle);
            
            islands.push(current_island);
        
        }   

        return islands;
    }

    
    pub(super) fn get_triangle_lines_in_z_range(&self, triangle_idx: usize, z_height: f64) -> [[usize; 2]; 2] {
        let mut points = self.get_point_idxs(triangle_idx);
        points.sort_by(|&a, &b| self.points[a].z.partial_cmp(&self.points[b].z).unwrap());

        let mut result;
        if self.points[points[1]].z > z_height {
            result= [[points[0], points[1]], [points[0], points[2]]];
        } else {
            result = [[points[1], points[2]], [points[0], points[2]]];
        }
        result[0].sort();
        result[1].sort();
        result
    }

    pub(super) fn lerp_between_points_at_z_height(&self, a_idx: usize, b_idx: usize, z_height: f64) -> (Vec3, f64) {
        let t = (z_height - self.points[a_idx].z) / (self.points[b_idx].z - self.points[a_idx].z);
        if (self.points[b_idx].z - self.points[a_idx].z) == 0.0 {
            // println!("Small");
            return (self.points[a_idx], 0.0);
        }

        return (self.points[a_idx].lerp(self.points[b_idx], t), t);
    }

    pub fn intermediate_normal(&self, a_idx: usize, b_idx: usize, t: f64) -> Vec3 {
        let normal_a = self.vertex_normals[a_idx];
        let normal_b = self.vertex_normals[b_idx];
        normal_a.lerp(normal_b, t).normalize()
    }

    pub(super) fn intermediate_normal_no_z(&self, a_idx: usize, b_idx: usize, t: f64) -> Vec3 {
        let normal_a = self.vertex_normals[a_idx];
        let normal_b = self.vertex_normals[b_idx];
        let mut result = normal_a.lerp(normal_b, t);
        result.z = 0.0;
        result.normalize() 
    }
}