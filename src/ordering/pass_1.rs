use super::GPUPrintLineOrganizer;
use std::{borrow::Cow, collections::*, default, future::Future, io::Write, num};

use util::*;
use wgpu::*;

#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Pass1Uniforms {
    start_x: u32,
    start_y: u32,
    num_lines: u32,
}


// struct Pass1Results {
//     pub device: Device,
//     pub queue: Queue,
//     pub lines: Buffer,
//     pub num_children: Buffer,
// }

impl GPUPrintLineOrganizer {
    
    pub fn run_first_pass(&mut self) -> Option<()> {
        let (device, queue) = self.get_device_and_queue();
        let shader_source: String =  include_str!("pass1.wgsl").replace("//[[REPLACE_WITH_COMMON_LIB]]", include_str!("common.wgsl"));

        let (toolhead_bind_group_layout, toolhead_bind_group) = Self::get_toolhead_bind_group(&device);

        let cs_module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("First pass sorting shader"),
            source: ShaderSource::Wgsl(Cow::Borrowed(&shader_source)),
        });


        // Input buffers
        // let uniforms_buffer = device.create_buffer_init(&BufferInitDescriptor {
        //     contents: bytemuck::cast_slice(&[Pass1Uniforms {
        //          num_lines: self.num_lines as u32
        //         }]),
        //     label: Some("Uniforms buffer"),
        //     usage: BufferUsages::UNIFORM
        // });

        let lines_buffer = device.create_buffer_init(&BufferInitDescriptor {
            contents: bytemuck::cast_slice(&self.lines_f32),
            label: Some("Lines buffer"),
            usage: BufferUsages::STORAGE
        });


        // Output buffers
        // Num children from each line
        let num_children_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Num children buffer"),
            mapped_at_creation: false,
            size: (self.num_lines * std::mem::size_of::<u32>()) as u64 ,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
        });

        let in_degree_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("In degree buffer"),
            mapped_at_creation: false,
            size: (self.num_lines * std::mem::size_of::<u32>()) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
        });


        // Staging buffers
        let num_children_staging_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Num children staging buffer"),
            mapped_at_creation: false,
            size: num_children_buffer.size(),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        });

        let in_degree_staging_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("In degree staging buffer"),
            mapped_at_creation: false,
            size: in_degree_buffer.size(),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        });

        println!("In degree size {}, staging {}", in_degree_buffer.size(), in_degree_staging_buffer.size());

        let bind_group_layout = &device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("First pass sorting bind group layout"),
            entries: &[
                // BindGroupLayoutEntry {
                //     binding: 0,
                //     visibility: ShaderStages::COMPUTE,
                //     ty: BindingType::Buffer {
                //         ty: BufferBindingType::Uniform ,
                //         has_dynamic_offset: false,
                //         min_binding_size: None,
                //     },
                //     count: None,
                // },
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
            ],
        });

        let uniform_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("First pass sorting uniform bind group layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::COMPUTE,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("First pass sorting pipeline layout"),
            bind_group_layouts: &[
                bind_group_layout,
                &toolhead_bind_group_layout,
                &uniform_group_layout
            ],
            push_constant_ranges: &[],
        });

        let compute_pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
            entry_point: "main",
            label: Some("First pass sorting pipeline"),
            layout: Some(&pipeline_layout),
            module: &cs_module,
            compilation_options: Default::default(),
            cache: None,
        });

        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("First pass sorting encoder"),
        });

        let temp_binding = device.create_bind_group(&BindGroupDescriptor {
            label: Some("First pass sorting bind group"),
            layout: &compute_pipeline.get_bind_group_layout(0),
            entries: &[
                // BindGroupEntry {
                //     binding: 0,
                //     resource: uniforms_buffer.as_entire_binding(),
                // },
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
                    resource: in_degree_buffer.as_entire_binding(),
                },
            ],
        });

        // MUST BE A MULTIPLE OF 32
        let max_pass_size = 100000;
        
        if(!max_pass_size % 32 == 0) {
            panic!("Max pass size must be a multiple of 32");
        }

        // self.num_lines as u32;
        let num_passes = self.num_lines as u32 / max_pass_size + 1;
        for i in 0..num_passes {
            for j in 0..num_passes {
                let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
                    label: Some("First pass sorting encoder"),
                });

                let uniforms_binding = device.create_bind_group(&BindGroupDescriptor {
                    entries: &[BindGroupEntry {
                        binding: 0,
                        resource: device.create_buffer_init(&BufferInitDescriptor {
                            contents: bytemuck::cast_slice(&[Pass1Uniforms {
                                start_x: i * max_pass_size,
                                start_y: j * max_pass_size,
                                 num_lines: self.num_lines as u32
                                }]),
                            label: Some("Uniforms buffer"),
                            usage: BufferUsages::UNIFORM
                        }).as_entire_binding(),
                    }],
                    layout: &uniform_group_layout,
                    label: Some("First pass sorting uniform bind group"),
                });

                let mut compute_pass = encoder.begin_compute_pass(&ComputePassDescriptor {
                    label: Some("First pass sorting pass"),
                    ..Default::default()
                });
    
                compute_pass.set_pipeline(&compute_pipeline);
    
                compute_pass.set_bind_group(0, &temp_binding, &[]);
                compute_pass.set_bind_group(1, &toolhead_bind_group, &[]);

                compute_pass.set_bind_group(2, &uniforms_binding, &[]);
    
                let workgroup_size = 32 as u32;
                let num_workgroups_x = max_pass_size / workgroup_size;
                let num_workgroups_y = num_workgroups_x;
    
                compute_pass.dispatch_workgroups( num_workgroups_x, num_workgroups_y,1);

                println!("Dispatching workgroups: {} {}", num_workgroups_x, num_workgroups_y);
            
                drop(compute_pass);
                // queue.submit(encoder.);
                encoder.copy_buffer_to_buffer(&num_children_buffer, 0, &num_children_staging_buffer, 0, num_children_buffer.size());
                encoder.copy_buffer_to_buffer(&in_degree_buffer, 0, &in_degree_staging_buffer, 0, in_degree_buffer.size());
                queue.submit(Some(encoder.finish()));
                device.poll(wgpu::Maintain::Wait);

            }
            
        }

        // encoder.copy_buffer_to_buffer(&num_children_buffer, 0, &num_children_staging_buffer, 0, num_children_buffer.size());
        // encoder.copy_buffer_to_buffer(&in_degree_buffer, 0, &in_degree_staging_buffer, 0, in_degree_buffer.size());
        // let sub_idx = queue.submit(Some(encoder.finish()));

        let num_children_staging_slice = num_children_staging_buffer.slice(..);
        let in_degree_staging_slice = in_degree_staging_buffer.slice(..);

        let (s1, r1) = flume::bounded(1);
        let (s2, r2) = flume::bounded(1);
        num_children_staging_slice.map_async(MapMode::Read, move |data| s1.send(data).unwrap());
        in_degree_staging_slice.map_async(MapMode::Read, move |data| s2.send(data).unwrap());

        // device.poll(wgpu::Maintain)
        // (async  {
        //     std::thread::sleep(std::time::Duration::from_secs(10));
        // }).await;

        // std::thread::sleep(std::time::Duration::from_secs(10));
        // std::thread::spawn(|| {
        //     device.poll(wgpu::Maintain::Poll);
        //     device.poll
        // })
        let start = std::time::Instant::now();
        // println!();
        // loop {
        //     std::thread::sleep(std::time::Duration::from_secs(1));
        //     print!("\rTime taken: {:?}", start.elapsed());

        //     if let wgpu::MaintainResult::SubmissionQueueEmpty = device.poll(wgpu::Maintain::Poll) {
        //         break;
        //     }
        // }
        device.poll(wgpu::Maintain::Wait);
        // device.poll(wgpu::Maintain::WaitForSubmissionIndex(sub_idx));
        println!("Time taken: {:?}", start.elapsed());

        if let Ok(Ok(())) = r1.recv() {
            if let Ok(Ok(())) = r2.recv() {
                println!("Got data");
                let num_children_data = num_children_staging_slice.get_mapped_range();
                let num_children_result = bytemuck::cast_slice(&num_children_data).to_vec();

                let in_degree_data = in_degree_staging_slice.get_mapped_range();
                let in_degree_result = bytemuck::cast_slice(&in_degree_data).to_vec();

                self.num_children_per_child = num_children_result;
                // println!("In degree: {:?}", in_degree_result[self.num_lines - 20..].to_vec());
                self.in_degree = in_degree_result;
                drop(num_children_data);
                drop(in_degree_data);
                num_children_staging_buffer.unmap();
                in_degree_staging_buffer.unmap();
                Some(())
            } else {
                None
            }
        } else {
            None
        }
    }
}