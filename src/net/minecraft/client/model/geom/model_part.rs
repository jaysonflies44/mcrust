//! Partial port of `net/minecraft/client/model/geom/ModelPart`
//! (with nested Cube/Polygon/Vertex) — G7, TESTED_PARTIAL
//! (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31. Cube UV layout,
//! polygon vertex order/remap, mirror handling and
//! translateAndRotate (translate x/16, rotationZYX,
//! scale) are transcribed. Rendering emits platform
//! DynamicQuads with OG entity diffuse lighting folded
//! into vertex colour; light coords pass through.

use super::builders::cube_definition::CubeDefinition;
use super::part_pose::PartPose;
use crate::net::minecraft::core::direction::Direction;
use crate::platform::render_math::{entity_diffuse, DynamicQuad, DynamicVertex, Mat4, PoseStack};

pub const DEFAULT_SCALE: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub u: f32,
    pub v: f32,
}

impl Vertex {
    pub const SCALE_FACTOR: f32 = 16.0;
    pub fn new(x: f32, y: f32, z: f32, u: f32, v: f32) -> Self {
        Self { x, y, z, u, v }
    }
    pub fn remap(&self, u: f32, v: f32) -> Self {
        Self { u, v, ..*self }
    }
    pub fn world_x(&self) -> f32 {
        self.x / 16.0
    }
    pub fn world_y(&self) -> f32 {
        self.y / 16.0
    }
    pub fn world_z(&self) -> f32 {
        self.z / 16.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Polygon {
    pub vertices: [Vertex; 4],
    pub normal: [f32; 3],
}

impl Polygon {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        mut vertices: [Vertex; 4],
        u0: f32,
        v0: f32,
        u1: f32,
        v1: f32,
        x_tex_size: f32,
        y_tex_size: f32,
        mirror: bool,
        facing: Direction,
    ) -> Self {
        let normal_dir = if mirror && matches!(facing, Direction::West | Direction::East) {
            facing.get_opposite()
        } else {
            facing
        };
        vertices[0] = vertices[0].remap(u1 / x_tex_size, v0 / y_tex_size);
        vertices[1] = vertices[1].remap(u0 / x_tex_size, v0 / y_tex_size);
        vertices[2] = vertices[2].remap(u0 / x_tex_size, v1 / y_tex_size);
        vertices[3] = vertices[3].remap(u1 / x_tex_size, v1 / y_tex_size);
        if mirror {
            vertices.reverse();
        }
        Self {
            vertices,
            normal: [
                normal_dir.get_step_x() as f32,
                normal_dir.get_step_y() as f32,
                normal_dir.get_step_z() as f32,
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cube {
    pub polygons: Vec<Polygon>,
    pub min_x: f32,
    pub min_y: f32,
    pub min_z: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub max_z: f32,
}

impl Cube {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        x_tex_offs: i32,
        y_tex_offs: i32,
        mut min_x: f32,
        mut min_y: f32,
        mut min_z: f32,
        width: f32,
        height: f32,
        depth: f32,
        grow_x: f32,
        grow_y: f32,
        grow_z: f32,
        mirror: bool,
        x_tex_size: f32,
        y_tex_size: f32,
    ) -> Self {
        let (orig_min_x, orig_min_y, orig_min_z) = (min_x, min_y, min_z);
        let mut max_x = min_x + width;
        let mut max_y = min_y + height;
        let mut max_z = min_z + depth;
        min_x -= grow_x;
        min_y -= grow_y;
        min_z -= grow_z;
        max_x += grow_x;
        max_y += grow_y;
        max_z += grow_z;
        if mirror {
            std::mem::swap(&mut max_x, &mut min_x);
        }
        let t0 = Vertex::new(min_x, min_y, min_z, 0.0, 0.0);
        let t1 = Vertex::new(max_x, min_y, min_z, 0.0, 8.0);
        let t2 = Vertex::new(max_x, max_y, min_z, 8.0, 8.0);
        let t3 = Vertex::new(min_x, max_y, min_z, 8.0, 0.0);
        let l0 = Vertex::new(min_x, min_y, max_z, 0.0, 0.0);
        let l1 = Vertex::new(max_x, min_y, max_z, 0.0, 8.0);
        let l2 = Vertex::new(max_x, max_y, max_z, 8.0, 8.0);
        let l3 = Vertex::new(min_x, max_y, max_z, 8.0, 0.0);
        let u0 = x_tex_offs as f32;
        let u1 = u0 + depth;
        let u2 = u1 + width;
        let u22 = u2 + width;
        let u3 = u2 + depth;
        let u4 = u3 + width;
        let v0 = y_tex_offs as f32;
        let v1 = v0 + depth;
        let v2 = v1 + height;
        let polygons = vec![
            Polygon::new(
                [l1, l0, t0, t1],
                u1,
                v0,
                u2,
                v1,
                x_tex_size,
                y_tex_size,
                mirror,
                Direction::Down,
            ),
            Polygon::new(
                [t2, t3, l3, l2],
                u2,
                v1,
                u22,
                v0,
                x_tex_size,
                y_tex_size,
                mirror,
                Direction::Up,
            ),
            Polygon::new(
                [t0, l0, l3, t3],
                u0,
                v1,
                u1,
                v2,
                x_tex_size,
                y_tex_size,
                mirror,
                Direction::West,
            ),
            Polygon::new(
                [t1, t0, t3, t2],
                u1,
                v1,
                u2,
                v2,
                x_tex_size,
                y_tex_size,
                mirror,
                Direction::North,
            ),
            Polygon::new(
                [l1, t1, t2, l2],
                u2,
                v1,
                u3,
                v2,
                x_tex_size,
                y_tex_size,
                mirror,
                Direction::East,
            ),
            Polygon::new(
                [l0, l1, l2, l3],
                u3,
                v1,
                u4,
                v2,
                x_tex_size,
                y_tex_size,
                mirror,
                Direction::South,
            ),
        ];
        Self {
            polygons,
            min_x: orig_min_x,
            min_y: orig_min_y,
            min_z: orig_min_z,
            max_x: orig_min_x + width,
            max_y: orig_min_y + height,
            max_z: orig_min_z + depth,
        }
    }

    pub fn from_definition(def: &CubeDefinition, x_tex_size: f32, y_tex_size: f32) -> Self {
        Self::new(
            def.tex_offs.0,
            def.tex_offs.1,
            def.origin[0],
            def.origin[1],
            def.origin[2],
            def.dimensions[0],
            def.dimensions[1],
            def.dimensions[2],
            def.grow.grow_x,
            def.grow.grow_y,
            def.grow.grow_z,
            def.mirror,
            x_tex_size,
            y_tex_size,
        )
    }
}

#[derive(Clone, Debug)]
pub struct ModelPart {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub x_rot: f32,
    pub y_rot: f32,
    pub z_rot: f32,
    pub x_scale: f32,
    pub y_scale: f32,
    pub z_scale: f32,
    pub visible: bool,
    pub skip_draw: bool,
    pub cubes: Vec<Cube>,
    pub children: Vec<(String, ModelPart)>,
    initial_pose: PartPose,
}

impl ModelPart {
    pub fn new(cubes: Vec<Cube>, children: Vec<(String, ModelPart)>) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            x_rot: 0.0,
            y_rot: 0.0,
            z_rot: 0.0,
            x_scale: DEFAULT_SCALE,
            y_scale: DEFAULT_SCALE,
            z_scale: DEFAULT_SCALE,
            visible: true,
            skip_draw: false,
            cubes,
            children,
            initial_pose: PartPose::ZERO,
        }
    }

    pub fn store_pose(&self) -> PartPose {
        PartPose::offset_and_rotation(self.x, self.y, self.z, self.x_rot, self.y_rot, self.z_rot)
    }
    pub fn get_initial_pose(&self) -> PartPose {
        self.initial_pose
    }
    pub fn set_initial_pose(&mut self, pose: PartPose) {
        self.initial_pose = pose;
    }
    pub fn reset_pose(&mut self) {
        let pose = self.initial_pose;
        self.load_pose(pose);
    }
    pub fn load_pose(&mut self, pose: PartPose) {
        self.x = pose.x;
        self.y = pose.y;
        self.z = pose.z;
        self.x_rot = pose.x_rot;
        self.y_rot = pose.y_rot;
        self.z_rot = pose.z_rot;
        self.x_scale = pose.x_scale;
        self.y_scale = pose.y_scale;
        self.z_scale = pose.z_scale;
    }
    pub fn has_child(&self, name: &str) -> bool {
        self.children.iter().any(|(n, _)| n == name)
    }
    pub fn get_child(&self, name: &str) -> &ModelPart {
        self.children
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, p)| p)
            .unwrap_or_else(|| panic!("Can't find part {name}"))
    }
    pub fn get_child_mut(&mut self, name: &str) -> &mut ModelPart {
        self.children
            .iter_mut()
            .find(|(n, _)| n == name)
            .map(|(_, p)| p)
            .unwrap_or_else(|| panic!("Can't find part {name}"))
    }
    pub fn set_pos(&mut self, x: f32, y: f32, z: f32) {
        self.x = x;
        self.y = y;
        self.z = z;
    }
    pub fn set_rotation(&mut self, x_rot: f32, y_rot: f32, z_rot: f32) {
        self.x_rot = x_rot;
        self.y_rot = y_rot;
        self.z_rot = z_rot;
    }
    pub fn is_empty(&self) -> bool {
        self.cubes.is_empty()
    }

    /// OG translateAndRotate: translate(x/16,y/16,z/16),
    /// rotationZYX(zRot,yRot,xRot), scale.
    pub fn translate_and_rotate(&self, pose_stack: &mut PoseStack) {
        pose_stack.translate(self.x / 16.0, self.y / 16.0, self.z / 16.0);
        if self.x_rot != 0.0 || self.y_rot != 0.0 || self.z_rot != 0.0 {
            let rotation = Mat4::rotate_z_deg(self.z_rot.to_degrees())
                .mul(Mat4::rotate_y_deg(self.y_rot.to_degrees()))
                .mul(Mat4::rotate_x_deg(self.x_rot.to_degrees()));
            pose_stack.mul_pose(rotation);
        }
        if self.x_scale != 1.0 || self.y_scale != 1.0 || self.z_scale != 1.0 {
            pose_stack.scale(self.x_scale, self.y_scale, self.z_scale);
        }
    }

    /// Emit this part and children as dynamic quads.
    /// `color` multiplies diffuse; alpha cutoff discards
    /// fully transparent skin texels (entity cutout
    /// behaviour for the overlay layer).
    pub fn render_quads(
        &self,
        pose_stack: &mut PoseStack,
        texture: &str,
        light: [f32; 2],
        color: [f32; 4],
        out: &mut Vec<DynamicQuad>,
    ) {
        if !self.visible {
            return;
        }
        if self.cubes.is_empty() && self.children.is_empty() {
            return;
        }
        pose_stack.push_pose();
        self.translate_and_rotate(pose_stack);
        if !self.skip_draw {
            let matrix = pose_stack.last();
            for cube in &self.cubes {
                for polygon in &cube.polygons {
                    let normal = matrix.transform_direction(polygon.normal);
                    let diffuse = entity_diffuse(normal);
                    let mut vertices = [DynamicVertex::new([0.0; 3], [0.0; 2], color, light); 4];
                    for (i, vertex) in polygon.vertices.iter().enumerate() {
                        let pos = matrix.transform_point([
                            vertex.world_x(),
                            vertex.world_y(),
                            vertex.world_z(),
                        ]);
                        vertices[i] = DynamicVertex::new(
                            pos,
                            [vertex.u, vertex.v],
                            [
                                color[0] * diffuse,
                                color[1] * diffuse,
                                color[2] * diffuse,
                                color[3],
                            ],
                            light,
                        );
                    }
                    let mut quad = DynamicQuad::new(texture.to_string(), vertices);
                    quad.blend = true;
                    quad.alpha_cutoff = 0.01;
                    out.push(quad);
                }
            }
        }
        for (_, child) in &self.children {
            child.render_quads(pose_stack, texture, light, color, out);
        }
        pose_stack.pop_pose();
    }
}
