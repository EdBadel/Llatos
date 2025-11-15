use std::collections::HashMap;

use super::*;

// Similar to a mesh, but not closed, used to represent faces
struct Net {
    pub verts: Vec<Vec3>,
    pub indicies: Vec<usize>,
    pub face_normals: Vec<Vec3>,
    pub vertex_normals: Vec<Vec3>,
    pub lines_to_triangles: HashMap<(usize, usize), [usize; 2]>,
}


impl Net {
    pub fn from_triangles(triangles: &Vec<Triangle>) -> Net {
        let mut verts = vec![];
        let mut indicies = vec![];
        let mut face_normals = vec![ORIGIN; triangles.len() * 3];
        let mut vertex_normals = vec![ORIGIN; triangles.len() * 3];

        let mut lines_to_triangles = HashMap::new();

        let mut i = 0;
        for triangle in triangles {
            let p1_idx = if let Some(i) = verts.iter().position(|&v| v == triangle.0) {
                i
            } else {
                verts.push(triangle.0);
                verts.len() - 1
            };

            let p2_idx = if let Some(i) = verts.iter().position(|&v| v == triangle.1) {
                i
            } else {
                verts.push(triangle.1);
                verts.len() - 1
            };

            let p3_idx = if let Some(i) = verts.iter().position(|&v| v == triangle.2) {
                i
            } else {
                verts.push(triangle.2);
                verts.len() - 1
            };

            indicies.append(&mut vec![p1_idx, p2_idx, p3_idx]);
            let face_normal = triangle.normal();
            vertex_normals[p1_idx] += face_normal;
            vertex_normals[p2_idx] += face_normal;
            vertex_normals[p3_idx] += face_normal;
            face_normals.push(face_normal);

            for (a, b) in [(p1_idx, p2_idx), (p2_idx, p3_idx), (p3_idx, p1_idx)].iter() {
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
            i+=1;
        }

        Net {
            verts,
            indicies,
            face_normals,
            vertex_normals,
            lines_to_triangles,
        }
    }

    pub fn triangles(&self) -> impl Iterator<Item = Triangle> + '_ {
        return self.indicies.chunks(3).map(|chunk| Triangle(self.verts[chunk[0]], self.verts[chunk[1]], self.verts[chunk[2]]));
    }

    pub fn offset(&self, offset: f64) -> Net {
        let mut i = 0;
        let mut triangles = vec![];

        self.indicies.chunks(3).for_each(|chunk| {
            let original_dir = self.verts[chunk[0]] - self.verts[chunk[1]];

            let new_points = [
                self.verts[chunk[0]] + self.vertex_normals[chunk[0]] * offset,
                self.verts[chunk[1]] + self.vertex_normals[chunk[1]] * offset,
                self.verts[chunk[2]] + self.vertex_normals[chunk[2]] * offset,
            ];

            let new_dir = new_points[0] - new_points[1];
            if new_dir.dot(original_dir) > 0.0 {
                triangles.push(Triangle(new_points[0], new_points[1], new_points[2]));
            }
        });

        Net::from_triangles(&triangles)
    }
}