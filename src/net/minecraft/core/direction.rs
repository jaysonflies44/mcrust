//! Port of `net/minecraft/core/Direction` (+ nested `Axis`,
//! `AxisDirection`) — C1 Axis, C2 outer enum core, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. Enum
//! constants in OG order with exact (data3d, oppositeIndex, data2d,
//! name, axisDirection, axis, normal):
//! DOWN(0,1,-1,"down",NEGATIVE,Y,(0,-1,0)),
//! UP(1,0,-1,"up",POSITIVE,Y,(0,1,0)),
//! NORTH(2,3,2,"north",NEGATIVE,Z,(0,0,-1)),
//! SOUTH(3,2,0,"south",POSITIVE,Z,(0,0,1)),
//! WEST(4,5,1,"west",NEGATIVE,X,(-1,0,0)),
//! EAST(5,4,3,"east",POSITIVE,X,(1,0,0)).
//! Deferred: codecs, orderedByNearest/getFacingAxis (Entity),
//! rotate/getRotation/step/getUnitVec3(f) (JOML/Vec3), allShuffled,
//! getRandom, axisStepOrder (Vec3), Plane nested class.

use super::vec3i::Vec3i;
use crate::net::minecraft::util::mth;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    pub const VALUES: [Axis; 3] = [Axis::X, Axis::Y, Axis::Z];

    pub fn get_name(self) -> &'static str {
        match self {
            Axis::X => "x",
            Axis::Y => "y",
            Axis::Z => "z",
        }
    }

    pub fn get_serialized_name(self) -> &'static str {
        self.get_name()
    }

    pub fn by_name(name: &str) -> Option<Axis> {
        Self::VALUES.into_iter().find(|a| a.get_name() == name)
    }

    pub fn is_vertical(self) -> bool {
        self == Axis::Y
    }

    pub fn is_horizontal(self) -> bool {
        matches!(self, Axis::X | Axis::Z)
    }

    pub fn ordinal(self) -> usize {
        match self {
            Axis::X => 0,
            Axis::Y => 1,
            Axis::Z => 2,
        }
    }

    /// `Axis.choose(x, y, z)`.
    pub fn choose(self, x: i32, y: i32, z: i32) -> i32 {
        match self {
            Axis::X => x,
            Axis::Y => y,
            Axis::Z => z,
        }
    }

    pub fn get_positive(self) -> Direction {
        Direction::from_axis_and_direction(self, AxisDirection::Positive)
    }

    pub fn get_negative(self) -> Direction {
        Direction::from_axis_and_direction(self, AxisDirection::Negative)
    }

    /// `Axis.test(direction)` predicate.
    pub fn test(self, direction: Direction) -> bool {
        direction.get_axis() == self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AxisDirection {
    Positive,
    Negative,
}

impl AxisDirection {
    pub fn get_step(self) -> i32 {
        match self {
            AxisDirection::Positive => 1,
            AxisDirection::Negative => -1,
        }
    }

    pub fn opposite(self) -> AxisDirection {
        match self {
            AxisDirection::Positive => AxisDirection::Negative,
            AxisDirection::Negative => AxisDirection::Positive,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Direction {
    pub const VALUES: [Direction; 6] = [
        Direction::Down,
        Direction::Up,
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ];
    const BY_3D_DATA: [Direction; 6] = Self::VALUES;
    /// Horizontal VALUES sorted by data2d: SOUTH(0), WEST(1), NORTH(2),
    /// EAST(3).
    const BY_2D_DATA: [Direction; 4] = [
        Direction::South,
        Direction::West,
        Direction::North,
        Direction::East,
    ];

    fn data(self) -> (i32, i32, i32, &'static str, AxisDirection, Axis, Vec3i) {
        match self {
            Direction::Down => (
                0,
                1,
                -1,
                "down",
                AxisDirection::Negative,
                Axis::Y,
                Vec3i::new(0, -1, 0),
            ),
            Direction::Up => (
                1,
                0,
                -1,
                "up",
                AxisDirection::Positive,
                Axis::Y,
                Vec3i::new(0, 1, 0),
            ),
            Direction::North => (
                2,
                3,
                2,
                "north",
                AxisDirection::Negative,
                Axis::Z,
                Vec3i::new(0, 0, -1),
            ),
            Direction::South => (
                3,
                2,
                0,
                "south",
                AxisDirection::Positive,
                Axis::Z,
                Vec3i::new(0, 0, 1),
            ),
            Direction::West => (
                4,
                5,
                1,
                "west",
                AxisDirection::Negative,
                Axis::X,
                Vec3i::new(-1, 0, 0),
            ),
            Direction::East => (
                5,
                4,
                3,
                "east",
                AxisDirection::Positive,
                Axis::X,
                Vec3i::new(1, 0, 0),
            ),
        }
    }

    pub fn get_3d_data_value(self) -> i32 {
        self.data().0
    }

    /// Java enum ordinal: declaration order DOWN, UP, NORTH, SOUTH,
    /// WEST, EAST (C4, LightEngine.QueueEntry direction bits).
    pub fn ordinal(self) -> usize {
        self.data().0 as usize
    }

    pub fn get_2d_data_value(self) -> i32 {
        self.data().2
    }

    pub fn get_axis_direction(self) -> AxisDirection {
        self.data().4
    }

    pub fn get_opposite(self) -> Direction {
        Self::from_3d_data_value(self.data().1)
    }

    pub fn get_clock_wise_axis(self, axis: Axis) -> Direction {
        match axis {
            Axis::X => {
                if self != Direction::West && self != Direction::East {
                    self.get_clock_wise_x()
                } else {
                    self
                }
            }
            Axis::Y => {
                if self != Direction::Up && self != Direction::Down {
                    self.get_clock_wise()
                } else {
                    self
                }
            }
            Axis::Z => {
                if self != Direction::North && self != Direction::South {
                    self.get_clock_wise_z()
                } else {
                    self
                }
            }
        }
    }

    pub fn get_counter_clock_wise_axis(self, axis: Axis) -> Direction {
        match axis {
            Axis::X => {
                if self != Direction::West && self != Direction::East {
                    self.get_counter_clock_wise_x()
                } else {
                    self
                }
            }
            Axis::Y => {
                if self != Direction::Up && self != Direction::Down {
                    self.get_counter_clock_wise()
                } else {
                    self
                }
            }
            Axis::Z => {
                if self != Direction::North && self != Direction::South {
                    self.get_counter_clock_wise_z()
                } else {
                    self
                }
            }
        }
    }

    pub fn get_clock_wise(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
            Direction::East => Direction::South,
            _ => panic!("Unable to get Y-rotated facing of {self}"),
        }
    }

    fn get_clock_wise_x(self) -> Direction {
        match self {
            Direction::Down => Direction::South,
            Direction::Up => Direction::North,
            Direction::North => Direction::Down,
            Direction::South => Direction::Up,
            _ => panic!("Unable to get X-rotated facing of {self}"),
        }
    }

    fn get_counter_clock_wise_x(self) -> Direction {
        match self {
            Direction::Down => Direction::North,
            Direction::Up => Direction::South,
            Direction::North => Direction::Up,
            Direction::South => Direction::Down,
            _ => panic!("Unable to get X-rotated facing of {self}"),
        }
    }

    fn get_clock_wise_z(self) -> Direction {
        match self {
            Direction::Down => Direction::West,
            Direction::Up => Direction::East,
            Direction::West => Direction::Up,
            Direction::East => Direction::Down,
            _ => panic!("Unable to get Z-rotated facing of {self}"),
        }
    }

    fn get_counter_clock_wise_z(self) -> Direction {
        match self {
            Direction::Down => Direction::East,
            Direction::Up => Direction::West,
            Direction::West => Direction::Down,
            Direction::East => Direction::Up,
            _ => panic!("Unable to get Z-rotated facing of {self}"),
        }
    }

    pub fn get_counter_clock_wise(self) -> Direction {
        match self {
            Direction::North => Direction::West,
            Direction::South => Direction::East,
            Direction::West => Direction::South,
            Direction::East => Direction::North,
            _ => panic!("Unable to get CCW facing of {self}"),
        }
    }

    pub fn get_step_x(self) -> i32 {
        self.data().6.get_x()
    }

    pub fn get_step_y(self) -> i32 {
        self.data().6.get_y()
    }

    pub fn get_step_z(self) -> i32 {
        self.data().6.get_z()
    }

    pub fn get_step(self) -> Vec3i {
        self.get_unit_vec3i()
    }

    pub fn get_name(self) -> &'static str {
        self.data().3
    }

    pub fn get_axis(self) -> Axis {
        self.data().5
    }

    pub fn by_name(name: &str) -> Option<Direction> {
        Self::VALUES.into_iter().find(|d| d.get_name() == name)
    }

    pub fn from_3d_data_value(data: i32) -> Direction {
        Self::BY_3D_DATA[mth::abs_i32(data % Self::BY_3D_DATA.len() as i32) as usize]
    }

    pub fn from_2d_data_value(data: i32) -> Direction {
        Self::BY_2D_DATA[mth::abs_i32(data % Self::BY_2D_DATA.len() as i32) as usize]
    }

    pub fn from_y_rot(y_rot: f64) -> Direction {
        Self::from_2d_data_value(mth::floor_f64(y_rot / 90.0 + 0.5) & 3)
    }

    pub fn from_axis_and_direction(axis: Axis, direction: AxisDirection) -> Direction {
        match axis {
            Axis::X => {
                if direction == AxisDirection::Positive {
                    Direction::East
                } else {
                    Direction::West
                }
            }
            Axis::Y => {
                if direction == AxisDirection::Positive {
                    Direction::Up
                } else {
                    Direction::Down
                }
            }
            Axis::Z => {
                if direction == AxisDirection::Positive {
                    Direction::South
                } else {
                    Direction::North
                }
            }
        }
    }

    pub fn to_y_rot(self) -> f32 {
        ((self.get_2d_data_value() & 3) * 90) as f32
    }

    pub fn get_y_rot(direction: Direction) -> f32 {
        match direction {
            Direction::North => 180.0,
            Direction::South => 0.0,
            Direction::West => 90.0,
            Direction::East => -90.0,
            _ => panic!("No y-Rot for vertical axis: {direction}"),
        }
    }

    pub fn get_approximate_nearest_f64(dx: f64, dy: f64, dz: f64) -> Direction {
        Self::get_approximate_nearest(dx as f32, dy as f32, dz as f32)
    }

    pub fn get_approximate_nearest(dx: f32, dy: f32, dz: f32) -> Direction {
        let mut result = Direction::North;
        let mut highest_dot = f32::NEG_INFINITY;
        for direction in Self::VALUES {
            let n = direction.data().6;
            let dot = dx * n.get_x() as f32 + dy * n.get_y() as f32 + dz * n.get_z() as f32;
            if dot > highest_dot {
                highest_dot = dot;
                result = direction;
            }
        }
        result
    }

    pub fn get_nearest(x: i32, y: i32, z: i32, or_else: Option<Direction>) -> Option<Direction> {
        let abs_x = x.abs();
        let abs_y = y.abs();
        let abs_z = z.abs();
        if abs_x > abs_z && abs_x > abs_y {
            Some(if x < 0 {
                Direction::West
            } else {
                Direction::East
            })
        } else if abs_z > abs_x && abs_z > abs_y {
            Some(if z < 0 {
                Direction::North
            } else {
                Direction::South
            })
        } else if abs_y > abs_x && abs_y > abs_z {
            Some(if y < 0 {
                Direction::Down
            } else {
                Direction::Up
            })
        } else {
            or_else
        }
    }

    pub fn get_nearest_vec3i(vec: Vec3i, or_else: Option<Direction>) -> Option<Direction> {
        Self::get_nearest(vec.get_x(), vec.get_y(), vec.get_z(), or_else)
    }

    pub fn get_serialized_name(self) -> &'static str {
        self.get_name()
    }

    pub fn get(axis_direction: AxisDirection, axis: Axis) -> Direction {
        for direction in Self::VALUES {
            if direction.get_axis_direction() == axis_direction && direction.get_axis() == axis {
                return direction;
            }
        }
        panic!("No such direction: {axis_direction:?} {axis:?}")
    }

    pub fn get_unit_vec3i(self) -> Vec3i {
        self.data().6
    }

    pub fn is_facing_angle(self, y_angle: f32) -> bool {
        let radians = y_angle * (std::f32::consts::PI / 180.0);
        let dx = -mth::sin(radians as f64);
        let dz = mth::cos(radians as f64);
        let n = self.data().6;
        n.get_x() as f32 * dx + n.get_z() as f32 * dz > 0.0
    }
}

impl std::fmt::Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.get_name())
    }
}
