//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensityFunctions`
//! — C3a subset, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Factories for every ported node type are exact. Deferred
//! factories: endOuterIslands, distanceToPoint, slice/sliceY,
//! domainWarp, round/floor/ceil/truncate (their node classes are not
//! in the overworld final_density graph). `bootstrap` (registry of
//! type codecs) is realised as the type dispatch in `from_json`.
//!
//! JSON loading adaptation: OG parses density functions through the
//! datapack registry codecs (`DensityFunction.CODEC`: a bare number
//! is a constant, a string is a registry reference, an object
//! dispatches on `type`). `from_json` mirrors that shape exactly,
//! resolving references and noise parameters through a
//! [`DensityFunctionResolver`] supplied by the caller (the JAR data
//! files in tests; a datapack loader later). Unknown types are an
//! error, never a silent zero.

use std::rc::Rc;

use crate::net::minecraft::core::direction::Axis;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::cubic_spline::CubicSpline;
use crate::net::minecraft::util::cubic_spline__constant::Constant as SplineConstant;
use crate::net::minecraft::util::cubic_spline__multipoint::Multipoint;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    defaults, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_functions__holder_holder::HolderHolder;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::constant_function::ConstantFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::gradient_function::GradientFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::gradient_function__coordinate::Coordinate;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::noise_function::NoiseFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::shift_noise_function__shift::Shift;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::shift_noise_function__shift_a::ShiftA;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::shift_noise_function__shift_b::ShiftB;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::simple_density_function::SimpleDensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function::BinaryFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__type_::Type as BinaryType;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::blend_density_function::BlendDensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::cache_function::CacheFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::clamp_function::ClampFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::find_top_surface_function::FindTopSurfaceFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::interval_select_function::IntervalSelectFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::lerp_function::LerpFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::pow_function::PowFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::range_choice_function::RangeChoiceFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::spline_function::SplineFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::spline_function__coordinate::Coordinate as SplineCoordinate;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function::UnaryFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__type_::Type as UnaryType;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function::UpscaleFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__axis::Axis as UpscaleAxis;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__mode::Mode;
use crate::net::minecraft::world::level::levelgen::densityfunction::tiling_mode::TilingMode;
use crate::net::minecraft::world::level::levelgen::synth::blended_noise::BlendedNoise;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;
use crate::net::minecraft::world::level::levelgen::vertical_anchor::VerticalAnchor;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__type_::Type as AnchorType;
use crate::platform::json::Value;

pub const MAX_REASONABLE_NOISE_VALUE: f32 = 1_000_000.0;

type Df = Rc<dyn DensityFunction>;

pub fn zero() -> Df {
    Rc::new(ConstantFunction::new(0.0))
}

pub fn constant(value: f32) -> Df {
    Rc::new(ConstantFunction::new(value))
}

fn unary(function_type: UnaryType, input: Df) -> Df {
    Rc::new(UnaryFunction::new(function_type, input))
}

pub fn abs(input: Df) -> Df {
    unary(UnaryType::Abs, input)
}
pub fn square(input: Df) -> Df {
    unary(UnaryType::Square, input)
}
pub fn cube(input: Df) -> Df {
    unary(UnaryType::Cube, input)
}
pub fn sqrt(input: Df) -> Df {
    unary(UnaryType::Sqrt, input)
}
pub fn half_negative(input: Df) -> Df {
    unary(UnaryType::HalfNegative, input)
}
pub fn quarter_negative(input: Df) -> Df {
    unary(UnaryType::QuarterNegative, input)
}
pub fn reciprocal(input: Df) -> Df {
    unary(UnaryType::Reciprocal, input)
}
pub fn negate(input: Df) -> Df {
    unary(UnaryType::Negate, input)
}
pub fn squeeze(input: Df) -> Df {
    unary(UnaryType::Squeeze, input)
}
pub fn log(input: Df) -> Df {
    unary(UnaryType::Log, input)
}
pub fn sign(input: Df) -> Df {
    unary(UnaryType::Sign, input)
}

pub fn nearest_neighbor_upscale(input: Df, cell_size_xz: i32, cell_size_y: i32) -> Df {
    upscale(input, Mode::NearestNeighbor, cell_size_xz, cell_size_y)
}
pub fn linear_upscale(input: Df, cell_size_xz: i32, cell_size_y: i32) -> Df {
    upscale(input, Mode::InterpolateLinear, cell_size_xz, cell_size_y)
}
pub fn cubic_upscale(input: Df, cell_size_xz: i32, cell_size_y: i32) -> Df {
    upscale(input, Mode::InterpolateCubic, cell_size_xz, cell_size_y)
}
pub fn cubic_b_spline_upscale(input: Df, cell_size_xz: i32, cell_size_y: i32) -> Df {
    upscale(input, Mode::BSplineCubic, cell_size_xz, cell_size_y)
}
pub fn upscale(input: Df, mode: Mode, cell_size_xz: i32, cell_size_y: i32) -> Df {
    upscale_modes(input, mode, cell_size_xz, mode, cell_size_y)
}
pub fn upscale_modes(
    input: Df,
    mode_xz: Mode,
    cell_size_xz: i32,
    mode_y: Mode,
    cell_size_y: i32,
) -> Df {
    let xz = UpscaleAxis::new(mode_xz, cell_size_xz);
    let y = UpscaleAxis::new(mode_y, cell_size_y);
    Rc::new(UpscaleFunction::new(input, xz, y, xz))
}

pub fn cache(function: Df) -> Df {
    Rc::new(CacheFunction::new(function))
}

pub fn mapped_noise(
    noise_id: Identifier,
    noise_data: NormalNoise,
    xz_scale: f64,
    y_scale: f64,
    min_target: f32,
    max_target: f32,
) -> Df {
    let noise = noise_with_scales(noise_id, noise_data, xz_scale, y_scale);
    remap(noise, -1.0, 1.0, min_target, max_target)
}

pub fn shifted_noise_2d(
    shift_x: Df,
    shift_z: Df,
    xz_scale: f64,
    noise_id: Identifier,
    noise_data: NormalNoise,
) -> Df {
    Rc::new(NoiseFunction::new(
        noise_id,
        noise_data,
        xz_scale,
        0.0,
        shift_x,
        zero(),
        shift_z,
    ))
}

pub fn noise(noise_id: Identifier, noise_data: NormalNoise) -> Df {
    noise_with_scales(noise_id, noise_data, 1.0, 1.0)
}

pub fn noise_with_scales(
    noise_id: Identifier,
    noise_data: NormalNoise,
    xz_scale: f64,
    y_scale: f64,
) -> Df {
    Rc::new(NoiseFunction::new(
        noise_id,
        noise_data,
        xz_scale,
        y_scale,
        zero(),
        zero(),
        zero(),
    ))
}

pub fn range_choice(
    input: Df,
    min_inclusive: f32,
    max_exclusive: f32,
    when_in_range: Df,
    when_out_of_range: Df,
) -> Df {
    Rc::new(RangeChoiceFunction::new(
        input,
        min_inclusive,
        max_exclusive,
        when_in_range,
        when_out_of_range,
    ))
}

pub fn interval_select(input: Df, thresholds: Vec<f32>, functions: Vec<Df>) -> Df {
    Rc::new(IntervalSelectFunction::new(input, thresholds, functions))
}

pub fn shift_a(noise_id: Identifier, noise_data: NormalNoise) -> Df {
    Rc::new(ShiftA::new(noise_id, noise_data))
}
pub fn shift_b(noise_id: Identifier, noise_data: NormalNoise) -> Df {
    Rc::new(ShiftB::new(noise_id, noise_data))
}
pub fn shift(noise_id: Identifier, noise_data: NormalNoise) -> Df {
    Rc::new(Shift::new(noise_id, noise_data))
}

pub fn blend_density(input: Df) -> Df {
    Rc::new(BlendDensityFunction::new(input))
}

fn binary(function_type: BinaryType, left: Df, right: Df) -> Df {
    Rc::new(BinaryFunction::new(function_type, left, right))
}

pub fn add(left: Df, right: Df) -> Df {
    binary(BinaryType::Add, left, right)
}
pub fn sub(left: Df, right: Df) -> Df {
    binary(BinaryType::Sub, left, right)
}
pub fn mul(left: Df, right: Df) -> Df {
    binary(BinaryType::Mul, left, right)
}
pub fn div(left: Df, right: Df) -> Df {
    binary(BinaryType::Div, left, right)
}
pub fn pow(base: Df, exponent: Df) -> Df {
    Rc::new(PowFunction::new(base, exponent))
}
pub fn clamp(input: Df, min: f32, max: f32) -> Df {
    Rc::new(ClampFunction::new(input, min, max))
}
pub fn min(left: Df, right: Df) -> Df {
    binary(BinaryType::Min, left, right)
}
pub fn max(left: Df, right: Df) -> Df {
    binary(BinaryType::Max, left, right)
}

pub fn spline(spline: CubicSpline<SplineCoordinate>) -> Df {
    Rc::new(SplineFunction::new(spline))
}

pub fn y_clamped_gradient(from_y: i32, to_y: i32, from_value: f32, to_value: f32) -> Df {
    Rc::new(GradientFunction::new(
        Axis::Y,
        TilingMode::ClampToEdge,
        Coordinate::Absolute(from_y),
        Coordinate::Absolute(to_y),
        from_value,
        to_value,
    ))
}

pub fn y_clamped_gradient_anchors(
    from_y: VerticalAnchor,
    to_y: VerticalAnchor,
    from_value: f32,
    to_value: f32,
) -> Df {
    Rc::new(GradientFunction::new(
        Axis::Y,
        TilingMode::ClampToEdge,
        Coordinate::YAnchor(from_y),
        Coordinate::YAnchor(to_y),
        from_value,
        to_value,
    ))
}

pub fn gradient(
    axis: Axis,
    tiling: TilingMode,
    from_coordinate: i32,
    to_coordinate: i32,
    from_value: f32,
    to_value: f32,
) -> Df {
    Rc::new(GradientFunction::new(
        axis,
        tiling,
        Coordinate::Absolute(from_coordinate),
        Coordinate::Absolute(to_coordinate),
        from_value,
        to_value,
    ))
}

pub fn blend_alpha() -> Df {
    Rc::new(SimpleDensityFunction::BlendAlpha)
}
pub fn blend_offset() -> Df {
    Rc::new(SimpleDensityFunction::BlendOffset)
}
pub fn beardifier() -> Df {
    Rc::new(SimpleDensityFunction::Beardifier)
}

pub fn lerp(alpha: Df, first: Df, second: Df) -> Df {
    Rc::new(LerpFunction::new(alpha, first, second))
}

pub fn lerp_const_first(factor: Df, first: f32, second: Df) -> Df {
    lerp(factor, constant(first), second)
}

pub fn find_top_surface(density: Df, upper_bound: Df, lower_bound: i32, step_size: i32) -> Df {
    Rc::new(FindTopSurfaceFunction::new(
        density,
        upper_bound,
        lower_bound,
        step_size,
    ))
}

pub fn remap(input: Df, from_min: f32, from_max: f32, to_min: f32, to_max: f32) -> Df {
    let factor = (to_max - to_min) / (from_max - from_min);
    let offset = to_min - from_min * factor;
    if offset == 0.0 {
        defaults::mul_const(input, factor)
    } else {
        defaults::add_const(defaults::mul_const(input, factor), offset)
    }
}

pub fn clamped_map(input: Df, from_min: f32, from_max: f32, to_min: f32, to_max: f32) -> Df {
    remap(
        defaults::clamp(input, from_min, from_max),
        from_min,
        from_max,
        to_min,
        to_max,
    )
}

/// Resolves registry references while parsing density-function JSON.
/// The caller owns the data source (JAR files in tests, datapack
/// later); parameter values themselves come from that data, never
/// from constants in code.
pub trait DensityFunctionResolver {
    fn resolve_function(&self, id: &Identifier) -> Result<Df, String>;
    fn resolve_noise(&self, id: &Identifier) -> Result<NormalNoise, String>;
}

fn err(message: impl Into<String>) -> String {
    message.into()
}

fn required<'a>(object: &'a Value, field: &str, type_id: &str) -> Result<&'a Value, String> {
    object.get(field).ok_or_else(|| {
        err(format!(
            "density function {type_id}: missing field '{field}'"
        ))
    })
}

fn as_f64(value: &Value, what: &str) -> Result<f64, String> {
    match value {
        Value::Number(n) => Ok(*n),
        _ => Err(err(format!("{what}: expected a number"))),
    }
}

fn as_f32(value: &Value, what: &str) -> Result<f32, String> {
    Ok(as_f64(value, what)? as f32)
}

/// NOISE_VALUE_CODEC: float range [-1000000, 1000000].
fn as_noise_value(value: &Value, what: &str) -> Result<f32, String> {
    let v = as_f32(value, what)?;
    if !(-MAX_REASONABLE_NOISE_VALUE..=MAX_REASONABLE_NOISE_VALUE).contains(&v) {
        return Err(err(format!(
            "{what}: value {v} outside [-1000000, 1000000]"
        )));
    }
    Ok(v)
}

fn as_i32(value: &Value, what: &str) -> Result<i32, String> {
    let n = as_f64(value, what)?;
    if n.fract() != 0.0 || n < i32::MIN as f64 || n > i32::MAX as f64 {
        return Err(err(format!("{what}: expected an int, got {n}")));
    }
    Ok(n as i32)
}

fn child(
    object: &Value,
    field: &str,
    type_id: &str,
    resolver: &dyn DensityFunctionResolver,
) -> Result<Df, String> {
    from_json(required(object, field, type_id)?, resolver)
}

fn optional_child(
    object: &Value,
    field: &str,
    resolver: &dyn DensityFunctionResolver,
) -> Result<Df, String> {
    match object.get(field) {
        Some(value) => from_json(value, resolver),
        None => Ok(zero()),
    }
}

fn noise_ref(
    object: &Value,
    type_id: &str,
    resolver: &dyn DensityFunctionResolver,
) -> Result<(Identifier, NormalNoise), String> {
    let id_value = required(object, "noise", type_id)?;
    let id_str = id_value.as_str().ok_or_else(|| {
        err(format!(
            "density function {type_id}: 'noise' must be a string"
        ))
    })?;
    let id = Identifier::parse(id_str);
    let parameters = resolver.resolve_noise(&id)?;
    Ok((id, parameters))
}

fn parse_coordinate(value: &Value) -> Result<Coordinate, String> {
    match value {
        Value::Number(_) => Ok(Coordinate::Absolute(as_i32(value, "gradient coordinate")?)),
        Value::Object(_) => {
            let anchor = parse_vertical_anchor(value)?;
            Ok(Coordinate::YAnchor(anchor))
        }
        _ => Err(err(
            "gradient coordinate: expected an int or vertical anchor object",
        )),
    }
}

pub fn parse_vertical_anchor(value: &Value) -> Result<VerticalAnchor, String> {
    let members = value
        .as_object()
        .ok_or_else(|| err("vertical anchor: expected an object"))?;
    if members.len() != 1 {
        return Err(err("vertical anchor: expected exactly one key"));
    }
    let (key, offset_value) = &members[0];
    let anchor_type = AnchorType::by_serialized_name(key)
        .ok_or_else(|| err(format!("vertical anchor: unknown type '{key}'")))?;
    Ok(VerticalAnchor::new(
        anchor_type,
        as_i32(offset_value, "vertical anchor offset")?,
    ))
}

fn parse_spline(
    value: &Value,
    resolver: &dyn DensityFunctionResolver,
) -> Result<CubicSpline<SplineCoordinate>, String> {
    match value {
        Value::Number(_) => Ok(CubicSpline::Constant(SplineConstant::new(as_noise_value(
            value,
            "spline constant",
        )?))),
        Value::Object(_) => {
            let coordinate = SplineCoordinate::new(child(value, "coordinate", "spline", resolver)?);
            let points = required(value, "points", "spline")?
                .as_array()
                .ok_or_else(|| err("spline: 'points' must be an array"))?;
            if points.is_empty() {
                return Err(err("spline: 'points' must not be empty"));
            }
            let mut locations = Vec::with_capacity(points.len());
            let mut values = Vec::with_capacity(points.len());
            let mut derivatives = Vec::with_capacity(points.len());
            for point in points {
                locations.push(as_f32(
                    required(point, "location", "spline point")?,
                    "spline location",
                )?);
                values.push(parse_spline(
                    required(point, "value", "spline point")?,
                    resolver,
                )?);
                derivatives.push(as_f32(
                    required(point, "derivative", "spline point")?,
                    "spline derivative",
                )?);
            }
            Ok(CubicSpline::Multipoint(Multipoint::new(
                coordinate,
                locations,
                values,
                derivatives,
            )))
        }
        _ => Err(err("spline: expected a number or an object")),
    }
}

fn parse_upscale_axis(value: &Value, what: &str) -> Result<UpscaleAxis, String> {
    let mode_str = required(value, "mode", "upscale")?
        .as_str()
        .ok_or_else(|| err(format!("upscale {what}: 'mode' must be a string")))?;
    let mode = Mode::by_serialized_name(mode_str)
        .ok_or_else(|| err(format!("upscale {what}: unknown mode '{mode_str}'")))?;
    let cell_size = as_i32(
        required(value, "cell_size", "upscale")?,
        "upscale cell_size",
    )?;
    if !(1..=64).contains(&cell_size) {
        return Err(err(format!(
            "upscale {what}: cell_size {cell_size} outside [1, 64]"
        )));
    }
    Ok(UpscaleAxis::new(mode, cell_size))
}

/// Parse one density function from JSON, mirroring
/// `DensityFunction.CODEC` (number = constant, string = reference,
/// object = typed node). Unknown node types are an error.
pub fn from_json(value: &Value, resolver: &dyn DensityFunctionResolver) -> Result<Df, String> {
    match value {
        Value::Number(_) => Ok(constant(as_noise_value(
            value,
            "constant density function",
        )?)),
        Value::String(id_str) => {
            let id = Identifier::parse(id_str);
            let function = resolver.resolve_function(&id)?;
            Ok(Rc::new(HolderHolder::new(id, function)))
        }
        Value::Object(_) => from_json_object(value, resolver),
        _ => Err(err(
            "density function: expected a number, string, or object",
        )),
    }
}

fn from_json_object(value: &Value, resolver: &dyn DensityFunctionResolver) -> Result<Df, String> {
    let type_str = required(value, "type", "<unknown>")?
        .as_str()
        .ok_or_else(|| err("density function: 'type' must be a string"))?;
    let type_id = Identifier::parse(type_str);
    let type_path = type_id.get_path().to_string();
    match type_path.as_str() {
        "constant" => Ok(constant(as_noise_value(
            required(value, "value", "constant")?,
            "constant value",
        )?)),
        "blend_alpha" | "blend_offset" | "beardifier" => {
            let simple = SimpleDensityFunction::by_id(&type_path)
                .ok_or_else(|| err(format!("unknown density function type '{type_str}'")))?;
            Ok(Rc::new(simple))
        }
        "noise" => {
            let (noise_id, parameters) = noise_ref(value, "noise", resolver)?;
            Ok(Rc::new(NoiseFunction::new(
                noise_id,
                parameters,
                as_f64(required(value, "xz_scale", "noise")?, "noise xz_scale")?,
                as_f64(required(value, "y_scale", "noise")?, "noise y_scale")?,
                optional_child(value, "shift_x", resolver)?,
                optional_child(value, "shift_y", resolver)?,
                optional_child(value, "shift_z", resolver)?,
            )))
        }
        "gradient" => {
            let axis_str = required(value, "axis", "gradient")?
                .as_str()
                .ok_or_else(|| err("gradient: 'axis' must be a string"))?;
            let axis = Axis::by_name(axis_str)
                .ok_or_else(|| err(format!("gradient: unknown axis '{axis_str}'")))?;
            let tiling = match value.get("tiling") {
                Some(tiling_value) => {
                    let tiling_str = tiling_value
                        .as_str()
                        .ok_or_else(|| err("gradient: 'tiling' must be a string"))?;
                    TilingMode::by_serialized_name(tiling_str)
                        .ok_or_else(|| err(format!("gradient: unknown tiling '{tiling_str}'")))?
                }
                None => TilingMode::ClampToEdge,
            };
            Ok(Rc::new(GradientFunction::new(
                axis,
                tiling,
                parse_coordinate(required(value, "from_coordinate", "gradient")?)?,
                parse_coordinate(required(value, "to_coordinate", "gradient")?)?,
                as_noise_value(
                    required(value, "from_value", "gradient")?,
                    "gradient from_value",
                )?,
                as_noise_value(
                    required(value, "to_value", "gradient")?,
                    "gradient to_value",
                )?,
            )))
        }
        "shift_a" => {
            let (noise_id, parameters) = noise_ref(value, "shift_a", resolver)?;
            Ok(shift_a(noise_id, parameters))
        }
        "shift_b" => {
            let (noise_id, parameters) = noise_ref(value, "shift_b", resolver)?;
            Ok(shift_b(noise_id, parameters))
        }
        "shift" => {
            let (noise_id, parameters) = noise_ref(value, "shift", resolver)?;
            Ok(shift(noise_id, parameters))
        }
        "pow" => Ok(pow(
            child(value, "base", "pow", resolver)?,
            child(value, "exponent", "pow", resolver)?,
        )),
        "spline" => Ok(spline(parse_spline(
            required(value, "spline", "spline")?,
            resolver,
        )?)),
        "lerp" => Ok(lerp(
            child(value, "alpha", "lerp", resolver)?,
            child(value, "first", "lerp", resolver)?,
            child(value, "second", "lerp", resolver)?,
        )),
        "clamp" => Ok(clamp(
            child(value, "input", "clamp", resolver)?,
            as_noise_value(required(value, "min", "clamp")?, "clamp min")?,
            as_noise_value(required(value, "max", "clamp")?, "clamp max")?,
        )),
        "range_choice" => Ok(range_choice(
            child(value, "input", "range_choice", resolver)?,
            as_noise_value(
                required(value, "min_inclusive", "range_choice")?,
                "range_choice min_inclusive",
            )?,
            as_noise_value(
                required(value, "max_exclusive", "range_choice")?,
                "range_choice max_exclusive",
            )?,
            child(value, "when_in_range", "range_choice", resolver)?,
            child(value, "when_out_of_range", "range_choice", resolver)?,
        )),
        "interval_select" => {
            let thresholds_value = required(value, "thresholds", "interval_select")?
                .as_array()
                .ok_or_else(|| err("interval_select: 'thresholds' must be an array"))?;
            let mut thresholds = Vec::with_capacity(thresholds_value.len());
            for threshold in thresholds_value {
                thresholds.push(as_noise_value(threshold, "interval_select threshold")?);
            }
            let functions_value = required(value, "functions", "interval_select")?
                .as_array()
                .ok_or_else(|| err("interval_select: 'functions' must be an array"))?;
            let mut functions = Vec::with_capacity(functions_value.len());
            for function in functions_value {
                functions.push(from_json(function, resolver)?);
            }
            Ok(interval_select(
                child(value, "input", "interval_select", resolver)?,
                thresholds,
                functions,
            ))
        }
        "cache" => Ok(cache(child(value, "input", "cache", resolver)?)),
        "blend_density" => Ok(blend_density(child(
            value,
            "input",
            "blend_density",
            resolver,
        )?)),
        "upscale" => Ok(Rc::new(UpscaleFunction::new(
            child(value, "input", "upscale", resolver)?,
            parse_upscale_axis(required(value, "x", "upscale")?, "x")?,
            parse_upscale_axis(required(value, "y", "upscale")?, "y")?,
            parse_upscale_axis(required(value, "z", "upscale")?, "z")?,
        ))),
        "find_top_surface" => {
            let cell_height = as_i32(
                required(value, "cell_height", "find_top_surface")?,
                "find_top_surface cell_height",
            )?;
            if cell_height <= 0 {
                return Err(err("find_top_surface: cell_height must be positive"));
            }
            Ok(find_top_surface(
                child(value, "density", "find_top_surface", resolver)?,
                child(value, "upper_bound", "find_top_surface", resolver)?,
                as_i32(
                    required(value, "lower_bound", "find_top_surface")?,
                    "find_top_surface lower_bound",
                )?,
                cell_height,
            ))
        }
        "old_blended_noise" => {
            let scale = |field: &str| -> Result<f64, String> {
                let v = as_f64(required(value, field, "old_blended_noise")?, field)?;
                if !(0.001..=1000.0).contains(&v) {
                    return Err(err(format!(
                        "old_blended_noise {field}: {v} outside [0.001, 1000]"
                    )));
                }
                Ok(v)
            };
            let smear = as_f64(
                required(value, "smear_scale_multiplier", "old_blended_noise")?,
                "smear_scale_multiplier",
            )?;
            if !(1.0..=8.0).contains(&smear) {
                return Err(err(format!(
                    "old_blended_noise smear_scale_multiplier: {smear} outside [1, 8]"
                )));
            }
            Ok(Rc::new(BlendedNoise::new(
                scale("xz_scale")?,
                scale("y_scale")?,
                scale("xz_factor")?,
                scale("y_factor")?,
                smear,
            )))
        }
        other => {
            if let Some(unary_type) = UnaryType::by_id(other) {
                Ok(unary(unary_type, child(value, "input", other, resolver)?))
            } else if let Some(binary_type) = BinaryType::by_id(other) {
                Ok(binary(
                    binary_type,
                    child(value, "left", other, resolver)?,
                    child(value, "right", other, resolver)?,
                ))
            } else {
                Err(err(format!(
                    "unknown or unported density function type '{type_str}'"
                )))
            }
        }
    }
}
