
use super::*;

impl PrintableObject {
pub fn generate_nonplanar_wall(triangle: Triangle, dest: &mut Vec<Line>, settings: &PrintSettings) {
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

    if sorted_points[2].z - sorted_points[1].z < settings.layer_height && num_lines > 1 {
        // Make the last line straight across
        dest.last_mut().unwrap().start = sorted_points[1];
    }
}
}