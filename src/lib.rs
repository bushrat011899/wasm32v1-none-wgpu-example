#![allow(clippy::arc_with_non_send_sync, reason = "False positive on wasm")]
#![warn(clippy::allow_attributes)]
#![no_std]

extern crate alloc;

#[cfg(std)]
extern crate std;

pub mod framework;
pub mod utils;

pub mod big_compute_buffers;
pub mod boids;
pub mod cube;
pub mod mesh_shader;
pub mod mipmap;
pub mod msaa_line;
pub mod multiple_render_targets;
pub mod multiview;
pub mod ray_aabb_compute;
pub mod ray_cube_compute;
pub mod shadow;
pub mod srgb_blend;
pub mod stencil_triangles;
pub mod water;
