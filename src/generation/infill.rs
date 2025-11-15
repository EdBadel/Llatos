mod lines;
use super::*;
use island::Island;
use lines::LinesInfill;

trait InfillPattern {
    fn generate(&self, aabb: AABB, closed_path: Vec<Line>, dest: &mut Vec<Line>, settings: &PrintSettings);
}

trait BasicPlanarInfillPattern {
    fn get_lines(&self, aabb: AABB, settings: &PrintSettings) -> Vec<Line>;
}


impl<T> InfillPattern for T where T: BasicPlanarInfillPattern {
    fn generate(&self, aabb: AABB, path_lines: Vec<Line>, dest: &mut Vec<Line>, settings: &PrintSettings) {
        // let aabb = path.aabb();
        // let path_lines = path.to_lines();

        let lines = self.get_lines(aabb, settings);

        // dest.extend(lines);
        // return;

        for line in lines {
            // Check for all collisions between the line and the path
            let mut collisions = vec![];

            for path_line in path_lines.iter() {
                if let Some(collision) = line.intersection(path_line) {
                    collisions.push(collision);
                }
            }

            collisions.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

            if collisions.len() % 2 != 0 {
                // println!("Odd number of collisions: {:?}", collisions);
                continue;
            }

            for i in (0..collisions.len()).step_by(2) {
                let start = collisions[i].0;
                let end = collisions[i + 1].0;

                dest.push(Line::new(start, end));
            }
        }


    }
}

impl PrintableObject {    

    pub fn generate_island_infill(&self, island: &Island, dest: &mut Vec<Line>, settings: &PrintSettings) {
        let infill = LinesInfill {};

        let closed_path = island.polyline.offset_lines(-(settings.num_walls as f64 + 1.0) * settings.nozzle_diameter);
        infill.generate( self.aabb.z_slice(island.polyline.points[0].z), closed_path, dest, settings);
    }


    pub fn generate_infill(&mut self, dest: &mut Vec<Line>, settings: &PrintSettings) {
        println!("Generating islands");
        let mut current_height = 0.0;
        while current_height <= self.aabb.max.z {
            print!("\r {:2} / {:2}", current_height, self.aabb.max.z);
            self.get_islands(current_height);
            current_height += settings.layer_height;
        }

        println!("Generating infill");
        let infill = LinesInfill {};
        
        let mut current_height = 0.0;
        let aabb = self.aabb.clone();
        while current_height <= self.aabb.max.z {
            print!("\r {:2} / {:2}", current_height, self.aabb.max.z);
            let islands = self.get_islands(current_height);
            for island in islands {
                let mut polyline = island.polyline.clone();
                polyline.simplify(settings.min_detail_size);

                let closed_path = polyline.offset_lines(settings.num_walls as f64 * settings.nozzle_diameter);
                infill.generate( aabb.z_slice(current_height), closed_path, dest, settings);
            }
            current_height += settings.layer_height;
        } 

        return;
/*
        let mut triangles: Vec<Triangle> = (0..self.num_tris)
            .filter_map(|i| self.get_offset_trianlge(i, settings.nozzle_diameter * settings.num_walls as f64))
            .collect();

        println!("Triangles: {}", triangles.len());

        println!("{:?}, {:?}", triangles[0], triangles[1]);

        triangles.sort_by(|a, b| a.min_z().partial_cmp(&b.min_z()).expect(format!("{:?}, {:?}", a, b).as_str()));

        let mut current_z_height = triangles[0].min_z();

        while current_z_height <= self.aabb.max.z {
            print!("\r {} / {}", current_z_height, self.aabb.max.z);
            let mut lines: Vec<Line> = triangles
                .iter()
                .filter(|t| t.min_z() <= current_z_height && t.max_z() >= current_z_height)
                .map(|&t| Self::triangle_z_intersect(t, current_z_height))
                .collect();

            while !lines.is_empty() {
                let first_line = lines.pop().unwrap();
                let mut current_loop = vec![first_line.start, first_line.end];
                let mut current_point = first_line.end;

                while current_point != first_line.start {
                    let next_line_idx = lines.iter().position(|l| l.start == current_point || l.end == current_point);
                    if next_line_idx.is_none() {
                        current_loop.push(first_line.start);
                        break;
                    }
                    let next_line = lines.remove(next_line_idx.unwrap());
                    let next_point = if next_line.start == current_point { next_line.end } else { next_line.start };
                    current_loop.push(next_point);
                    // let next_point = if next_lne.start == current_point { next_line.end } else { next_line.start };
                }

                let loop_poly = PolyLine::new(current_loop);
                infill.generate(loop_poly, dest, settings);
            }

            current_z_height += settings.layer_height;
        }
    }

    fn triangle_z_intersect(trianle: Triangle, z_height: f64) -> Line {
        let mut points = [trianle.0, trianle.1, trianle.2];
        points.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap());

        if points[1].z < z_height {
            return Line::new(
                points[0].lerp(points[1], (z_height - points[0].z) / (points[1].z - points[0].z)),
                points[0].lerp(points[2], (z_height - points[0].z) / (points[2].z - points[0].z))
            )
        } else {
            return Line::new(
                points[1].lerp(points[2], (z_height - points[1].z) / (points[2].z - points[1].z)),
                points[0].lerp(points[2], (z_height - points[0].z) / (points[2].z - points[0].z))
            )
        }
*/
    }
}