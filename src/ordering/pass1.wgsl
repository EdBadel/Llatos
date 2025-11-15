struct Uniforms {
    start_x: u32,
    start_y: u32,
    num_lines: u32,
}

@group(2) @binding(0)
var<uniform> uniforms: Uniforms;
@group(0) @binding(1)
var<storage, read_write> lines: array<f32>;
@group(0) @binding(2)
var<storage, read_write> num_children: array<atomic<u32>>;
@group(0) @binding(3)
var<storage, read_write> in_degree: array<atomic<u32>>;

//[[REPLACE_WITH_COMMON_LIB]]

@compute
@workgroup_size(32, 32, 1)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let x = global_id.x + uniforms.start_x;
    let y = global_id.y + uniforms.start_y;
    if(x >= uniforms.num_lines || y >= uniforms.num_lines) {
        return;
    }

    if(is_child_of(x, y)) {
        // num_children[x]++;
        // in_degree[y]++;
        atomicAdd(&num_children[x], 1u);
        atomicAdd(&in_degree[y], 1u);
    }
}