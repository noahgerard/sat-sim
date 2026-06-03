# Notes on 3D Graphics

## What is a mesh?

A mesh is a collection of points, edges and faces in 3D space.

## What is a texture?

A texture is an image that is applied to a mesh.

## What is a material?

Collection of textures, parameters and lighting rules that determine how a
surface appears

Object
├─ Mesh
├─ Material
│ ├─ Texture(s)
│ ├─ Colors
│ ├─ Roughness
│ ├─ Metalness
│ └─ Lighting rules
└─ Transform

## What is a transform?

Where the object is in the world, typically described by position, rotation and scale.
