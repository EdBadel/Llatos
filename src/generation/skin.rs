use core::f64;
use std::collections::VecDeque;

use crate::settings::PrintSettings;

use super::*;

impl PrintableObject {
    pub fn generate_nonplanar_skin(&self, dest: &mut Vec<Line>, settings: &PrintSettings) {
        let triangles = (0..self.num_tris).filter(|&i| {
            // let ang = (self.face_normals[i].z / self.face_normals[i].length());
            // return ang.acos() <= settings.max_overhang_angle || (-ang).acos() <= settings.max_overhang_angle
            // self.face_normals[i].angle_between(&UP) <= settings
            self.is_skin(i, settings)
        }).collect();


        let mut max_points =  [
            &self.aabb.min, 
            &self.aabb.max,
            &Vec3::new(self.aabb.max.x, self.aabb.min.y, 0.),
            &Vec3::new(self.aabb.min.x, self.aabb.max.y, 0.)
            ];

        // "Forward" lines
        let forward_line_direction = settings.skin_angle;
        let forward_line_direction_cot = forward_line_direction.tan().recip();
        let forward_linear_spacing = settings.nozzle_diameter / forward_line_direction.sin();
        let min_forward_intercept = max_points.iter().fold(f64::INFINITY, |acc, &point| {
            let intercept = Self::point_intercept(point, forward_line_direction_cot);
            return intercept.min(acc);
        });
        let max_forward_intercept = max_points.iter().fold(f64::NEG_INFINITY, |acc, &point| {
            let intercept = Self::point_intercept(point, forward_line_direction_cot);
            return intercept.max(acc);
        });

        let mut current_forward_intercept = min_forward_intercept;
        while current_forward_intercept < max_forward_intercept {
            print!("\r{:2} / {:2}", current_forward_intercept, max_forward_intercept);
            let mut polylines = self.generate_single_intercept_lines(&triangles, current_forward_intercept, dest, forward_line_direction_cot);
            for mut polyline in polylines {
                polyline.simplify(settings.min_detail_size);
                for layer_num in (0..settings.skin_num_layers).step_by(2) {
                    dest.extend(
                        polyline.offset_lines(settings.layer_height * layer_num as f64)
                    );
                }
            }
            // dest.extend(polylines.into_iter().flat_map(|polyline| polyline.to_lines()));
            current_forward_intercept += forward_linear_spacing;
        }

        let backward_line_direction = forward_line_direction + f64::consts::FRAC_PI_2;
        let backward_line_direction_cot = backward_line_direction.tan().recip();
        let backward_linear_spacing = (settings.nozzle_diameter / backward_line_direction.sin()).abs();
        let min_backward_intercept = max_points.iter().fold(f64::INFINITY, |acc, &point| {
            let intercept = Self::point_intercept(point, backward_line_direction_cot);
            return intercept.min(acc);
        });

        let max_backward_intercept = max_points.iter().fold(f64::NEG_INFINITY, |acc, &point| {
            let intercept = Self::point_intercept(point, backward_line_direction_cot);
            return intercept.max(acc);
        });

        let mut current_backward_intercept = min_backward_intercept;
        while current_backward_intercept < max_backward_intercept {
            print!("\r{:2} / {:2}", current_backward_intercept, max_backward_intercept);
            let mut polylines = self.generate_single_intercept_lines(&triangles, current_backward_intercept, dest, backward_line_direction_cot);
            for mut polyline in polylines {
                polyline.simplify(settings.min_detail_size);
                for layer_num in (1..settings.skin_num_layers).step_by(2) {
                    dest.extend(
                        polyline.offset_lines(settings.layer_height * layer_num as f64)
                    );
                }
            }
            // dest.extend(polylines.into_iter().flat_map(|polyline| polyline.to_lines()));
            current_backward_intercept += backward_linear_spacing;
        }



        

        // for layer_num in 0..settings.skin_num_layers {
        //     let layer_num = layer_num as f64;
        //     let line_direction = settings.skin_angle + layer_num * f64::consts::FRAC_PI_2;
        //     let line_direction_cot = line_direction.tan().recip();
        //     let linear_spacing = settings.nozzle_diameter / line_direction.sin();

        //     let mut intercepts = [
        //         Self::point_intercept(&self.aabb.min, line_direction_cot), 
        //         Self::point_intercept(&self.aabb.max, line_direction_cot),
        //         Self::point_intercept(&Vec3::new(self.aabb.max.x, self.aabb.min.y, 0.), line_direction_cot),
        //         Self::point_intercept(&Vec3::new(self.aabb.min.x, self.aabb.max.y, 0.), line_direction_cot)
        //         ];
            
               
        //     intercepts.sort_by(|a, b| a.partial_cmp(b).unwrap());
        //     let mut current_intercept = intercepts[0];

        //     while current_intercept < intercepts[3] {
        //         print!("\r{} / {}", current_intercept, intercepts[3]);
        //         let polylines = self.generate_single_intercept_lines(&triangles, current_intercept, 0.,  dest, settings);
        //         dest.extend(polylines.into_iter().flat_map(|polyline| polyline.to_lines()));
        //         current_intercept += linear_spacing;
        //     }
        //     print!("\r");
        // }
   
    }

    // generates the lines  that are colinear with the given intercept
    fn generate_single_intercept_lines(&self, triangles: &Vec<usize>, intercept: f64, dest: &mut Vec<Line>, angle_cot: f64) -> Vec<NormalPolyLine>{
        // let mut angle_cot = settings.skin_angle.tan().recip();

        let mut useful_triangles: Vec<_> = 
            triangles.iter().filter(|&&i| {
                let t = self.get_triangle(i);
        
                return t.min(|v| Self::point_intercept(&v, angle_cot)) <= intercept && 
                    t.max(|v| Self::point_intercept(&v, angle_cot)) >= intercept;
            }).collect();  

        let mut polylines = Vec::new();


        while !useful_triangles.is_empty() {
            // The following code uses forward + backward language, It doesn't actually matter which one goes which way
            // because the line can only pass through 2 sides of a triangle

            let mut result = VecDeque::new();
            let mut normals = VecDeque::new();
            let mut forward_triangle = *useful_triangles.pop().unwrap();
            let mut backward_triangle = forward_triangle;
            let first_triangle_info = self.triangle_intercept_intersection(&forward_triangle, intercept, angle_cot)  ;
            let mut last_used_forward_line = first_triangle_info[0].points;
            let mut last_used_backwards_line =  first_triangle_info[1].points;
            result.push_front(first_triangle_info[0].point);
            result.push_back(first_triangle_info[1].point);
            normals.push_front(-first_triangle_info[0].normal);
            normals.push_back(-first_triangle_info[1].normal);

            while useful_triangles.contains( &&self.get_trianlge_connecting(last_used_forward_line[0], last_used_forward_line[1], forward_triangle)) {    
                forward_triangle = self.get_trianlge_connecting(last_used_forward_line[0], last_used_forward_line[1], forward_triangle);
                useful_triangles.retain(|&&i| i != forward_triangle);

                let info = self.triangle_intercept_intersection(&forward_triangle, intercept, angle_cot);
                if info[0].point == *result.front().unwrap() {
                    result.push_front(info[1].point);
                    normals.push_front(-info[1].normal);
                    last_used_forward_line = info[1].points;
                } else {
                    result.push_front(info[0].point);
                    normals.push_front(-info[0].normal);
                    last_used_forward_line = info[0].points;
                }
            }

            while useful_triangles.contains( &&self.get_trianlge_connecting(last_used_backwards_line[0], last_used_backwards_line[1], backward_triangle)) {
                backward_triangle = self.get_trianlge_connecting(last_used_backwards_line[0], last_used_backwards_line[1], backward_triangle);
                useful_triangles.retain(|&&i| i != backward_triangle);

                let info = self.triangle_intercept_intersection(&backward_triangle, intercept, angle_cot);
                if info[0].point == *result.back().unwrap() {
                    result.push_back(info[1].point);
                    normals.push_back(-info[1].normal);
                    last_used_backwards_line = info[1].points;
                } else {
                    result.push_back(info[0].point);
                    normals.push_back(-info[0].normal);
                    last_used_backwards_line = info[0].points;
                }
            }
            
            let polyline = NormalPolyLine {
                points: result.into(),
                normal: normals.into(),
            };
            
            //  PolyLine::new(vec![*result.front().unwrap(), *result.back().unwrap()]);
            // let mut polyline = PolyLine::new(result.into());
            // polyline.simplify();
            polylines.push(polyline);
        } 
        
        for polyline in &mut polylines {
            for normal in &mut polyline.normal {
                if normal.z < 0. {
                    normal.z *= -1.
                }
            }
        }

        return polylines;
    }   

    fn triangle_intercept_intersection(&self, traingle_idx: &usize, intercept: f64, angle_cot: f64) -> [TriangleLineIntersection; 2] {
        let mut points_intercepts_and_idxs: Vec<(usize, f64, Vec3)> = (0..3).map(|i| (
            self.indicies[traingle_idx * 3 + i],
            Self::point_intercept(&self.points[self.indicies[traingle_idx * 3 + i]], angle_cot),
            self.points[self.indicies[traingle_idx * 3 + i]]
        )).collect();


        points_intercepts_and_idxs.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

        let [point_a, point_b, point_c] = points_intercepts_and_idxs.as_slice() else { panic!("Invalid triangle") };
        
        let long_edge_t = (intercept - point_a.1) / (point_c.1 - point_a.1);
        let long_edge_point = point_a.2.lerp(point_c.2, long_edge_t);
        let long_edge_normal = self.vertex_normals[point_a.0].lerp(self.vertex_normals[point_c.0], long_edge_t);

        let mut result = [TriangleLineIntersection {
            points: [point_a.0, point_c.0],
            point: long_edge_point,
            normal: long_edge_normal
        }, TriangleLineIntersection {
            points: [0, 0], point: ORIGIN, normal:ORIGIN
        }];

        if point_b.1 < intercept {
            let t = (intercept - point_b.1) / (point_c.1 - point_b.1);
            result[1] = TriangleLineIntersection {
                points: [point_b.0, point_c.0],
                point: point_b.2.lerp(point_c.2, t),
                normal: self.vertex_normals[point_b.0].lerp(self.vertex_normals[point_c.0], t).normalize()
            };
        } else {
            let t = (intercept - point_a.1) / (point_b.1 - point_a.1);
            result[1] = TriangleLineIntersection {
                points: [point_a.0, point_b.0],
                point: point_a.2.lerp(point_b.2, t),
                normal: self.vertex_normals[point_a.0].lerp(self.vertex_normals[point_b.0], t).normalize()
            };
        }

        // if result[0].1.dist_sq(&result[1].1) <= 0.001 {
        //     // println!("Triangle: {:?}", self.get_triangle(*traingle_idx));
        // }

        return result;
    }

    fn point_intercept(point: &Vec3, angle_cot: f64) -> f64 {
        -point.y * angle_cot + point.x
    }
}

struct TriangleLineIntersection {
    points: [usize; 2],
    point: Vec3,
    normal: Vec3
}