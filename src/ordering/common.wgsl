@group(1) @binding(0)
var<storage, read> gantry_aabbs: array<f32>;


// Returns true if b is a child of a; so
// B must be printed after A, so printing B blocks A ( b is above a )
// Swept mesh along A intersects with B
fn is_child_of(a_idx: u32, b_idx: u32) -> bool {
    let a_start = vec3<f32>(lines[a_idx * 6], lines[a_idx * 6 + 1], lines[a_idx * 6 + 2]);
    let a_end = vec3<f32>(lines[a_idx * 6 + 3], lines[a_idx * 6 + 4], lines[a_idx * 6 + 5]);
    let rev_a_dir = a_start - a_end;
    let b_start = vec3<f32>(lines[b_idx * 6], lines[b_idx * 6 + 1], lines[b_idx * 6 + 2]);
    let b_end = vec3<f32>(lines[b_idx * 6 + 3], lines[b_idx * 6 + 4], lines[b_idx * 6 + 5]);

    if(true) {
        return a_start.z < b_start.z && a_start.z + 1 > b_start.z;
    }

    // We need to test if b_start is inside aabb of the toolhead when it is poisitioned at a, or if it intersects any aabb
    for(var i = 0; i < i32(arrayLength(&gantry_aabbs)); i += 6) {
        let aabb_min = vec3<f32>(gantry_aabbs[i], gantry_aabbs[i + 1], gantry_aabbs[i + 2]) + a_start;
        let aabb_max = vec3<f32>(gantry_aabbs[i + 3], gantry_aabbs[i + 4], gantry_aabbs[i + 5]) + a_start;

        if (parallelogram_aabb_collision(Parallelogram(b_start, b_end, rev_a_dir), AABB(aabb_min, aabb_max))) {
            return true;
        }
    }

    return false;
}

struct Parallelogram {
    point1: vec3<f32>,
    point2: vec3<f32>,
    dir: vec3<f32>,
}

struct AABB {
    min: vec3<f32>,
    max: vec3<f32>,
}

fn parallelogram_aabb_collision(p: Parallelogram, box: AABB) -> bool {
    // Calculate the four corners of the parallelogram
    let corner1 = p.point1;
    let corner2 = p.point2;
    let corner3 = p.point2 + p.dir;
    let corner4 = p.point1 + p.dir;

    // Check if any corner is inside the AABB
    if (point_in_aabb(p.point1, box) || 
        point_in_aabb(p.point2, box) || 
        point_in_aabb(p.point2 + p.dir, box) || 
        point_in_aabb(p.point1 + p.dir, box)) {
        return true;
    }

    // Check for intersection between parallelogram edges and AABB faces
    var edges = array<vec3<f32>, 4>(
        corner2 - corner1,
        corner3 - corner2,
        corner4 - corner3,
        corner1 - corner4
    );



    for (var i = 0u; i < 4u; i++) {
        if (edge_aabb_intersection(corner1 + f32(i) * edges[i], edges[i], box)) {
            return true;
        }
    }

    // if ()

    // Check if AABB diagonal intersects the parallelogram
    if (ray_parallelogram_intersection(box.min, box.max - box.min, p)) {
        return true;
    }

    return false;
}

fn point_in_aabb(point: vec3<f32>, box: AABB) -> bool {
    return all(point >= box.min) && all(point <= box.max);
}

fn edge_aabb_intersection(start: vec3<f32>, dir: vec3<f32>, box: AABB) -> bool {
    let t1 = (box.min - start) / dir;
    let t2 = (box.max - start) / dir;
    
    let tmin = min(t1, t2);
    let tmax = max(t1, t2);
    
    let real_tmin = max(max(tmin.x, tmin.y), tmin.z);
    let real_tmax = min(min(tmax.x, tmax.y), tmax.z);
    
    return real_tmax >= real_tmin && real_tmax >= 0.0 && real_tmin <= 1.0;
}

fn ray_parallelogram_intersection(origin: vec3<f32>, dir: vec3<f32>, p: Parallelogram) -> bool {
    let edge1 = p.point2 - p.point1;
    let edge2 = p.dir;
    let h = cross(dir, edge2);
    let a = dot(edge1, h);

    if (abs(a) < 0.00001) {
        return false;
    }

    let f = 1.0 / a;
    let s = origin - p.point1;
    let u = f * dot(s, h);

    if (u < 0.0 || u > 1.0) {
        return false;
    }

    let q = cross(s, edge1);
    let v = f * dot(dir, q);

    if (v < 0.0 || u + v > 1.0) {
        return false;
    }

    let t = f * dot(edge2, q);
    return t > 0.0 && t < 1.0;
}