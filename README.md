# Llatos Engine

LLATOS - the "LayerLess Additive TOolpath Solver" - transforms 3D models into non-planar toolpaths for 3D printers. The Llatos engine contains the algorithm used to generate gcode files from meshes, which can then be viewed in any gcode viewer.

This package is a command utility that takes in a path to a 3D Model, and will output the corresponding gcode to a given file. It is written in rust, and uses wgpu to speed up much of the computation via GPU usage.  

