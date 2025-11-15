use super::GPUPrintLineOrganizer;
use std::{borrow::Cow, collections::*, default, future::Future, io::Write, num};

use util::*;
use wgpu::*;


#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Pass2Uniforms {
    num_lines: u32,
    graph_start_index: u32,
    line_start_index: u32,
    block_num_lines: u32,
}

impl GPUPrintLineOrganizer {
    
    pub fn run_second_pass(&mut self, 
        total_num_children: u32, 
        num_lines_for_this_pass: u32,
        num_children_for_this_pass: u32,
        start_child: u32,
        start_line: u32
    ) {
        let num_x_workgroups = num_lines_for_this_pass / 32 + 1;
        let (device, queue) = self.get_device_and_queue();

        let (toolhead_bind_group_layout, toolhead_bind_group) = Self::get_toolhead_bind_group(&device);
        let shader_source: String =  include_str!("pass2.wgsl").replace("//[[REPLACE_WITH_COMMON_LIB]]", include_str!("common.wgsl"));

        let cs_module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Second pass sorting shader"),
            source: ShaderSource::Wgsl(Cow::Borrowed(&shader_source)),
        });

        let uniforms = Pass2Uniforms { 
            num_lines: self.num_lines as u32, 
            block_num_lines: num_lines_for_this_pass,
            line_start_index: start_line,     
            graph_start_index: start_child, 
        };
        // Input buffers
        let uniforms_buffer = device.create_buffer_init(&BufferInitDescriptor {
            contents: bytemuck::cast_slice(&[uniforms]),
            label: Some("Uniforms buffer"),
            usage: BufferUsages::UNIFORM
        });

        let start_index_buffer = device.create_buffer_init(&BufferInitDescriptor {
            contents: bytemuck::cast_slice(&self.start_indexes),
            label: Some("Start index buffer"),
            usage: BufferUsages::STORAGE 
        });

        let lines_buffer = device.create_buffer_init(&BufferInitDescriptor {
            contents: bytemuck::cast_slice(&self.lines_f32),
            label: Some("Lines buffer"),
            usage: BufferUsages::STORAGE
        });

        let num_children_buffer = device.create_buffer_init(&BufferInitDescriptor {
            contents: bytemuck::cast_slice(&self.num_children_per_child),
            label: Some("Num children buffer"),
            usage: BufferUsages::STORAGE
        });

        // For usage only in shader
        let num_children_assigned_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Num children assigned buffer"),
            mapped_at_creation: false,
            size: (self.num_lines * std::mem::size_of::<u32>()) as u64,
            usage: BufferUsages::STORAGE,
        });

        // Output buffers
        let graph_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Graph buffer"),
            mapped_at_creation: false,
            size: (num_children_for_this_pass as usize * std::mem::size_of::<u32>()) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
        });

        // Staging buffers
        let graph_staging_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Graph staging buffer"),
            mapped_at_creation: false,
            size: (num_children_for_this_pass as usize * std::mem::size_of::<u32>()) as u64,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Second pass sorting bind group layout"),
            entries: &[
                // Uniforms
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform ,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // Lines
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // Num children
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // Start indexes
                BindGroupLayoutEntry {
                    binding: 3,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // Num children assigned
                BindGroupLayoutEntry {
                    binding: 4,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // Graph
                BindGroupLayoutEntry {
                    binding: 5,
                    visibility: ShaderStages::COMPUTE,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ]
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Second pass sorting pipeline layout"),
            bind_group_layouts: &[
                &bind_group_layout,
                &toolhead_bind_group_layout
            ],
            push_constant_ranges: &[],
        });

        let compute_pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
            entry_point: "main",
            label: Some("Second pass sorting pipeline"),
            layout: Some(&pipeline_layout),
            module: &cs_module,
            compilation_options: Default::default(),
            cache: None
        });

        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("Second pass sorting encoder"),
        });

        let temp_binding = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Second pass sorting bind group"),
            layout: &bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: uniforms_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: lines_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: num_children_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: start_index_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 4,
                    resource: num_children_assigned_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 5,
                    resource: graph_buffer.as_entire_binding(),
                },
            ],
        });

        {
            let mut compute_pass = encoder.begin_compute_pass(&ComputePassDescriptor {
                label: Some("Second pass sorting pass"),
                ..Default::default()
            });

            compute_pass.set_pipeline(&compute_pipeline);

            compute_pass.set_bind_group(0, &temp_binding, &[]);
            compute_pass.set_bind_group(1, &toolhead_bind_group, &[]);

            let workgroup_size = 32;
            let num_workgroups_x = num_lines_for_this_pass / workgroup_size + 1;
            let num_workgroups_y = self.num_lines as u32 / workgroup_size + 1;

            compute_pass.dispatch_workgroups(num_workgroups_x, num_workgroups_y,1);
            println!("Dispatching workgroups: {} {}", num_workgroups_x, num_workgroups_y);
        }

        encoder.copy_buffer_to_buffer(&graph_buffer, 0, &graph_staging_buffer, 0, graph_buffer.size());
        // encoder.copy_buffer_to_buffer(&in_degree_buffer, 0, &in_degree_staging_buffer, 0, in_degree_buffer.size());

        let si = queue.submit(Some(encoder.finish()));

        let graph_staging_slice = graph_staging_buffer.slice(..);
        // let in_degree_staging_slice = in_degree_staging_buffer.slice(..);

        let (s1, r1) = flume::bounded(1);
        // let (s2, r2) = flume::bounded(1);
        graph_staging_slice.map_async(MapMode::Read,  move |data| s1.send(data).unwrap());
        // in_degree_staging_slice.map_async(MapMode::Read,  move |data| s2.send(data).unwrap());

        // std::thread::sleep(std::time::Duration::from_secs(5));

        device.poll(wgpu::Maintain::WaitForSubmissionIndex(si));

        if let Ok(Ok(_)) = r1.recv() {
            let graph_data = graph_staging_slice.get_mapped_range();
            let graph_result: Vec<u32> = bytemuck::cast_slice(&graph_data).to_vec();
            // println!("{:?}", graph_result[graph_result.len() - 10..].to_vec());
            // We have to append the graph results, and add the in degree results
            // if(graph_result.iter().all(|&x| x == 0)) {
            //     println!("All zeros");
            // }
            self.graph.extend(graph_result);


            // self.in_degree = in_degree_result;
            drop(graph_data);
            graph_staging_buffer.unmap();
        } else {
            println!("Error mapping buffer");
        }

        // if let Ok(Ok(_)) = r2.recv() {
        //     let in_degree_data = in_degree_staging_slice.get_mapped_range();
        //     let in_degree_result: Vec<u32> = bytemuck::cast_slice(&in_degree_data).to_vec();
        //     // We have to append the graph results, and add the in degree results
        //     for i in 0..in_degree_result.len() {
        //         self.in_degree[i] += in_degree_result[i]; 
        //     }
        //     // self.in_degree = in_degree_result;
        //     drop(in_degree_data);
        //     in_degree_staging_buffer.unmap();
        // } else {
        //     println!("Error mapping buffer");
        // }
    }
}