use super::BasicPlanarInfillPattern;

pub struct LinesInfill {}

impl BasicPlanarInfillPattern for LinesInfill {
    fn get_lines(&self, aabb: super::AABB, settings: &super::PrintSettings) -> Vec<super::Line> {
        let z = aabb.min.z;

        let mut lines = vec![];

        // 0% = 0 lines
        // 100% = line_dist / nozzle_diameter lines

        let max_num_x_lines = (aabb.width() / settings.nozzle_diameter);
        let num_x_lines = (max_num_x_lines * settings.infill_density).floor() as u32;
        let x_line_spacing = aabb.width() / num_x_lines as f64;

        let max_num_y_lines = (aabb.depth() / settings.nozzle_diameter);
        let num_y_lines = (max_num_y_lines * settings.infill_density).floor() as u32;
        let y_line_spacing = aabb.depth() / num_y_lines as f64;

        for i in 0..num_x_lines {
            let x = i as f64 * x_line_spacing + aabb.min.x ;
            lines.push(super::Line {
                start: super::Vec3::new(x, aabb.min.y, z),
                end: super::Vec3::new(x, aabb.max.y, z),
            });
        }

        for i in 0..num_y_lines {
            let y = i as f64 * y_line_spacing + aabb.min.y ;
            lines.push(super::Line {
                start: super::Vec3::new(aabb.min.x, y, z),
                end: super::Vec3::new(aabb.max.x, y, z),
            });
        }
        
        lines
    }
}