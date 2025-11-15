use std::{collections::VecDeque, thread::current};

use island::Island;

use super::*;
use crate::settings::*;

fn generate_wall(triangle: Triangle, dest: &mut Vec<Line>, settings: &PrintSettings) {

    let mut sorted_points = [triangle.0, triangle.1, triangle.2];
    sorted_points.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap());

    let delta_z_0 = sorted_points[1].z - sorted_points[0].z;
    let delta_z_1 = sorted_points[2].z - sorted_points[1].z;
    let delta_z_2 = sorted_points[2].z - sorted_points[0].z;

    let half_layer_height = settings.layer_height / 2.0;

    let mut current_z_height = ((sorted_points[0].z + half_layer_height) / settings.layer_height)
        .ceil()
        * settings.layer_height;
    let mut num_lines = 0;
    while current_z_height <= sorted_points[2].z {
        num_lines += 1;
        let current_line = if current_z_height > sorted_points[1].z {
            Line::new(
                sorted_points[1].lerp(
                    sorted_points[2],
                    (current_z_height - sorted_points[1].z) / delta_z_1,
                ),
                sorted_points[0].lerp(
                    sorted_points[2],
                    (current_z_height - sorted_points[0].z) / delta_z_2,
                ),
            )
        } else {
            Line::new(
                sorted_points[0].lerp(
                    sorted_points[1],
                    (current_z_height - sorted_points[0].z) / delta_z_0,
                ),
                sorted_points[0].lerp(
                    sorted_points[2],
                    (current_z_height - sorted_points[0].z) / (delta_z_2),
                ),
            )
        };
        dest.push(current_line);
        current_z_height += settings.layer_height;
    }

    if (sorted_points[2].z - sorted_points[1].z < settings.layer_height && num_lines > 1) {
        // Make the last line straight across
        dest.last_mut().unwrap().start = sorted_points[1];
    }
}

impl PrintableObject {
    pub fn generate_island_wall(&self, island: &Island, dest: &mut Vec<Line>, settings: &PrintSettings) {
        if island.triangles.len() != island.polyline.points.len() - 1 {
            panic!("Island triangle count does not match polyline point count");
        }
         
        let skin_triangle_indexes = vec![]; 
        // island.triangles.iter().enumerate().filter_map(|(i, t_idx)| {
        //     if self.is_skin(*t_idx, settings) {
        //         return Some(i);
        //     }
        //     return None;
        // }).collect::<Vec<_>>();
        let mut polylines =  island.polyline.split_at_indexes(skin_triangle_indexes);
        polylines.iter_mut().for_each(|p| { p.simplify(settings.min_detail_size); });
        
        for i in 0..settings.num_walls {
            let offset = i as f64 * settings.nozzle_diameter;
            for polyline in polylines.iter() {
                // polyline.simplify(settings)
                dest.extend(polyline.offset_lines(-offset));
            }
        }
    }

    pub fn generate_island_walls(&mut self, dest: &mut Vec<Line>, settings: &PrintSettings) {
        let mut current_z = 0.0;

        while current_z <= self.aabb.max.z {
            let mut islands = self.get_islands(current_z).clone();
            for island in islands.iter_mut() {
                island.simplify(settings.min_detail_size);

                for i in 0..settings.num_walls {
                    let offset = i as f64 * settings.nozzle_diameter;
                    let offset_lines = island.polyline.offset_lines(offset);
                    dest.extend(offset_lines.iter().enumerate().filter_map(|(i, l)| {
                        if self.is_skin(island.triangles[i], settings) {
                            return None;
                        }
                        return Some(*l);
                    }));


                    // let mut offset_polyline = island.polyline.offset(offset, &island.polyline.normal);
                    // offset_polyline.simplify(settings.min_detail_size);
                    // dest.extend(offset_polyline.to_lines());
                }



            }

            current_z += settings.layer_height;
        }
    }

    pub fn generate_walls(&self, dest: &mut Vec<Line>, settings: &PrintSettings) {
        let mut triangles = (0..self.num_tris).filter(|i| true || !self.is_skin(*i, settings)).collect::<Vec<_>>();
        
        triangles.sort_by(|&a, &b| 
            self.get_triangle(a).min_z()
                .partial_cmp(
                    &self.get_triangle(b).min_z()
                ).unwrap()
        );
        
        let mut current_height = 0.0;
        println!("Generating walls");

        while current_height <= self.aabb.max.z {
            print!("\r{:2}/ {:2}", current_height, self.aabb.max.z);
            // return;

            let mut usable_triangles: Vec<usize> = triangles.iter().filter(|&&i| {
                let t = self.get_triangle(i);
                t.min_z() <= current_height && t.max_z() >= current_height
            }).map(|i| *i).collect();

            while !usable_triangles.is_empty() {
                // let res = (triangle_z_intersect(&self.get_triangle(usable_triangles.pop().unwrap()), current_height));
                // if res.is_some() {
                //     dest.push(res.unwrap());
                // }
                if let Some (mut result) = self.geneate_planar_z_offset_loop(&mut usable_triangles, current_height, &settings){
                    // result.points.simplify(settings.min_detail_size);

                    // polyline.(settings.min_detail_size);
                    for i in 0..settings.num_walls {
                        let offset = i as f64 * settings.nozzle_diameter;
                        let mut offset_polyline = result.points.offset(offset, &result.normals);
                        // if(offset)
                        offset_polyline.simplify(settings.min_detail_size); 
                        dest.extend(offset_polyline.to_lines());
                    }
                }
            }

            current_height += settings.layer_height;
        }
    }

    // Returns (points,)
    pub fn geneate_planar_z_offset_loop(&self, triangles: &mut Vec<usize>, z_height: f64, settings: &PrintSettings) -> Option<WallSegment> {
        let mut current_triangle = triangles.pop().unwrap();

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

            if(!triangles.contains(&next_triangle)) {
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

            current_line = new_line;
        }

        return Some(WallSegment {
            points: PolyLine::new(current_points),
            normals,
        });

    }

    // fn get_triangle_lines_in_z_range(&self, triangle_idx: usize, z_height: f64) -> [[usize; 2]; 2] {
    //     let mut points = self.get_point_idxs(triangle_idx);
    //     points.sort_by(|&a, &b| self.points[a].z.partial_cmp(&self.points[b].z).unwrap());

    //     let mut result;
    //     if self.points[points[1]].z > z_height {
    //         result= [[points[0], points[1]], [points[0], points[2]]];
    //     } else {
    //         result = [[points[1], points[2]], [points[0], points[2]]];
    //     }
    //     result[0].sort();
    //     result[1].sort();
    //     result
    // }

    // fn lerp_between_points_at_z_height(&self, a_idx: usize, b_idx: usize, z_height: f64) -> (Vec3, f64) {
    //     let t = (z_height - self.points[a_idx].z) / (self.points[b_idx].z - self.points[a_idx].z);
    //     if (self.points[b_idx].z - self.points[a_idx].z) == 0.0 {
    //         // println!("Small");
    //         return (self.points[a_idx], 0.0);
    //     }

    //     return (self.points[a_idx].lerp(self.points[b_idx], t), t);
    // }

    // fn intermediate_normal(&self, a_idx: usize, b_idx: usize, t: f64) -> Vec3 {
    //     let normal_a = self.vertex_normals[a_idx];
    //     let normal_b = self.vertex_normals[b_idx];
    //     let mut result = normal_a.lerp(normal_b, t);
    //     result.z = 0.0;
    //     result.normalize() 
    // }
}


struct WallSegment {
    points: PolyLine,
    normals: Vec<Vec3>,
}

// an island is a list of lines that forms a loop (ordered, so start[i] == end[i+1])
// fn identitfy_islands(lines: Vec<Line>) -> Vec<Vec<Line>> {
//     let mut finished_islands: Vec<Vec<Line>> = Vec::new();
//     let mut working_islands: Vec<Vec<Line>> = vec![vec![*lines.last().unwrap()]];

//     let mut queue = VecDeque::from(lines[0..lines.len() - 2].to_vec());
    
//     while !queue.is_empty() {
//         let line = queue.pop_front().unwrap();
        
//         if working_islands.is_empty() {
//             working_islands.push(vec![line]);
//             continue;
//         }

//         let mut found_island = false;
//         let mut finished_island = None;

//         working_islands.retain_mut(|island| {
//             if found_island {
//                 return true;
//             }

//             match island.last().unwrap().extends(&line) {
//                 Some(LinePoint::Start) => {
//                     island.push(line);
//                     found_island = true;
//                 }
//                 Some(LinePoint::End) => {
//                     island.push(line.reverse());
//                     found_island = true;
//                 }
//                 None => {
//                     return true;
//                 }
//             }

//             // if we finish the loop, remove it from working_islands, return
//             if let Some(_) = (island.last().unwrap().extends(&island[0])) {
//                 finished_island = Some(island.clone());
//                 return false;
//                 // working_islands.ret  
//             }

//             true
//         });
    
//         if let Some(island) = finished_island {
//             // working_islands.retain(|i| i != island);
//             finished_islands.push(island);
//         }
        
//         if(!found_island) {
//             queue.push_back(line);
//         }
//     }
//     finished_islands
// }

// // Simplify an island by removing lines that are parallel to the previous line
// fn simplify_island(island: Vec<Line>) -> Vec<Line> {
//     let mut simplified_island: Vec<_> = island.iter().map(|l| l.start).collect();

//     // Simplify until simplifying doesn't do anything
//     let mut last_len = simplified_island.len();
//     loop {

//         let i = 0;
//         simplified_island.retain(|point| {
//             let prev_point = (if i == 0 {
//                 &simplified_island.last().unwrap()
//             } else {
//                 &simplified_island[i - 1]
//             });

//             let next_point = (if i == simplified_island.len() - 1 {
//                 &simplified_island.first().unwrap()
//             } else {
//                 &simplified_island[i + 1]
//             });

//             if(Line::new(*prev_point, *next_point).dist_to_point(*point) < 0.01) {
//                 return false;
//             }

//             return true;
//         });

//         let new_len = simplified_island.len();
//         if(new_len == last_len) {
//             break;
//         } else {
//             last_len = new_len;
//         }
//     }

//     simplified_island
// }

fn triangle_in_z_range(triangle: &Triangle, z: f64) -> bool {
    let min_z = triangle.0.z.min(triangle.1.z).min(triangle.2.z);
    let max_z = triangle.0.z.max(triangle.1.z).max(triangle.2.z);
    z >= min_z && z <= max_z
}

fn triangle_z_intersect(triangle: &Triangle, z: f64) -> Option<Line> {
        // (19.3704243, -57.9712944, 4.063095099999998), (21.3341408, -54.1850395, 0), (18.9543171, -60.6037979, 0)
    let mut sorted_points = [triangle.0, triangle.1, triangle.2];
    sorted_points.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap());

    //  (21.3341408, -54.1850395, 0), (18.9543171, -60.6037979, 0), (19.3704243, -57.9712944, 4.063095099999998)
    let delta_z_0 = sorted_points[1].z - sorted_points[0].z; //0
    let delta_z_1 = sorted_points[2].z - sorted_points[1].z; // 4
    let delta_z_2 = sorted_points[2].z - sorted_points[0].z; // 4

    if sorted_points[0].z == z && sorted_points[1].z == z && sorted_points[2].z == z {
        println!("Flat tri");
        return None;
    } 


    if sorted_points[0].z == z && sorted_points[1].z == z {
        return Some(Line::new(sorted_points[0], sorted_points[1]));
    } else if sorted_points[1].z == z && sorted_points[2].z == z {
        return Some(Line::new(sorted_points[1], sorted_points[2]));
    } 

    /*
     let current_line = if current_z_height > sorted_points[1].z {
            Line::new(
                sorted_points[1].lerp(
                    sorted_points[2],
                    (current_z_height - sorted_points[1].z) / delta_z_1,
                ),
                sorted_points[0].lerp(
                    sorted_points[2],
                    (current_z_height - sorted_points[0].z) / delta_z_2,
                ),
            )
        } else {
            Line::new(
                sorted_points[0].lerp(
                    sorted_points[1],
                    (current_z_height - sorted_points[0].z) / delta_z_0,
                ),
                sorted_points[0].lerp(
                    sorted_points[2],
                    (current_z_height - sorted_points[0].z) / (delta_z_2),
                ),
            )
        };
     */
    let result = if z > sorted_points[1].z {
        Line::new(
            sorted_points[1].lerp(
                sorted_points[2],
                (z - sorted_points[1].z) / delta_z_1,
            ),
            sorted_points[0].lerp(
                sorted_points[2],
                (z - sorted_points[0].z) / delta_z_2,
            ),
        )
    } else {
        Line::new(
            sorted_points[0].lerp(
                sorted_points[1],
                (z - sorted_points[0].z) / delta_z_0,
            ),
            sorted_points[0].lerp(
                sorted_points[2],
                (z - sorted_points[0].z) / (delta_z_2),
            ),
        )
    };

    if(result.start == result.end) {
        return None;
    }

    Some(result)
}