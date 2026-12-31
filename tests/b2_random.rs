//! B2 differential tests: RandomSource family vs tools/reference_b2.py
//! (Python transcription of the decompiled Java; NOT a Java oracle —
//! the original needs Java 25, unavailable on this host).
//! Integer streams must match exactly; gaussian doubles use 1e-12
//! tolerance (libm sqrt/log may differ from Java Math by <1 ulp).

use mcrust::net::minecraft::util::random_source::{self, RandomSource};
use mcrust::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use mcrust::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use mcrust::net::minecraft::world::level::levelgen::random_support;
use mcrust::net::minecraft::world::level::levelgen::single_threaded_random_source::SingleThreadedRandomSource;
use mcrust::net::minecraft::world::level::levelgen::thread_safe_legacy_random_source::ThreadSafeLegacyRandomSource;
use mcrust::net::minecraft::world::level::levelgen::worldgen_random::WorldgenRandom;
use mcrust::net::minecraft::world::level::levelgen::worldgen_random__algorithm::Algorithm;
use mcrust::net::minecraft::world::level::levelgen::xoroshiro_random_source::XoroshiroRandomSource;
use mcrust::net::minecraft::world::level::levelgen::xoroshiro_random_source__xoroshiro_positional_random_factory::XoroshiroPositionalRandomFactory;

fn ints(r: &mut dyn RandomSource, n: usize) -> Vec<i32> {
    (0..n).map(|_| r.next_int()).collect()
}

#[test]
fn legacy_streams_match_reference() {
    // reference_b2.py: legacy seed=0/42/-1 nextInt x8
    assert_eq!(
        ints(&mut LegacyRandomSource::new(0), 8),
        vec![
            -1155484576,
            -723955400,
            1033096058,
            -1690734402,
            -1557280266,
            1327362106,
            -1930858313,
            502539523
        ]
    );
    assert_eq!(
        ints(&mut LegacyRandomSource::new(42), 8),
        vec![
            -1170105035,
            234785527,
            -1360544799,
            205897768,
            1325939940,
            -248792245,
            1190043011,
            -1255373459
        ]
    );
    let mut r = LegacyRandomSource::new(0);
    assert_eq!(
        (0..4).map(|_| r.next_long()).collect::<Vec<_>>(),
        vec![
            -4962768465676381896,
            4437113781045784766,
            -6688467811848818630,
            -8292973307042192125
        ]
    );
    let mut r = LegacyRandomSource::new(42);
    assert_eq!(
        (0..8).map(|_| r.next_int_bound(100)).collect::<Vec<_>>(),
        vec![30, 63, 48, 84, 70, 25, 5, 18]
    );
    // Power-of-two bound takes the multiply-shift branch.
    let mut r = LegacyRandomSource::new(42);
    assert_eq!(
        (0..8).map(|_| r.next_int_bound(16)).collect::<Vec<_>>(),
        vec![11, 0, 10, 0, 4, 15, 4, 11]
    );
    let mut r = LegacyRandomSource::new(0);
    assert_eq!(
        (0..3).map(|_| r.next_double()).collect::<Vec<_>>(),
        vec![0.730967787376657, 0.24053641567148587, 0.6374174253501083]
    );
    let mut r = LegacyRandomSource::new(0);
    assert_eq!(
        (0..8).map(|_| r.next_boolean()).collect::<Vec<_>>(),
        vec![true, true, false, true, true, false, true, false]
    );
    let mut r = LegacyRandomSource::new(0);
    for _ in 0..3 {
        let f = r.next_float();
        assert!((0.0..1.0).contains(&f));
    }
    let mut r = LegacyRandomSource::new(0);
    assert!((r.next_float() as f64 - 0.7309677600860596).abs() < 1e-15);
}

#[test]
fn single_and_thread_safe_share_legacy_stream() {
    let expected = ints(&mut LegacyRandomSource::new(123456789), 8);
    assert_eq!(
        expected,
        vec![
            -1442945365,
            -1016548095,
            1962592967,
            1094656688,
            1677212580,
            930275108,
            -458096230,
            1827465615
        ]
    );
    assert_eq!(
        ints(&mut SingleThreadedRandomSource::new(123456789), 8),
        expected
    );
    assert_eq!(
        ints(&mut ThreadSafeLegacyRandomSource::new(123456789), 8),
        expected
    );
    // RandomSource.create(seed) is Legacy; createThreadLocalInstance(seed)
    // is SingleThreaded.
    assert_eq!(ints(&mut *random_source::create_with_seed(42), 4), {
        let mut r = LegacyRandomSource::new(42);
        ints(&mut r, 4)
    });
    assert_eq!(
        ints(
            &mut *random_source::create_thread_local_instance_with_seed(42),
            4
        ),
        ints(&mut LegacyRandomSource::new(42), 4)
    );
}

#[test]
fn gaussian_matches_reference_and_resets() {
    let expected = [
        0.8025330637390305,
        -0.9015460884175122,
        2.080920790428163,
        0.7637707684364894,
    ];
    let mut r = LegacyRandomSource::new(0);
    for e in expected {
        assert!((r.next_gaussian() - e).abs() < 1e-12);
    }
    // setSeed resets gaussian state: replay gives the same first value.
    let mut r = LegacyRandomSource::new(0);
    let first = r.next_gaussian();
    r.set_seed(0);
    assert!((r.next_gaussian() - first).abs() < 1e-15);
    // ThreadSafe quirk: setSeed does NOT reset gaussian. After one
    // gaussian (cached spare exists), reseeding still returns the spare.
    let mut t = ThreadSafeLegacyRandomSource::new(0);
    let _ = t.next_gaussian();
    t.set_seed(999);
    assert!((t.next_gaussian() - expected[1]).abs() < 1e-12);
}

#[test]
fn xoroshiro_streams_match_reference() {
    let mut r = XoroshiroRandomSource::new(0);
    assert_eq!(
        (0..4).map(|_| r.next_long()).collect::<Vec<_>>(),
        vec![
            3038984756725240190,
            -3694039286755638414,
            4633751808701151732,
            2160572957309072155
        ]
    );
    assert_eq!(
        ints(&mut XoroshiroRandomSource::new(42), 8),
        vec![
            1774573855,
            1357444267,
            -610653507,
            2070806918,
            -1441753141,
            1230225721,
            -290502145,
            1752826986
        ]
    );
    let mut r = XoroshiroRandomSource::new(42);
    assert_eq!(
        (0..8).map(|_| r.next_int_bound(100)).collect::<Vec<_>>(),
        vec![41, 31, 85, 48, 66, 28, 93, 40]
    );
    let mut r = XoroshiroRandomSource::new(0);
    assert_eq!(
        (0..3).map(|_| r.next_double()).collect::<Vec<_>>(),
        vec![0.16474369376959186, 0.7997457290026366, 0.2511961888876212]
    );
    let mut r = XoroshiroRandomSource::new(42);
    assert!((r.next_gaussian() - 1.4681170404560338).abs() < 1e-12);
    // All-zero 128-bit seed is replaced, stream still deterministic.
    let mut a = XoroshiroRandomSource::from_lo_hi(0, 0);
    let mut b = XoroshiroRandomSource::from_lo_hi(
        random_support::GOLDEN_RATIO_64,
        random_support::SILVER_RATIO_64,
    );
    assert_eq!(a.next_long(), b.next_long());
    // consumeCount advances the generator directly: equals nextLong skips.
    let mut a = XoroshiroRandomSource::new(7);
    a.consume_count(3);
    let mut b = XoroshiroRandomSource::new(7);
    for _ in 0..3 {
        b.next_long();
    }
    assert_eq!(a.next_long(), b.next_long());
}

#[test]
fn random_support_matches_reference() {
    assert_eq!(random_support::mix_stafford13(0), 0);
    assert_eq!(random_support::mix_stafford13(1), 6238072747940578789);
    assert_eq!(random_support::mix_stafford13(-1), -5417735806833148549);
    let s = random_support::upgrade_seed_to_128bit(42);
    assert_eq!(
        (s.seed_lo(), s.seed_hi()),
        (6720814022939733433, -2851323883594622011)
    );
    let h = random_support::seed_from_hash_of("hello");
    assert_eq!(
        (h.seed_lo(), h.seed_hi()),
        (6719722671305337462, -5084109257958767214)
    );
    let h = random_support::seed_from_hash_of("");
    assert_eq!(
        (h.seed_lo(), h.seed_hi()),
        (-3162216497309240828, -1621285313438006658)
    );
    assert_eq!(
        format!("{}", h),
        "Seed128bit[seedLo=-3162216497309240828, seedHi=-1621285313438006658]"
    );
    // generateUniqueSeed: uniquifier advances, values differ per call
    // (nanoTime part may coincide; uniquifier part must not repeat the
    // same product twice in a row for these constants).
    let a = random_support::generate_unique_seed();
    let b = random_support::generate_unique_seed();
    assert_ne!(a, b);
}

#[test]
fn fork_and_positional_match_reference() {
    let mut r = LegacyRandomSource::new(42);
    let mut forked = r.fork();
    assert_eq!(forked.next_int(), 2040010338);

    let mut r = LegacyRandomSource::new(0);
    r.set_seed(42);
    let factory = {
        // forkPositional consumes a nextLong; construct factory directly
        // via a fresh source seeded so fork yields seed 42 is awkward —
        // instead test the factory type through forkPositional parity
        // string shape, and exact streams via known-seed factories below.
        let mut src = LegacyRandomSource::new(1);
        src.fork_positional()
    };
    let mut sb = String::new();
    factory.parity_config_string(&mut sb);
    assert!(sb.starts_with("LegacyPositionalRandomFactory{") && sb.ends_with('}'));

    // Exact: LegacyPositionalRandomFactory(seed=42).at(1,2,3)
    let f = mcrust::net::minecraft::world::level::levelgen::legacy_random_source__legacy_positional_random_factory::LegacyPositionalRandomFactory::new(42);
    assert_eq!(f.at_xyz(1, 2, 3).next_int(), -862724251);
    assert_eq!(f.from_hash_of_str("hello").next_int(), 1517980579);
    assert_eq!(
        f.from_seed(42).next_int(),
        LegacyRandomSource::new(42).next_int()
    );

    // Exact: XoroshiroPositionalRandomFactory(111,222).fromHashOf("hello")
    let xf = XoroshiroPositionalRandomFactory::new(111, 222);
    assert_eq!(
        xf.from_hash_of_str("hello").next_long(),
        1781412180530648958
    );
    let mut sb = String::new();
    xf.parity_config_string(&mut sb);
    assert_eq!(sb, "seedLo: 111, seedHi: 222");
}

#[test]
fn worldgen_random_delegation_and_count() {
    // Decoration seed derivation vs reference.
    let mut w = WorldgenRandom::new(Box::new(LegacyRandomSource::new(0)));
    let result = w.set_decoration_seed(12345, 3, -2);
    assert_eq!(result, 4047628018012994200);
    assert_eq!(w.next_int(), -1529284029);
    // count: setDecorationSeed does 2 nextLong = 4 next() calls, plus
    // the nextInt above = 5.
    assert_eq!(w.get_count(), 5);

    // Non-legacy delegate: next(bits) takes top bits of nextLong.
    let mut w = WorldgenRandom::new(Box::new(XoroshiroRandomSource::new(42)));
    let mut direct = XoroshiroRandomSource::new(42);
    // nextInt() = next(32) = (int)(nextLong >>> 32)
    assert_eq!(w.next_int(), ((direct.next_long() as u64) >> 32) as i32);
    assert_eq!(w.get_count(), 1);

    // seedSlimeChunk vs reference.
    let mut slime = WorldgenRandom::seed_slime_chunk(3, -2, 12345, 987654321);
    assert_eq!(slime.next_int(), 1652128012);

    // Algorithm enum.
    assert_eq!(Algorithm::values().len(), 2);
    assert_eq!(Algorithm::value_of("XOROSHIRO"), Algorithm::Xoroshiro);
    assert_eq!(Algorithm::Legacy.ordinal(), 0);
    assert_eq!(
        Algorithm::Legacy.new_instance(42).next_int(),
        LegacyRandomSource::new(42).next_int()
    );
    assert_eq!(
        Algorithm::Xoroshiro.new_instance(42).next_int(),
        XoroshiroRandomSource::new(42).next_int()
    );
}

#[test]
fn default_methods_and_bounds() {
    let mut r = LegacyRandomSource::new(42);
    // nextIntBetweenInclusive consumes like nextInt(11) then adds min.
    let mut expect = LegacyRandomSource::new(42);
    assert_eq!(
        r.next_int_between_inclusive(5, 15),
        expect.next_int_bound(11) + 5
    );
    let mut r = LegacyRandomSource::new(42);
    for _ in 0..100 {
        let v = r.next_int_origin_bound(-3, 7);
        assert!((-3..7).contains(&v));
    }
    let mut r = LegacyRandomSource::new(42);
    let t = r.triangle_f64(10.0, 2.0);
    assert!((8.0..12.0).contains(&t));
    // consumeCount default = nextInt calls.
    let mut a = LegacyRandomSource::new(9);
    a.consume_count(5);
    let mut b = LegacyRandomSource::new(9);
    for _ in 0..5 {
        b.next_int();
    }
    assert_eq!(a.next_int(), b.next_int());
    // Bound of 1 always 0; large bound stays in range.
    let mut r = XoroshiroRandomSource::new(3);
    for _ in 0..50 {
        assert_eq!(r.next_int_bound(1), 0);
        let v = r.next_int_bound(i32::MAX);
        assert!((0..i32::MAX).contains(&v));
    }
}

#[test]
#[should_panic(expected = "Bound must be positive")]
fn next_int_bound_zero_panics() {
    LegacyRandomSource::new(0).next_int_bound(0);
}

#[test]
#[should_panic(expected = "Bound must be positive")]
fn xoroshiro_next_int_bound_negative_panics() {
    XoroshiroRandomSource::new(0).next_int_bound(-5);
}

#[test]
#[should_panic(expected = "bound - origin is non positive")]
fn next_int_origin_bound_panics() {
    LegacyRandomSource::new(0).next_int_origin_bound(5, 5);
}
