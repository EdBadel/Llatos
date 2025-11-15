use crate::settings::PrintSettings;

use super::*;

impl PrintableObject {
    pub fn is_skin(&self, triangle_idx: usize, settings: &PrintSettings) -> bool {
        let normal = self.get_triangle(triangle_idx).normal();
        // return normal.angle_between(&UP).abs() <= settings.max_overhang_angle;

        return normal.angle_between(&UP) <= settings.max_overhang_angle || normal.angle_between(&DOWN) <= settings.max_overhang_angle;
    }

    pub fn line_is_valid(&self, line: &Line, settings: &PrintSettings) -> bool {
        let dir = line.end - line.start;
        let cos_angle = dir.z / dir.length();
        let angle = cos_angle.asin().abs();
        return angle < settings.max_overhang_angle;

    }
}