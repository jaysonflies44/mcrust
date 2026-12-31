//! C3a density-function node tests: one fixture per node type in
//! the overworld final_density graph (plus div/sub/find_top_surface
//! from preliminary_surface_level), with the traced OG semantics —
//! shortcuts, boundary conditions, blend/beardifier defaults in a
//! non-blended local world, upscale cell interpolation, spline
//! endpoints. Unknown JSON types must error, never silently zero.

use std::collections::HashMap;
use std::rc::Rc;

use mcrust::net::minecraft::core::direction::Axis;
use mcrust::net::minecraft::resources::identifier::Identifier;
use mcrust::net::minecraft::util::cubic_spline::CubicSpline;
use mcrust::net::minecraft::util::cubic_spline__multipoint::Multipoint;
use mcrust::net::minecraft::util::random_source::RandomSource;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_functions::{
    self, DensityFunctionResolver,
};
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::generator::gradient_function::GradientFunction;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::generator::gradient_function__coordinate::Coordinate;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::op::spline_function__coordinate::Coordinate as SplineCoordinate;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function::UpscaleFunction;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__axis::Axis as UpscaleAxis;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__mode::Mode;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::tiling_mode::TilingMode;
use mcrust::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use mcrust::net::minecraft::world::level::levelgen::synth::noise::Noise;
use mcrust::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;
use mcrust::net::minecraft::world::level::levelgen::synth::normal_noise__normalization::Normalization;
use mcrust::net::minecraft::world::level::levelgen::synth::normal_noise__parameters::Parameters;
use mcrust::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;
use mcrust::platform::json;

struct TestContext;

impl CompileContext for TestContext {
    fn create_noise_sampler(
        &self,
        _noise_id: &Identifier,
        parameters: &NormalNoise,
    ) -> Rc<dyn Noise> {
        let mut random = LegacyRandomSource::new(42);
        Rc::new(parameters.create(&mut random))
    }
    fn create_random(&self, _seed: &Identifier) -> Box<dyn RandomSource> {
        Box::new(LegacyRandomSource::new(12345))
    }
    fn create_end_island_random(&self) -> Box<dyn RandomSource> {
        Box::new(LegacyRandomSource::new(0))
    }
    fn vertical_anchors(&self) -> Context {
        Context::new(-64, 384, 63)
    }
    fn compile(&self, function: &Rc<dyn DensityFunction>) -> Rc<dyn DensitySampler> {
        function.compile_sampler(self)
    }
}

fn sample(function: &Rc<dyn DensityFunction>, x: i32, y: i32, z: i32) -> f32 {
    function
        .compile_sampler(&TestContext)
        .sample_value(&SamplerContext::with_caches(), x, y, z)
}

fn constant(v: f32) -> Rc<dyn DensityFunction> {
    density_functions::constant(v)
}

#[test]
fn binary_and_unary_nodes() {
    assert_eq!(
        sample(
            &density_functions::add(constant(1.5), constant(2.25)),
            0,
            0,
            0
        ),
        3.75
    );
    assert_eq!(
        sample(
            &density_functions::sub(constant(1.5), constant(2.25)),
            0,
            0,
            0
        ),
        -0.75
    );
    assert_eq!(
        sample(
            &density_functions::mul(constant(2.0), constant(3.0)),
            0,
            0,
            0
        ),
        6.0
    );
    assert_eq!(
        sample(
            &density_functions::div(constant(7.0), constant(2.0)),
            0,
            0,
            0
        ),
        3.5
    );
    assert_eq!(
        sample(
            &density_functions::min(constant(7.0), constant(2.0)),
            0,
            0,
            0
        ),
        2.0
    );
    assert_eq!(
        sample(
            &density_functions::max(constant(7.0), constant(2.0)),
            0,
            0,
            0
        ),
        7.0
    );
    // mul/div zero-left shortcut lives in the general samplers: a
    // non-constant left sampling to 0 returns 0 without sampling the
    // right side, even if the right side is infinite. (With a
    // constant left, OG compiles to ConstMul and inf*0 = NaN.)
    let inf = density_functions::div(constant(1.0), constant(0.0));
    let zero_at_origin =
        density_functions::gradient(Axis::X, TilingMode::ClampToEdge, -10, 10, -10.0, 10.0);
    assert_eq!(
        sample(
            &density_functions::mul(zero_at_origin.clone(), inf.clone()),
            0,
            0,
            0
        ),
        0.0
    );
    assert_eq!(
        sample(&density_functions::div(zero_at_origin, inf), 0, 0, 0),
        0.0
    );

    assert_eq!(
        sample(&density_functions::abs(constant(-3.0)), 0, 0, 0),
        3.0
    );
    assert_eq!(
        sample(&density_functions::square(constant(-3.0)), 0, 0, 0),
        9.0
    );
    assert_eq!(
        sample(&density_functions::cube(constant(-2.0)), 0, 0, 0),
        -8.0
    );
    assert_eq!(
        sample(&density_functions::sqrt(constant(9.0)), 0, 0, 0),
        3.0
    );
    assert_eq!(
        sample(&density_functions::half_negative(constant(-4.0)), 0, 0, 0),
        -2.0
    );
    assert_eq!(
        sample(&density_functions::half_negative(constant(4.0)), 0, 0, 0),
        4.0
    );
    assert_eq!(
        sample(
            &density_functions::quarter_negative(constant(-4.0)),
            0,
            0,
            0
        ),
        -1.0
    );
    assert_eq!(
        sample(&density_functions::reciprocal(constant(4.0)), 0, 0, 0),
        0.25
    );
    assert_eq!(
        sample(&density_functions::negate(constant(4.0)), 0, 0, 0),
        -4.0
    );
    // squeeze(1) = 1/2 - 1/24; squeeze clamps first.
    assert_eq!(
        sample(&density_functions::squeeze(constant(1.0)), 0, 0, 0),
        0.5 - 1.0 / 24.0
    );
    assert_eq!(
        sample(&density_functions::squeeze(constant(5.0)), 0, 0, 0),
        0.5 - 1.0 / 24.0
    );
    assert_eq!(
        sample(&density_functions::squeeze(constant(0.0)), 0, 0, 0),
        0.0
    );
    assert_eq!(
        sample(&density_functions::sign(constant(-2.0)), 0, 0, 0),
        -1.0
    );
    assert_eq!(
        sample(&density_functions::sign(constant(0.0)), 0, 0, 0),
        0.0
    );
    let log_e = sample(
        &density_functions::log(constant(std::f32::consts::E)),
        0,
        0,
        0,
    );
    assert!((log_e - 1.0).abs() < 1e-6);
}

#[test]
fn clamp_lerp_range_choice_interval_select() {
    assert_eq!(
        sample(&density_functions::clamp(constant(5.0), -1.0, 2.0), 0, 0, 0),
        2.0
    );
    assert_eq!(
        sample(
            &density_functions::clamp(constant(-5.0), -1.0, 2.0),
            0,
            0,
            0
        ),
        -1.0
    );
    assert_eq!(
        sample(&density_functions::clamp(constant(0.5), -1.0, 2.0), 0, 0, 0),
        0.5
    );

    assert_eq!(
        sample(
            &density_functions::lerp(constant(0.0), constant(10.0), constant(20.0)),
            0,
            0,
            0
        ),
        10.0
    );
    assert_eq!(
        sample(
            &density_functions::lerp(constant(1.0), constant(10.0), constant(20.0)),
            0,
            0,
            0
        ),
        20.0
    );
    assert_eq!(
        sample(
            &density_functions::lerp(constant(0.25), constant(10.0), constant(20.0)),
            0,
            0,
            0
        ),
        12.5
    );

    let choice =
        density_functions::range_choice(constant(0.5), 0.5, 1.5, constant(1.0), constant(-1.0));
    assert_eq!(sample(&choice, 0, 0, 0), 1.0); // min inclusive
    let choice =
        density_functions::range_choice(constant(1.5), 0.5, 1.5, constant(1.0), constant(-1.0));
    assert_eq!(sample(&choice, 0, 0, 0), -1.0); // max exclusive

    let select = |input: f32| {
        density_functions::interval_select(
            constant(input),
            vec![-0.5, 0.5],
            vec![constant(1.0), constant(2.0), constant(3.0)],
        )
    };
    assert_eq!(sample(&select(-1.0), 0, 0, 0), 1.0);
    assert_eq!(sample(&select(-0.5), 0, 0, 0), 2.0); // input < threshold selects below
    assert_eq!(sample(&select(0.0), 0, 0, 0), 2.0);
    assert_eq!(sample(&select(0.5), 0, 0, 0), 3.0);
    assert_eq!(sample(&select(10.0), 0, 0, 0), 3.0);
}

#[test]
fn gradient_nodes() {
    // y gradient -64 -> 320, value 1 -> -1 (clamped tiling default).
    let gradient = density_functions::y_clamped_gradient(-64, 320, 1.0, -1.0);
    assert_eq!(sample(&gradient, 0, -64, 0), 1.0);
    assert_eq!(sample(&gradient, 0, 320, 0), -1.0);
    assert_eq!(sample(&gradient, 0, 128, 0), 0.0);
    assert_eq!(sample(&gradient, 0, -1000, 0), 1.0);
    assert_eq!(sample(&gradient, 0, 1000, 0), -1.0);
    // x-axis gradient.
    let gx = density_functions::gradient(Axis::X, TilingMode::ClampToEdge, 0, 10, 0.0, 1.0);
    assert_eq!(sample(&gx, 5, 999, 999), 0.5);
    // Repeat tiling wraps.
    let repeat: Rc<dyn DensityFunction> = Rc::new(GradientFunction::new(
        Axis::Y,
        TilingMode::Repeat,
        Coordinate::Absolute(0),
        Coordinate::Absolute(10),
        0.0,
        1.0,
    ));
    assert_eq!(sample(&repeat, 0, 15, 0), 0.5);
    assert_eq!(sample(&repeat, 0, -5, 0), 0.5);
    // Mirrored repeat reflects.
    let mirrored: Rc<dyn DensityFunction> = Rc::new(GradientFunction::new(
        Axis::Y,
        TilingMode::MirroredRepeat,
        Coordinate::Absolute(0),
        Coordinate::Absolute(10),
        0.0,
        1.0,
    ));
    assert_eq!(sample(&mirrored, 0, 5, 0), 0.5);
    assert_eq!(sample(&mirrored, 0, 15, 0), 0.5);
    assert_eq!(sample(&mirrored, 0, 10, 0), 1.0);
    assert_eq!(sample(&mirrored, 0, 20, 0), 0.0);
}

#[test]
fn blend_and_beardifier_defaults() {
    // Non-blended local world: no context fields, fallbacks apply.
    assert_eq!(sample(&density_functions::blend_alpha(), 3, 64, 3), 1.0);
    assert_eq!(sample(&density_functions::blend_offset(), 3, 64, 3), 0.0);
    assert_eq!(sample(&density_functions::beardifier(), 3, 64, 3), 0.0);
    assert_eq!(
        sample(&density_functions::blend_density(constant(2.5)), 3, 64, 3),
        2.5
    );
    assert_eq!(
        sample(&density_functions::cache(constant(2.5)), 3, 64, 3),
        2.5
    );
}

#[test]
fn spline_node() {
    // Coordinate = constant 0.5; points at 0 -> 0, 1 -> 2, zero
    // derivatives: Hermite midpoint = lerp(0.5,0,2) + 0.25*lerp(0.5,-2,2)
    // = 1 + 0 = 1.
    let spline = CubicSpline::Multipoint(Multipoint::new(
        SplineCoordinate::new(constant(0.5)),
        vec![0.0, 1.0],
        vec![CubicSpline::constant(0.0), CubicSpline::constant(2.0)],
        vec![0.0, 0.0],
    ));
    assert_eq!(sample(&density_functions::spline(spline), 0, 0, 0), 1.0);
    // Below first location: linear extension with first derivative.
    let spline = CubicSpline::Multipoint(Multipoint::new(
        SplineCoordinate::new(constant(-1.0)),
        vec![0.0, 1.0],
        vec![CubicSpline::constant(0.0), CubicSpline::constant(2.0)],
        vec![3.0, 0.0],
    ));
    assert_eq!(sample(&density_functions::spline(spline), 0, 0, 0), -3.0);
    // Above last location.
    let spline = CubicSpline::Multipoint(Multipoint::new(
        SplineCoordinate::new(constant(2.0)),
        vec![0.0, 1.0],
        vec![CubicSpline::constant(0.0), CubicSpline::constant(2.0)],
        vec![0.0, 4.0],
    ));
    assert_eq!(sample(&density_functions::spline(spline), 0, 0, 0), 6.0);
}

#[test]
fn upscale_linear_cell() {
    // Input: x gradient 0..16 -> 0..16 (value == x inside range),
    // upscale linear with cell 4/8/4. At a vertex the value is the
    // input's; inside the cell it is the trilinear interpolation of
    // vertex values, which for this linear input equals x.
    let input = density_functions::gradient(Axis::X, TilingMode::ClampToEdge, -64, 64, -64.0, 64.0);
    let upscaled: Rc<dyn DensityFunction> = Rc::new(UpscaleFunction::new(
        input,
        UpscaleAxis::new(Mode::InterpolateLinear, 4),
        UpscaleAxis::new(Mode::InterpolateLinear, 8),
        UpscaleAxis::new(Mode::InterpolateLinear, 4),
    ));
    assert_eq!(sample(&upscaled, 8, 16, 8), 8.0); // vertex
    assert_eq!(sample(&upscaled, 9, 17, 9), 9.0); // cell interior
    assert_eq!(sample(&upscaled, 10, 20, 10), 10.0);
    assert_eq!(sample(&upscaled, -9, -17, -9), -9.0); // negative coords
                                                      // Nearest-neighbor upscale snaps to the cell vertex.
    let nearest = density_functions::nearest_neighbor_upscale(
        density_functions::gradient(Axis::X, TilingMode::ClampToEdge, -64, 64, -64.0, 64.0),
        4,
        8,
    );
    assert_eq!(sample(&nearest, 9, 17, 9), 8.0);
    assert_eq!(sample(&nearest, -9, -17, -9), -12.0);
}

#[test]
fn find_top_surface_node() {
    // Density: gradient y -64..64 value 1..-1 (positive below y=0,
    // like terrain density). Upper bound constant 100, lower -64,
    // cell height 8: probes 96, 88, ... downward; density(0)=0 is
    // not > 0, density(-8)=0.125 > 0, so result -8.
    let density = density_functions::y_clamped_gradient(-64, 64, 1.0, -1.0);
    let find = density_functions::find_top_surface(density, constant(100.0), -64, 8);
    assert_eq!(sample(&find, 0, 0, 0), -8.0);
    // Upper bound below lower bound -> lower bound.
    let density = density_functions::y_clamped_gradient(-64, 64, -1.0, 1.0);
    let find = density_functions::find_top_surface(density, constant(-100.0), -64, 8);
    assert_eq!(sample(&find, 0, 0, 0), -64.0);
}

#[test]
fn noise_and_shift_nodes() {
    let params = Parameters::new(1.0, -3, 4, Normalization::Enabled, vec![1.0, 1.0, 1.0, 0.0]);
    let noise = NormalNoise::new(params);
    let id = Identifier::with_default_namespace("offset");
    let function = density_functions::noise_with_scales(id.clone(), noise.clone(), 0.25, 0.0);
    let v = sample(&function, 10, 64, -20);
    assert!(v.is_finite() && v.abs() <= noise.range().max());
    // shift_a = noise(x*0.25, 0, z*0.25) * 4 with the same instance
    // seeding in this test context.
    let shift_a = density_functions::shift_a(id.clone(), noise.clone());
    assert_eq!(sample(&shift_a, 10, 64, -20), v * 4.0);
    // shift_b(x,z) = noise(z*0.25, x*0.25, 0) * 4 (note the axis
    // order: blockZ feeds noise X, blockX feeds noise Y).
    let shift_b = density_functions::shift_b(id, noise.clone());
    let mut random = LegacyRandomSource::new(42);
    let stack = noise.create(&mut random);
    assert_eq!(
        sample(&shift_b, 10, 64, -20),
        stack.get_xyz(-20.0 * 0.25, 10.0 * 0.25, 0.0) * 4.0
    );
}

struct EmptyResolver;
impl DensityFunctionResolver for EmptyResolver {
    fn resolve_function(&self, id: &Identifier) -> Result<Rc<dyn DensityFunction>, String> {
        Err(format!("no such function {id}"))
    }
    fn resolve_noise(&self, id: &Identifier) -> Result<NormalNoise, String> {
        Err(format!("no such noise {id}"))
    }
}

#[test]
fn json_parsing_and_unknown_type_error() {
    let value = json::parse(
        r#"{"type":"minecraft:add","left":1.5,"right":{"type":"minecraft:abs","input":-2.0}}"#,
    )
    .unwrap();
    let function = density_functions::from_json(&value, &EmptyResolver).unwrap();
    assert_eq!(sample(&function, 0, 0, 0), 3.5);
    // Bare number = constant; bare string = reference (error here).
    let value = json::parse("-0.25").unwrap();
    assert_eq!(
        sample(
            &density_functions::from_json(&value, &EmptyResolver).unwrap(),
            0,
            0,
            0
        ),
        -0.25
    );
    let value = json::parse(r#""minecraft:overworld/depth""#).unwrap();
    assert!(density_functions::from_json(&value, &EmptyResolver).is_err());
    // Unknown type is an error, never silent 0.
    let value = json::parse(r#"{"type":"minecraft:end_outer_islands"}"#).unwrap();
    let result = density_functions::from_json(&value, &EmptyResolver);
    assert!(result.is_err());
    assert!(result.err().unwrap().contains("end_outer_islands"));
    // Missing field is an error.
    let value = json::parse(r#"{"type":"minecraft:add","left":1.0}"#).unwrap();
    assert!(density_functions::from_json(&value, &EmptyResolver).is_err());
    // Spline JSON shape.
    let value = json::parse(
        r#"{"type":"minecraft:spline","spline":{"coordinate":0.5,"points":[
            {"location":0.0,"value":0.0,"derivative":0.0},
            {"location":1.0,"value":2.0,"derivative":0.0}]}}"#,
    )
    .unwrap();
    let function = density_functions::from_json(&value, &EmptyResolver).unwrap();
    assert_eq!(sample(&function, 0, 0, 0), 1.0);
    // Upscale JSON shape (16/1/16 chunk-surface config).
    let value = json::parse(
        r#"{"type":"minecraft:upscale","input":3.0,
            "x":{"mode":"interpolate_linear","cell_size":16},
            "y":{"mode":"interpolate_linear","cell_size":1},
            "z":{"mode":"interpolate_linear","cell_size":16}}"#,
    )
    .unwrap();
    let function = density_functions::from_json(&value, &EmptyResolver).unwrap();
    assert_eq!(sample(&function, 5, 64, 5), 3.0);
    let _ = HashMap::<String, String>::new();
}
