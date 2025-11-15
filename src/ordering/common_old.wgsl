// things we will have in scope:
// uniforms.num_lines (u32)
// lines (vec<f32>)


@group(1) @binding(0)
var<storage, read> gantry_points: array<f32>;

@group(1) @binding(1)
var<storage, read> gantry_indices: array<u32>;

fn get_gantry_point(idx: u32) -> vec3<f32> {
    return vec3<f32>(gantry_points[idx * 3], gantry_points[idx * 3 + 1], gantry_points[idx * 3 + 2]);
}

fn get_gantry_triangle(idx: i32, offset: vec3<f32>) -> triangle {
    return triangle(get_gantry_point(gantry_indices[idx]) + offset, get_gantry_point(gantry_indices[idx + 1]) + offset, get_gantry_point(gantry_indices[idx + 2]) + offset);
}

alias triangle = array<vec3<f32>, 3>;

const min_gantry = vec3<f32>(-77.5, -15, 5);
const max_gantry = vec3<f32>(87.5, 15, 40);

// Returns true if b is a child of a; so
// B must be printed after A, so printing B blocks A ( b is above a )
fn is_child_of(a_idx: u32, b_idx: u32) -> bool {
    
    let a_start = vec3<f32>(lines[a_idx * 6], lines[a_idx * 6 + 1], lines[a_idx * 6 + 2]);
    let a_end = vec3<f32>(lines[a_idx * 6 + 3], lines[a_idx * 6 + 4], lines[a_idx * 6 + 5]);
    let b_start = vec3<f32>(lines[b_idx * 6], lines[b_idx * 6 + 1], lines[b_idx * 6 + 2]);
    let b_end = vec3<f32>(lines[b_idx * 6 + 3], lines[b_idx * 6 + 4], lines[b_idx * 6 + 5]);

    // let min_a = min_gantry + vec3<f32>(min(a_start.x, a_end.x), min(a_start.y, a_end.y), min(a_start.z, a_end.z));
    // let max_a = max_gantry + vec3<f32>(max(a_start.x, a_end.x), max(a_start.y, a_end.y), max(a_start.z, a_end.z));

    // let min_b = vec3<f32>(min(b_start.x, b_end.x), min(b_start.y, b_end.y), min(b_start.z, b_end.z));
    // let max_b = vec3<f32>(max(b_start.x, b_end.x), max(b_start.y, b_end.y), max(b_start.z, b_end.z));

    // // AABB with and b
    // if (min_a.x > max_b.x || max_a.x < min_b.x) {
    //     return false;
    // }
    // if (min_a.y > max_b.y || max_a.y < min_b.y) {
    //     return false;
    // }
    // if (min_a.z > max_b.z || max_a.z < min_b.z) {
    //     return false;
    // }


    // if()
    // if(min_a_z > max_b_z) {
    //     return false;
    // }
    //(b_z > a_z && a_z + 0.5 > b_z);
    // if (a.z > a_start)

    // if(true) {
    //     return b_start.z > a_start.z && a_start.z + 0.5 > b_start.z; 
    // }

    // let a_dir = a_end - a_start;

    let p_3 = b_end - a_end + a_start;
    let p_4 = b_start - a_end + a_start;

    // let plane_min_z = min(min(b_end.z, b_start.z), min(p_3.z, p_4.z));
    // let plane_max_z = max(max(b_end.z, b_start.z), max(p_3.z, p_4.z));

    var num_triangles_above = 0u;
    var result = false;
    // let len = i32(arrayLength(&gantry_indices));

    for(var i = 0; i < i32(arrayLength(&gantry_indices)); i += 3) {
        // if(true) {
        //      result = result || triangle_collides(triangle(b_start, b_end, p_4), get_gantry_triangle(i, a_start));
        //     continue;
        // }
        let vs = get_gantry_triangle(i, a_start); //triangle(get_gantry_point(gantry_indices[i]), get_gantry_point(gantry_indices[i + 1]), get_gantry_point(gantry_indices[i + 2]));
        // triangle_collides(triangle(b_start, b_end, p_4), vs);
        // triangle_collides(triangle(b_end, p_3, p_4), vs);
        // result = result || b_start.z > a_start.z && a_start.z + 0.5 > b_start.z;
        
        result = result || triangle_collides(triangle(b_start, b_end, p_4), vs) || triangle_collides(triangle(b_end, p_3, p_4), vs);
        num_triangles_above = num_triangles_above + u32(triangle_above_point(b_start, vs));

        // if(true) {
        //     continue;
        // }
        // let triangle_min_z = min(min(vs[0].z, vs[1].z), vs[2].z);
        // if(triangle_min_z > plane_max_z) {
        //     continue;
        // }
        // let triangle_max_z = max(max(vs[0].z, vs[1].z), vs[2].z);
        // if(triangle_max_z < plane_min_z) {
        //     continue;
        // }
        // let v1 = (a_start + get_gantry_point(gantry_indices[i]));// vec3<f32>(gantry_points[gantry_indices[i] * 3], gantry_points[gantry_indices[i] * 3 + 1], gantry_points[gantry_indices[i] * 3 + 2]);
        // let v2 = (a_start + get_gantry_point(gantry_indices[i + 1]));//vec3<f32>(gantry_points[gantry_indices[i + 1] * 3], gantry_points[gantry_indices[i + 1] * 3 + 1], gantry_points[gantry_indices[i + 1] * 3 + 2]);
        // let v3 = (a_start + get_gantry_point(gantry_indices[i + 2]));//vec3<f32>(gantry_points[gantry_indices[i + 2] * 3], gantry_points[gantry_indices[i + 2] * 3 + 1], gantry_points[gantry_indices[i + 2] * 3 + 2]);

        // if(triangle_collides(triangle(b_start, b_end, p_4), vs)) {
        //     // return true;
        //     result= true;
        // }   
               
        // if(triangle_collides(triangle(b_end, p_3, p_4), vs)) {
        //     // return true;
        //     result = true;
        // }

        // if(triangle_above_point(b_start, vs)) {
        //     num_triangles_above = num_triangles_above + 1u;
        // }
    }

    // return num_triangles_above > 0u;

    let approximation = (b_start.z > a_start.z);

    // let approximation = 
    //     line_triangle_intersect(b_start, b_end, a_start, a_end, a_end + vec3<f32>(0.0, 0.0, 5.0)) || 
    //     line_triangle_intersect(b_start, b_end, a_start, a_end, a_start + vec3<f32>(0.0, 0.0, 5.0));

    return (b_start.z > a_start.z && a_start.z + 5.0 > b_start.z);//result || num_triangles_above % 2u == 1u || (b_start.z > a_start.z && a_start.z + 0.5 > b_start.z);
    // if(!result){
    //     result= num_triangles_above % 2u == 1u;
    // }



    // let a_z = lines[a_idx * 6 + 2]; // start z value of A
    // let b_z = lines[b_idx * 6 + 2]; // start z value of B
    // return (b_z > a_z && a_z + 0.5 > b_z);
}


fn triangle_above_point(point: vec3<f32>, triangle: array<vec3<f32>, 3>) -> bool {
    // let ray_direction = vec3<f32>(0.0, 0.0, 1.0);

    let edge1 = triangle[1] - triangle[0];
    let edge2 = triangle[2] - triangle[0];

    // let h = cross((0,0,1), edge2);
    let h = vec3<f32>(
        // 0 * edge2.z - 1 * edge2.y,
        // 1 * edge2.x - 0 * edge2.z,
        // 0 * edge2.y - 0 * edge2.x
        -edge2.y,
        edge2.x,
        0.0
    );//cross(vec3<f32>(0.0, 0.0, 1.0), edge2);
    var det = dot(edge1, h);

    var result = det >= 1e-6;
    // if abs(det) < 1e-6 {
    //     return 0u;
    // }

    det = 1.0 / det;
    let inv_det = 1.0 / det;
    let s = point - triangle[0];
    let u = det * dot(s, h);

    result = result && (u >= 0.0 && u <= 1.0);
    // if u < 0.0 || u > 1.0 {
    //     return 0u;
    // }

    let q = cross(s, edge1);
    let v = det * q.z; //dot(ray_direction, q);

    result = result && (v >= 0.0 && u + v <= 1.0);
    // if v < 0.0 || u + v > 1.0 {
    //     return 0u;
    // }

    // let t = det * dot(edge2, q);
    return result && det * dot(edge2, q) > 0.0;//u32(t > 0.0);
}

fn triangle_collides(triangle1: array<vec3<f32>, 3>, triangle2: array<vec3<f32>, 3>) -> bool {

    // Check if any vertex of triangle1 is inside triangle2
    // for (var i = 0u; i < 3u; i = i + 1u) {
    //     if triangle_above_point(triangle1[i], triangle2) {
    //         return true;
    //     }
    // }

    // // Check if any vertex of triangle2 is inside triangle1
    // for (var i = 0u; i < 3u; i = i + 1u) {
    //     if triangle_above_point(triangle2[i], triangle1) {
    //         return true;
    //     }
    // }

    // Check if any edge of triangle1 intersects triangle2
    // Check if any edge of triangle1 intersects triangle2

    return segment_triangle_intersect(triangle1[0], triangle1[1], triangle2) || 
        segment_triangle_intersect(triangle1[1], triangle1[2], triangle2) ||
        segment_triangle_intersect(triangle1[2], triangle1[0], triangle2) ||
        segment_triangle_intersect(triangle2[0], triangle2[1], triangle1) || 
        segment_triangle_intersect(triangle2[1], triangle2[2], triangle1) ||
        segment_triangle_intersect(triangle2[2], triangle2[0], triangle1);

//     if segment_triangle_intersect(triangle1[0], triangle1[1], triangle2) || 
//         segment_triangle_intersect(triangle1[1], triangle1[2], triangle2) ||
//         segment_triangle_intersect(triangle1[2], triangle1[0], triangle2) {
//         return true;
//     }

//     // Check if any edge of triangle2 intersects triangle1
//     if segment_triangle_intersect(triangle2[0], triangle2[1], triangle1) || 
//         segment_triangle_intersect(triangle2[1], triangle2[2], triangle1) ||
//         segment_triangle_intersect(triangle2[2], triangle2[0], triangle1) {
//         return true;
//     }
//     // }

//     return false;
}

fn segment_triangle_intersect(p1: vec3<f32>, p2: vec3<f32>, triangle: array<vec3<f32>, 3>) -> bool {
    let e1 = triangle[1] - triangle[0];
    let e2 = triangle[2] - triangle[0];
    let d = p2 - p1;
    
    let h = cross(d, e2);
    let a = dot(e1, h);

    var result = abs(a) > 1e-6;

    // if abs(a) < 1e-6 {
    //     return false;
    // }
    
    let f = 1.0 / a;
    let s = p1 - triangle[0];
    let u = f * dot(s, h);
    
    result = result && (u >= 0.0 && u <= 1.0);
    // if u < 0.0 || u > 1.0 {
    //     return false;
    // }
    
    let q = cross(s, e1);
    let v = f * dot(d, q);
    
    // if v < 0.0 || u + v > 1.0 {
    //     return false;
    // }
    result = result && (v >= 0.0 && u + v <= 1.0);

    let t = f * dot(e2, q);
    return result && t >= 0.0 && t <= 1.0;
}

fn signed_volume(p1: vec3<f32>, p2: vec3<f32>, p3: vec3<f32>, p4: vec3<f32>) -> f32 {
    return (dot(p4 - p1, cross(p2 - p1, p3 - p1)));
}

fn line_triangle_intersect(line_start: vec3<f32>, line_end: vec3<f32>, p1: vec3<f32>, p2: vec3<f32>, p3: vec3<f32>) -> bool {
    // let v1 = signed_volume(line_start, p1, p2, p3);
    // let v2 = signed_volume(line_end, p1, p2, p3);
    // let v3 = signed_volume(p1, p2, line_start, line_end);
    // let v4 = signed_volume(p3, p1, line_start, line_end);
    // let v5 = signed_volume(p2, p3, line_start, line_end);
    // return v1 * v2 > 0.0 && v3 * v4 >= 0.0 && v3 * v5 >= 0.0;
    let v3 = signed_volume(p1, p2, line_start, line_end);

    return signed_volume(line_start, p1, p2, p3) * signed_volume(line_end, p1, p2, p3) >= 0.0 && 
        v3 * signed_volume(p3, p1, line_start, line_end) >= 0.0 && 
        v3 * signed_volume(p1, p2, line_start, line_end) >= 0.0;
}