use std::collections::HashMap;

use super::*;

/**
 * Basic idea: Project 3d triangle to 2d plane
 * lines go in the direction from (0,0) -> (1,1)
 * each line starts at the point (0, n * nozzle_width / cos(theta))
 */

// (0, pi) exclusive
const LINE_DIR: f64 = std::f64::consts::FRAC_PI_4;
const LINE_DIR_SIN: f64 = std::f64::consts::FRAC_1_SQRT_2;
const LINE_DIR_COS: f64 = std::f64::consts::FRAC_1_SQRT_2;
const LINE_DIR_COT: f64 = 1.0;

impl PrintableObject {
    pub fn generate_top_bottom_lines(&self, triangles: &Vec<Triangle>, settings: &PrintSettings, dest: &mut Vec<Line>) {

        // return self.generate_top_bottom_lines_linaerly(triangles, settings, dest)
        let linear_spacing = settings.nozzle_diameter / LINE_DIR_SIN;
        let mut lines_by_int = HashMap::<i32, Vec::<Line>>::new();

        println!("");
        let mut num_tris = 0;
        for triangle in triangles  {
            num_tris += 1;
            print!("\rTriangles processed: {}", num_tris );
            let mut sorted_verts = [triangle.0, triangle.1, triangle.2];
            sorted_verts.sort_by(|a, b| 
                exact_intercept(a).partial_cmp( &exact_intercept(&b)).unwrap()
            );

            // Far left to far right
            let edge_1 = sorted_verts[2] - sorted_verts[0];
            let mut edge_1_info = get_notch_info(&sorted_verts[0], &edge_1, settings.nozzle_diameter, linear_spacing);
            // Far left to middle
            let edge_2 = sorted_verts[1] - sorted_verts[0];
            let mut edge_2_info = get_notch_info(&sorted_verts[0], &edge_2, settings.nozzle_diameter, linear_spacing);
            // Middle to far right
            let edge_3 = sorted_verts[2] - sorted_verts[1];
            let mut edge_3_info = get_notch_info(&sorted_verts[1], &edge_3, settings.nozzle_diameter, linear_spacing);

            // let mut edge_1_t = edge_1_info.t;
            // let mut edge_2_t = edge_2_info.t;
            // let mut edge_3_t = edge_3_info.t;

            let mut num_lines_added = 0;
            connect_edges(
                sorted_verts[0], 
                sorted_verts[0],
                edge_1, 
                edge_2, 
                &mut edge_1_info, 
                &mut edge_2_info, 
                &mut num_lines_added, 
                &mut lines_by_int, 
                settings.min_detail_size
            );
            connect_edges(
                sorted_verts[0],
                sorted_verts[1],
                edge_1, 
                edge_3,
                &mut edge_1_info, 
                &mut edge_3_info,
                &mut num_lines_added, 
                &mut lines_by_int, 
                settings.min_detail_size
            );

            // while edge_1_t <= 1. && edge_2_t <= 1. {
            //     let line = Line {
            //         start: sorted_verts[0] + edge_1 * edge_1_t,
            //         end: sorted_verts[0] + edge_2 * edge_2_t,
            //     };

            //     let entry = lines_by_int.entry(edge_1_info.start_x_intercept_idx + num_lines_added).or_insert(Vec::new());

            //     let mut merged = false;
            //     for other_line in entry.iter_mut() {
            //         // if !other_line.parallel(&line) {
            //         //     continue;
            //         // }
            //         if other_line.try_merge(&line) {
            //             merged = true;
            //             break;
            //         }
            //     }

            //     if !merged {
            //         entry.push(line);
            //     }

            //     edge_1_t += edge_1_info.spacing;
            //     edge_2_t += edge_2_info.spacing;
            //     num_lines_added += 1;
            // }

            // while edge_1_t <= 1. && edge_3_t <= 1. {
            //     let line = Line {
            //         start: sorted_verts[0] + edge_1 * edge_1_t,
            //         end: sorted_verts[1] + edge_3 * edge_3_t,
            //     };

            //     let entry = lines_by_int.entry(edge_1_info.start_x_intercept_idx + num_lines_added).or_insert(Vec::new());

            //     let mut merged = false;
            //     for other_line in entry.iter_mut() {
            //         // if !other_line.parallel(&line) {
            //         //     continue;
            //         // }
            //         if other_line.try_merge(&line) {
            //             merged = true;
            //             break;
            //         }
            //     }

            //     if !merged {
            //         entry.push(line);
            //     }

            //     edge_1_t += edge_1_info.spacing;
            //     edge_3_t += edge_3_info.spacing;
            //     num_lines_added += 1;
            // }
        
            
        }

        // dest.extend(lines_by_int.get(&20).unwrap().iter());
        for (_, lines) in lines_by_int.iter() {
            dest.extend(lines.iter());
        }
    }

    pub fn generate_top_bottom_lines_linaerly(&self, triangles: &mut Vec<Triangle>, settings: &PrintSettings, dest: &mut Vec<Line>) {
        // dest.extend(triangles.iter().flat_map(|t| t.lines()));
        // return;
        
        triangles.sort_by(|a, b| 
            min_intercept(a).partial_cmp(&min_intercept(b)).unwrap()
        );
        let linear_spacing = settings.nozzle_diameter / LINE_DIR_SIN;
        let mut current_intercept = min_intercept(&triangles[0]).align_to(linear_spacing);
            
        let mut current_triangles: Vec<_> = triangles.iter().filter(|t| in_intercept_range(t, current_intercept)).collect();

        let mut i = current_triangles.len();
        while i < triangles.len() {
            let mut current_triangles: Vec<_> = triangles.iter().filter(|t| in_intercept_range(t, current_intercept)).collect();
            while  i < triangles.len() && min_intercept(&triangles[i]) < current_intercept  {
                current_triangles.push(&triangles[i]);
                i += 1;
            }

            let mut polylines: Vec<PolyLine> = Vec::new();

            for triangle in current_triangles {
                let result = triangle_intersection(triangle, current_intercept);
              dest.push(result);
                // let mut joined = false;
                // for polyline in polylines.iter_mut() {
                //     if polyline.try_join(&result) {
                //         joined = true;
                //         break;
                //     }
                // }

                // if !joined {
                //     polylines.push(PolyLine::new(vec![result.start, result.end]));
                // }
            }

            join_polylines(&mut polylines);

            // polylines.iter_mut().for_each(|p| p.simplify(settings.min_detail_size));
            // dest.extend(polylines.iter().flat_map(|p| p.to_lines()));

            current_intercept += linear_spacing;
        }
    }
}

fn connect_edges(
    start_1: Vec3,
    start_2: Vec3,
    edge_1: Vec3, 
    edge_2: Vec3, 
    edge_1_info: &mut NotchInfo,
    edge_2_info: &mut NotchInfo,
    num_lines_added: &mut i32,
    dest: &mut HashMap<i32, Vec<Line>>,
    detail_size: f64
)  {
    while edge_1_info.t <=  1. && edge_2_info.t <=  1. {
        let mut line = Line {
            start: start_1 + edge_1 * edge_1_info.t,
            end: start_2 + edge_2 * edge_2_info.t,
        };

        // Orient the edge so it is always going left to right
        if line.end.x < line.start.x {
            line = line.reverse();
            // std::mem::swap(&mut line.start, &mut line.end);
        }

        let mut unneeded_line = None;
        let x_incercept = 0;//edge_1_info.start_x_intercept_idx + *num_lines_added;

        if(line.length_squared() > 0.0) {
            let entry = dest.entry(x_incercept).or_insert(Vec::new());
            let mut parallel_lines = entry.iter_mut().filter(|other_line| other_line.parallel(&line));
            /*
                We have to check both ends of the new line, in case it joins two existing lines. 
                If only one of the ends matches, we can merge the lines.
             */
            let matches_start = parallel_lines.find(|other_line| other_line.end == line.start );
            let matches_end = parallel_lines.find(|other_line| other_line.start == line.end );


            if matches_end.is_none() && matches_start.is_none() {
                entry.push(line);
            } else if matches_start.is_some() && matches_end.is_some() {
                let clone = matches_end.expect("Shouldn't happen").clone();
                matches_start.unwrap().end = clone.end;
                // Remove matches end
                unneeded_line = Some(clone);
            } else if matches_start.is_some() {
                matches_start.unwrap().end = line.end;
            } else if matches_end.is_some() {
                matches_end.unwrap().start = line.start;
            }
        } else {
            println!("Zero length line");
        }

        if let Some(unneeded_line) = unneeded_line {
            dest.get_mut(&x_incercept).unwrap().retain(|line| line != &unneeded_line);
        } 

        edge_1_info.t += edge_1_info.spacing;
        edge_2_info.t += edge_2_info.spacing;
        *num_lines_added += 1;
    }
}

fn exact_intercept(v: &Vec3) -> f64 {
    return -v.y * LINE_DIR_COT + v.x;
}

fn min_intercept(t: &Triangle) -> f64 {
    return exact_intercept(&t.0).min(exact_intercept(&t.1)).min(exact_intercept(&t.2));
}

fn max_intercept(t: &Triangle) -> f64 {
    return exact_intercept(&t.0).max(exact_intercept(&t.1)).max(exact_intercept(&t.2));
}

fn in_intercept_range(t: &Triangle, i: f64) -> bool {
    let min = min_intercept(t);
    let max = max_intercept(t);
    return i >= min && i <= max;
}

fn triangle_intersection(t: &Triangle, i: f64) -> Line {
    let mut sorted_verts = [t.0, t.1, t.2];
    sorted_verts.sort_by(|a, b| 
        exact_intercept(a).partial_cmp( &exact_intercept(&b)).unwrap()
    );

    /*
        Imagine this triangle (ABC) and the intercept I:
                     B   /
             A      /   /
            /      /   /   C
        0 _/______/___/____/_ n
          a      b   I   c
        We can see that I > b, so we need to do intersection with AC and BC
        If instead I < b, we need to do intersection with AB and AC:
                  /  B   
             A   /  /    
            /   /  /       C
        0 _/___/__/________/_ n
          a   I  b        c
     */

    let intercepts = [ exact_intercept(&sorted_verts[0]), exact_intercept(&sorted_verts[1]), exact_intercept(&sorted_verts[2])];

    let ac_dist = intercepts[2] - intercepts[0];

    if intercepts[1] < i {
        // Were dealing with AB and AC
        return Line::new(
            sorted_verts[0].lerp(sorted_verts[1], (i - intercepts[0])  / (intercepts[1] - intercepts[0])),
            sorted_verts[0].lerp(sorted_verts[2], (i - intercepts[0]) / ac_dist),
        );
    } else {
        return Line::new(
            sorted_verts[1].lerp(sorted_verts[2], (i - intercepts[1]) / (intercepts[2] - intercepts[1])),
            sorted_verts[0].lerp(sorted_verts[2], (i - intercepts[0]) / ac_dist),
        );
    }
}

fn join_polylines(polylines: &mut Vec<PolyLine>) {
    // let last_len = polylines.len();
    let mut did_join = true;
    let mut lines_to_remove = vec![];

    while did_join {
        did_join = false;
        polylines.retain(|line| !lines_to_remove.contains(line));

        for i in 0..polylines.len() {
            let (left, right) = &mut polylines.split_at_mut(i + 1);
            let line_i = left.last_mut().unwrap();

            for j in 0..right.len() {
                // if i == j {
                //     continue;
                // }

                if line_i.try_join(&right[j]) {
                    lines_to_remove.push(right[j].clone());
                    did_join = true;
                }
            }
        }

    }
}

trait AlignToExt {
    fn align_to(&self, alignment: Self) -> Self;
}

impl AlignToExt for f64 {
    fn align_to(&self, alignment: f64) -> f64 {
        return (self / alignment).ceil() * alignment;
    }

}
struct NotchInfo {
    t: f64,
    spacing: f64,
    start_x_intercept_idx: i32,
}

fn get_notch_info(point: &Vec3, dir: &Vec3, nozzle_width: f64, linear_spacing: f64) -> NotchInfo {
    let inital_x_intercept = -point.y * LINE_DIR_COT + point.x;
    let d_x_intercept = (-dir.y * LINE_DIR_COT + dir.x).abs();

    let first_notch_x_intercept_idx = (inital_x_intercept / linear_spacing).ceil();
    let first_notch_x_intercept = first_notch_x_intercept_idx * linear_spacing;
    let first_notch_t = (first_notch_x_intercept - inital_x_intercept) / d_x_intercept;

    return NotchInfo {
        t: first_notch_t,
        spacing: linear_spacing / d_x_intercept,
        start_x_intercept_idx: first_notch_x_intercept_idx as i32,
    };
}

// // returns (first notch, spacing between notches)
// fn get_notch_info(
//     x: f64,
//     y: f64,
//     dx: f64,
//     dy: f64,
//     nozzle_width: f64,
//     linear_spacing: f64,
// ) -> (f64, f64) {
//     // Returns the x intercept of the line passing through (x, y) with angle LINE_DIR
//     // Equation is (tcos(LINE_DIR) + x, tsin(LINE_DIR) + y)
//     // So we need to find t such that tsin(LINE_DIR) + y = 0
//     // t = -y / sin(LINE_DIR)
//     // Solve for x
//     // x = tcos(LINE_DIR) + x = (-y / sin(LINE_DIR))cos(LINE_DIR) + x
//     // x = -y * cos(LINE_DIR) / sin(LINE_DIR) + x

//     let start_x_intercept = -y * LINE_DIR_COT + x;
//     let d_x_intercept = (-dy * LINE_DIR_COT + dx).abs();

//     let first_notch_x_intercept = (start_x_intercept / linear_spacing).ceil() * linear_spacing;
//     let first_notch_t = (first_notch_x_intercept - start_x_intercept) / d_x_intercept;

//     if (first_notch_t < 0.0) {
//         println!("Bad T");
//     }

//     return (first_notch_t, linear_spacing / d_x_intercept);
//     // Find the first notch
//     // (x, y) + (t * cos(theta), t * sin(theta)) must satisfy ()
// }
