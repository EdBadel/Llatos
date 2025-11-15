use island::Island;
use rayon::iter::{IntoParallelIterator, IntoParallelRefIterator, ParallelExtend, ParallelIterator};
use super::*;

impl PrintableObject {
    pub fn generate_planar_z_offset_island(&self, triangles: &mut Vec<usize>, z_height: f64, settings: &PrintSettings) -> Option<Island> {
        let mut triangle_indexes = vec![];
        let mut current_triangle = triangles.pop().unwrap();
        triangle_indexes.push(current_triangle);
        // *trianlges
        //     .iter()
        //     .find(|&&i| self.get_triangle(i).normal().angle_between(&UP) < settings.skin_angle)
        //     .expect("No side triangles to generate loop from");

        // let mut triangle_points = self.get_point_idxs(current_triangle);
        // triangle_points.sort_by(|&a, &b| self.points[a].z.partial_cmp(&self.points[b].z).unwrap());


        let [mut current_line, mut start_line] = self.get_triangle_lines_in_z_range(current_triangle, z_height);
        let mut current_points = Vec::<Vec3>::new();
        let mut normals = vec![];

        let (point, t) = self.lerp_between_points_at_z_height(start_line[0], start_line[1], z_height);
        current_points.push(point);
        normals.push(self.intermediate_normal_no_z(start_line[0], start_line[1], t));

        let (point, t) = self.lerp_between_points_at_z_height(current_line[0], current_line[1], z_height);
        current_points.push(point);
        normals.push(self.intermediate_normal_no_z(current_line[0], current_line[1], t));

        while current_line != start_line &&  triangles.len() > 0 {
            let next_triangle = self.get_trianlge_connecting(current_line[0], current_line[1], current_triangle);
            // triangle_indexes.push(next_triangle);
            if(!triangles.contains(&next_triangle)) {
                return None;
                break;
            }
            triangles.retain(|&i| i != next_triangle);

            // If we hit a triangle that is not a side triangle, break
            // if self.is_skin(next_triangle, &settings){
            //     break;
            // }

            current_triangle = next_triangle;
            // trianlges.retain(|&i| i != current_triangle);


            let [newline_a, newline_b] = self.get_triangle_lines_in_z_range(current_triangle, z_height);
            let new_line = if newline_a == current_line {
                newline_b
            } else {
                newline_a
            };

            let (point, t) = self.lerp_between_points_at_z_height(new_line[0], new_line[1], z_height);
            current_points.push(point);

            if point.x.is_nan() {
                panic!("NAN");
            }    

            let mut normal = self.intermediate_normal_no_z(new_line[0], new_line[1], t);
            normals.push(normal);

            triangle_indexes.push(current_triangle);

            current_line = new_line;
        }

        return Some(Island {
            polyline: NormalPolyLine {
                points: current_points,
                normal: normals
            },
            triangles: triangle_indexes
        });

    }

    pub fn generate_planar_structures(&self, dest: &mut Vec<Line>, settings: &PrintSettings) {
        let mut layer_positions = vec![];

        let mut current_height = 0.0;
        while current_height <= self.aabb.max.z {
            layer_positions.push(current_height);
            current_height += settings.layer_height;
        }

        println!("Have {} layers", layer_positions.len());

        let mut sorted_triangles = (0..self.num_tris).collect::<Vec<usize>>();
        sorted_triangles.sort_by(|a, b| {
            let a = self.get_triangle(*a);
            let b = self.get_triangle(*b);

            a.min_z().partial_cmp(&b.min_z()).unwrap()
        });

        let mut triangle_intersector = TriangleIntersector::new(self);

        for z_height in layer_positions {
            print!("\r{:.2}/{:.2}   ", z_height, self.aabb.max.z);

            // let mut min_triangle_index = sorted_triangles.iter().rev().position(|i| {
            //     let t = self.get_triangle(*i);
            //     t.min_z() <= z_height
            // }).unwrap();

            triangle_intersector.get_intersections(z_height);
            let mut triangles = triangle_intersector.current_triangles.clone();

            // let mut triangles = sorted_triangles.iter().filter(|&&i| {
            //     let t = self.get_triangle(i);
            //     t.min_z() <= z_height && t.max_z() >= z_height
            // }).map(|&i| i).collect::<Vec<usize>>();

            while triangles.len() > 0 {
                let island = self.generate_planar_z_offset_island(&mut triangles, z_height, settings);
                if island.is_none() {
                    continue;
                    // break;
                }
                let mut island = island.unwrap();

                // island.simplify(settings.min_detail_size);
                self.generate_island_wall(&island, dest, settings);
                self.generate_island_infill(&island, dest, settings);

                // dest.extend(island.polyline.to_lines());
            }
        }
        println!();
        // dest.par_extend(
        //     layer_positions.into_par_iter().flat_map(|layer_z| {


        //         let mut islands = self.generate_islands_at_height(layer_z);

        //         let mut temp_dest: Vec<Line> = vec![];
                
        //         // for mut island in islands {
        //         //     island.simplify(settings.min_detail_size);
        //         //     self.generate_island_wall(&island, &mut temp_dest, settings);
        //         //     // self.generate_island_infill(&island, &mut temp_dest, settings);
        //         // }
        //         print!("\r{:2} / {:2}", layer_z, self.aabb.max.z);
        //         return temp_dest;
        //     })
        // );
        // layer_positions.par_iter().for_each(|&layer_z| {
        //     let mut islands = self.generate_islands_at_height(layer_z);
            
        //     for mut island in islands {
        //         island.simplify(settings.min_detail_size);
        //         self.generate_island_wall(&island, dest, settings);

        //     }
        // });
    }

    fn get_sorted_triangle_z_range(&self, sorted_triangles: &Vec<usize>, z_height: f64) -> Option<(usize, usize)> {
        let min_triangle_index = sorted_triangles.len() - sorted_triangles.iter().rev().position(|i| {
            let t = self.get_triangle(*i);
            t.min_z() <= z_height
        })?;

        let max_triangle_index = sorted_triangles.iter().position(|i| {
            let t = self.get_triangle(*i);
            t.max_z() >= z_height
        })?;

        return Some((min_triangle_index, max_triangle_index));
    }
}

struct TriangleIntersector<'a> {
    object: &'a PrintableObject,
    sorted_triangles: Vec<usize>,
    start_index: usize,
    end_index: usize,
    pub current_triangles: Vec<usize>,
}

impl<'a> TriangleIntersector<'a> {
    pub fn new(object: &'a PrintableObject) -> Self {
        let mut sorted_triangles: Vec<usize> = (0..object.num_tris).collect();
        sorted_triangles.sort_by(|a, b| {
            let a = object.get_triangle(*a);
            let b = object.get_triangle(*b);

            a.min_z().partial_cmp(&b.min_z()).unwrap()
        });

        return TriangleIntersector {
            object,
            sorted_triangles,
            start_index: 0,
            end_index: 0,
            current_triangles: vec![]
        };
    }

    pub fn get_intersections(&mut self, z_height: f64)  {
        while self.end_index < self.sorted_triangles.len() && 
            self.object.get_triangle(self.sorted_triangles[self.end_index]).min_z() <= z_height {
            self.current_triangles.push(self.sorted_triangles[self.end_index]);

            self.end_index += 1;
        }

        self.current_triangles.retain(|i| {
            let t = self.object.get_triangle(*i);
            t.min_z() <= z_height && t.max_z() >= z_height
        });
    }


}

