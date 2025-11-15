use std::{borrow::Cow, collections::*, default, future::Future, io::Write, num};

use util::*;
use wgpu::*;

use crate::geometry::*;

// use super::test_gantry::{GANTRY_INDICES, GANTRY_VERTS};

const GANTRY_INDICES: &[u32] = [0, 1, 2].as_slice();
const GANTRY_VERTS: &[f64] = [1., 2., 3.].as_slice();
const GANTRY_AABBS: &[f32] = [
    -0.5, -0.5, 0.1,   0.5, 0.5, 3.,
    -5., -5., 3.,  5., 5., 10.,
    -400., -400., 10.  ,  400., 400., 15.,
].as_slice();


mod pass_1;
mod pass_2;
// use pass_1::*;

pub struct GPUPrintLineOrganizer {
    pub lines: Vec<Line>,
    pub lines_f32: Vec<f32>,
    pub num_lines: usize,

    // This contains all the children for each line in accordance with the indicies stored
    // in the cummulative_num_children vec which comes from the num_children vec
    pub graph: Vec<u32>,
    pub in_degree: Vec<u32>,

    num_children_per_child: Vec<u32>,
    start_indexes: Vec<u32>,

    num_workgroups_needed: u32,

    lines_buffer: Option<Buffer>,
}

impl GPUPrintLineOrganizer {

    pub fn new(lines: Vec<Line>) -> GPUPrintLineOrganizer  {
        let num_lines = lines.len();

        let workgroup_size = 32;
        let num_workgroups_needed = num_lines as u32 / workgroup_size + 1;

        let mut lines_f32 = Vec::<f32>::with_capacity(num_lines * 6);
        for line in lines.iter() {
            lines_f32.push(line.start.x as f32);
            lines_f32.push(line.start.y as f32);
            lines_f32.push(line.start.z as f32);
            lines_f32.push(line.end.x as f32);
            lines_f32.push(line.end.y as f32);
            lines_f32.push(line.end.z as f32);
        }


        GPUPrintLineOrganizer {
            lines,
            num_lines,
            graph: Vec::with_capacity(num_lines * 100),
            lines_f32: lines_f32, //bytemuck::cast_slice(&lines_f32[..]).to_vec(),//lines_f32,
            in_degree: Vec::new(),
            num_children_per_child: Vec::new(),
            start_indexes: Vec::new(),
            num_workgroups_needed,
            lines_buffer: None,
        }
    }

    pub fn sort(&mut self) -> Vec<Line> {
        self.run_gpu_passes();
        return self.order_to_lines(&self.run_khans_alg());
    }

    fn order_to_lines(&self, order: &Vec<usize>) -> Vec<Line> {
        let mut sorted_lines = Vec::with_capacity(self.num_lines);
        // let mut iter = order.iter();

        let mut current_point = ORIGIN;
        for i in order.iter() {
            let line = self.lines[*i];
            if line.start.dist_sq(&current_point) < line.end.dist_sq(&current_point) {
                sorted_lines.push(line);
                current_point = line.end;
            } else {
                sorted_lines.push(line.reverse());
                current_point = line.start;
            }

            // sorted_lines.push(self.lines[*i]);
        }
        sorted_lines
    }
    // pub fn new(lines: Vec<Line>) -> Self {


    // } 

    fn run_gpu_passes(&mut self) {
        println!("Running 1st GPU pass");
        self.run_first_pass();


        println!("Finished 1st GPU pass");

        let mut total_num_children = 0;
        let mut cumulative_num_children_prev = Vec::with_capacity(self.num_lines);

        // To make sure we don't have to make too big of a buffer, we split graph creation into multiple passes
    
        let max_children_per_block = 500_000_000 / std::mem::size_of::<u32>() as u32; // 500 MB
        let mut current_used_space = 0;
        let mut current_num_lines = 0;

        let mut block_info = Vec::new();

        let mut start_line_index_for_this_block = 0;
        let mut start_graph_index_for_this_block = 0;
        for (i, num_children) in self.num_children_per_child.iter().enumerate() {

            cumulative_num_children_prev.push(total_num_children);
            total_num_children += num_children;

            if current_used_space + num_children > max_children_per_block {
                block_info.push(Pass2BlockInfo {
                    block_num_lines: current_num_lines,
                    first_line_idx: start_line_index_for_this_block,
                    block_num_children: current_used_space,
                    first_child_idx: start_graph_index_for_this_block,
                });
                start_graph_index_for_this_block = total_num_children - num_children;
                // start_idxs_num_nodes_and_child_buffer_sizes.push((start_index_for_this_block, current_num_lines, current_used_space));
                start_line_index_for_this_block = i as u32;
                current_used_space = *num_children;
                current_num_lines = 1;
            } else {
                current_used_space += num_children;
                current_num_lines += 1;
            }
        }

        block_info.push(Pass2BlockInfo {
            block_num_lines: current_num_lines,
            first_line_idx: start_line_index_for_this_block,
            block_num_children: current_used_space,
            first_child_idx: start_graph_index_for_this_block,
        });
        println!("{} children", total_num_children);

        self.start_indexes = cumulative_num_children_prev;
        std::fs::File::create("num_children.bin")
            .unwrap()
            .write_all(bytemuck::cast_slice(&self.num_children_per_child))
            .unwrap();

            std::fs::File::create("in_degree.bin")
            .unwrap()
            .write_all(bytemuck::cast_slice(&self.in_degree))
            .unwrap();
        println!("Wrote file");

        println!("Running 2nd GPU pass {} times: {:?}",block_info.len(), block_info);
        let mut current_line = 0;
        for i in 0..block_info.len() {
            self.run_second_pass(
                total_num_children, 
                block_info[i].block_num_lines,
                block_info[i].block_num_children,
                block_info[i].first_child_idx,
                block_info[i].first_line_idx as u32
             );
             current_line += block_info[i].block_num_lines as usize;

        }
        println!("Finished 2nd GPU pass");
        
        // std::fs::File::create("graph.bin")
        //     .unwrap()
        //     .write_all(bytemuck::cast_slice(&self.graph))
        //     .unwrap();
        println!("Finished GPU work, have a graph of length: {}", self.graph.len());
    }


    fn run_khans_alg(&self) -> Vec<usize> {
        let mut queue = VecDeque::with_capacity(self.num_lines);
        let mut in_degree = self.in_degree.clone();


        // Load all nodes with indegree 0 to the queue
        for i in 0..self.num_lines {
            if in_degree[i] == 0 {
                queue.push_back(i);
            }
        }

        let (device, gpu_queue) = self.get_device_and_queue();

        // let third_pass_info = Self::get_third_pass_info(&device);

        // println!("{:?} {}", self.lines[29984], self.lines_f32[29984 * 6 + 5]);
        // println!("{}", in_degree[29984]);
        println!("{} 0 degree nodes", queue.len());
        let mut order = Vec::with_capacity(self.num_lines);

        let mut lines_added_this_pass =HashSet::new();

        println!();
        print!("0 / {}", self.num_lines);

        let mut last_point_added = vec3(0.,0.,0.);

        while let Some(node_idx) = queue.pop_front() {
            order.push(node_idx);

            // // We need to remeber, these children indicies are one higher than what they refer to
            // // to make shader stuff easier
            // let children = self.run_third_pass(
            //     &device,
            //      &gpu_queue, 
            //      &self.lines_buffer.as_ref().unwrap(), 
            //      node_idx as u32, 
            //      self.num_children_per_child[node_idx], 
            //      &third_pass_info);
            // // println!("Children for node: {:?}", children);
            // for child in children {
            //     in_degree[child as usize - 1] -= 1;
            //     if in_degree[child as usize - 1] == 0 {
            //         queue.push_back(child as usize - 1);
            //     }
            // }
            // print!("\r{}/{}", order.len(), self.num_lines);

            let edge_start_idx = self.start_indexes[node_idx as usize] as usize;
            let num_edges = self.num_children_per_child[node_idx as usize] as usize;

            for i in edge_start_idx..edge_start_idx + num_edges {
                let outgoing_edge = self.graph[i as usize] - 1;
                if(in_degree[outgoing_edge as usize] == 0) {
                    println!("Error, in degree is 0 for node {} (coming from {} - {:?})", outgoing_edge, node_idx, self.lines[node_idx as usize]);
                    lines_added_this_pass.insert(outgoing_edge as usize);

                    continue;
                }
                in_degree[outgoing_edge as usize] -= 1;
                if in_degree[outgoing_edge as usize] <= 0 {
                    lines_added_this_pass.insert(outgoing_edge as usize);
                    // queue.push_back(outgoing_edge as usize);
                }
            }

            // Take all the lines added this pass, sort them by nearest neighbor, then add them to the queue
            if(lines_added_this_pass.len() > 0) {
                let mut current_line = lines_added_this_pass.iter().next().unwrap();

                while(!lines_added_this_pass.is_empty()) {
                    let (nearest_neighbor, new_last_point) = self.find_and_remove_nearest_neighbor(&mut lines_added_this_pass, last_point_added);
                    queue.push_back(nearest_neighbor);
                    last_point_added = new_last_point;
                }   
            } 


            // if(order) {
                print!("\r{}/{}", order.len(), self.num_lines);
            // }
        }

        println!();

        order
    }

    fn find_and_remove_nearest_neighbor(&self, lines_added_this_pass: &mut HashSet<usize>, last_point_added: Vec3) -> (usize, Vec3) {
        let mut nearest_neighbor = None;
        let mut nearest_distance = std::f64::MAX;
        let mut new_last_point = None;

        for line_idx in lines_added_this_pass.iter() {
            let line_idx = *line_idx;
            let start_len = (self.lines[line_idx].start - last_point_added).length_squared();
            let end_len = (self.lines[line_idx].end - last_point_added).length_squared();

            // let distance = (line.start - last_point_added).length_squared().min((line.end - last_point_added).length_squared());
            if start_len < nearest_distance {
                nearest_distance = start_len;
                nearest_neighbor = Some(line_idx);
                new_last_point = Some(self.lines[line_idx].end);
            } 
            if end_len < nearest_distance {
                nearest_distance = end_len;
                nearest_neighbor = Some(line_idx);
                new_last_point = Some(self.lines[line_idx].start);
            }
        }

        let nearest_neighbor = nearest_neighbor.unwrap();
        lines_added_this_pass.remove(&nearest_neighbor);
        (nearest_neighbor, new_last_point.unwrap() )
    }

    // Ima try running this on the CPU we will see how things go
    fn is_child(&self, a: usize, b: usize) -> bool{
        return self.lines[b].start.z > self.lines[a].start.z;
    }


    fn get_device_and_queue(&self) -> (Device, Queue) {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: None,
            ..Default::default()
        }))
        .unwrap();

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                required_limits: adapter.limits(),
                label: None,
                ..Default::default()
            },
            None,
        ))
        .unwrap();

        // self.cached_device = Some(device);
        // self.cached_queue = Some(queue);

        (device, queue)
    }

    pub fn get_toolhead_bind_group(device: &Device) -> (BindGroupLayout, BindGroup) {
        // let points_buffer = device.create_buffer_init(&BufferInitDescriptor {
        //     contents: bytemuck::cast_slice(GANTRY_VERTS),
        //     label: Some("Gantry points buffer"),
        //     usage: BufferUsages::STORAGE
        // });

        // let indicies_buffer = device.create_buffer_init(&BufferInitDescriptor {
        //     contents: bytemuck::cast_slice(GANTRY_INDICES),
        //     label: Some("Gantry indicies buffer"),
        //     usage: BufferUsages::STORAGE
        // });

        let aabb_buffer = device.create_buffer_init(&BufferInitDescriptor {
            contents: bytemuck::cast_slice(GANTRY_AABBS),
            label: Some("AABB buffer"),
            usage: BufferUsages::STORAGE
        });

        // println!("Points buffer size {}, Indicies buffer size {}", points_buffer.size(), indicies_buffer.size());

        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Toolhead bind group layout"),
            entries: &[
                // Points
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Toolhead bind group"),
            layout: &layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: aabb_buffer.as_entire_binding()
            }],
        });

        (layout, bind_group)
    }

}


#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Pass1Uniforms {
    start_x: u32,
    start_y: u32,
    num_lines: u32,
}


struct Pass1Results {
    pub device: Device,
    pub queue: Queue,
    pub lines: Buffer,
    pub num_children: Buffer,
}


#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Pass3Uniforms {
    num_lines:u32,
    num_children: u32,
    target_node: u32,
}

#[derive(Debug, Clone, Copy)]
struct Pass2BlockInfo {
    block_num_lines: u32,
    first_line_idx: u32,
    block_num_children: u32,
    first_child_idx: u32
}

// unsafe impl bytemuck::Pod for [u32; 180] {}