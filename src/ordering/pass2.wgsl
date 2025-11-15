struct Uniforms {
    // Total number of lines in the whole program
    num_lines: u32,
    
    // The inital graph index of this pass
    graph_start_index: u32,

    // Which line we are starting on for this pass
    line_start_index: u32,

    block_num_lines: u32,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;
@group(0) @binding(1)
var<storage, read_write> lines: array<f32>;
@group(0) @binding(2)
var<storage, read_write> num_children: array<u32>;
@group(0) @binding(3)
var<storage, read_write> start_idxs: array<u32>;
@group(0) @binding(4)
var<storage, read_write> num_children_assigned: array<atomic<u32>>;
@group(0) @binding(5)
var<storage, read_write> graph: array<atomic<u32>>;

//[[REPLACE_WITH_COMMON_LIB]]

@compute
@workgroup_size(32, 32, 1)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {


    let x_id = global_id.x + uniforms.line_start_index;
    let y_id = global_id.y;
    // if(x_id >= uniforms.num_lines) {
    //     return;
    // }
    if(x_id >= uniforms.num_lines || y_id >= uniforms.num_lines || global_id.x >= uniforms.block_num_lines) {
        return;
    }

    // if(atomicLoad(&num_children_assigned[x_id]) >= num_children[x_id]) {
    //     return;
    // }

    // atomicStore(&graph[3], 3u);
    
    if(is_child_of(x_id, y_id)) {
        // atomicStore(&graph[start_idxs[x_id] - uniforms.graph_start_index], 12u);

        // atomicStore(&graph[0], 12u);
        // Surley this wont have any issues
        // let start = start_idxs[x_id];
        // let end = start + num_children[x_id];

        // var left = start;
        // var right = end;
        // while(left < right) {
        //     let mid = left + (right - left) / 2u;
        //     let value = atomicLoad(&graph[mid]);
        
        //     if (value == 0u) {
        //         // Found a potential slot, try to insert
        //         if (atomicCompareExchangeWeak(&graph[mid], 0u, y_id + 1u).exchanged) {
        //             break;
        //         }
        //         // If insertion failed, continue searching in the right half
        //         left = mid + 1u;
        //     } else {
        //         // Slot is occupied, search in the left half
        //         right = mid;
        //     }
        // }

        // for(var i = start_idxs[x_id]; i < start_idxs[x_id] + num_children[x_id]; i++) {
            
        //     let next_child_store_idx = i - uniforms.graph_start_index;
        //     if(atomicCompareExchangeWeak(&graph[next_child_store_idx], 0u, y_id + 1u).exchanged) {
        //         // atomicAdd(&in_degree[y_id], 1u);
        //         break;
        //     }
        // }

        var trying_idx = atomicLoad(&num_children_assigned[x_id]);
        while(trying_idx < num_children[x_id]) {
            if(atomicCompareExchangeWeak(&graph[start_idxs[x_id] + trying_idx - uniforms.graph_start_index], 0u, y_id + 1u).exchanged) {
                atomicAdd(&num_children_assigned[x_id], 1u);
                break;
            }
            trying_idx++;
        }
        // let next_child_store_idx = start_idxs[x_id] + atomicLoad(&num_children_assigned[x_id]) - uniforms.graph_start_index;
        // atomicAdd(&num_children_assigned[x_id], 1u);

        // atomicStore(&graph[next_child_store_idx], y_id);
        // atomicAdd(&in_degree[y_id], 1u);

    }
}