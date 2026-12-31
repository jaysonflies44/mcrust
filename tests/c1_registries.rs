//! C1 tests: registries + starter blocks/items + block states.
//! Expected values are traced to decompiled OG 26.4.1 classes and
//! bytecode/JAR cross-checks (tools/gen_c1_registry_order.py,
//! tools/evidence_c1.py) — transcription-derived, not a Java oracle.

use mcrust::net::minecraft::core::direction::Axis;
use mcrust::net::minecraft::core::mapped_registry::MappedRegistry;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::core::registries::registries;
use mcrust::net::minecraft::resources::identifier::Identifier;
use mcrust::net::minecraft::resources::resource_key::ResourceKey;
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::item::items;
use mcrust::net::minecraft::world::level::block::block::{BlockKind, RenderShape};
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::block::state::block_behaviour::{
    StatePredicateKind, ValidSpawnPredicate,
};
use mcrust::net::minecraft::world::level::block::state::properties::note_block_instrument::NoteBlockInstrument;
use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use mcrust::net::minecraft::world::level::material::map_color;
use mcrust::net::minecraft::world::level::material::push_reaction::PushReaction;

fn boot() -> BuiltInRegistries {
    BuiltInRegistries::bootstrap()
}

#[test]
fn registry_sizes_and_starter_ids_match_og_order() {
    let reg = boot();
    assert_eq!(reg.block.size(), 1311);
    assert_eq!(reg.item.size(), 1686);
    let starter_blocks = [
        ("air", blocks::AIR),
        ("stone", blocks::STONE),
        ("grass_block", blocks::GRASS_BLOCK),
        ("dirt", blocks::DIRT),
        ("cobblestone", blocks::COBBLESTONE),
        ("oak_planks", blocks::OAK_PLANKS),
        ("bedrock", blocks::BEDROCK),
        ("sand", blocks::SAND),
        ("oak_log", blocks::OAK_LOG),
        ("oak_leaves", blocks::OAK_LEAVES),
        ("glass", blocks::GLASS),
    ];
    for (name, id) in starter_blocks {
        assert_eq!(
            reg.block
                .get_id_by_identifier(&Identifier::with_default_namespace(name)),
            id,
            "block {name}"
        );
        assert_eq!(
            reg.block.get_key_by_id(id).unwrap().get_path(),
            name,
            "block id {id}"
        );
        assert!(reg.block_by_name(name).is_some(), "{name} defined");
        assert!(!reg.block.is_reserved(id));
    }
    let starter_items = [
        ("air", items::AIR),
        ("stone", items::STONE),
        ("grass_block", items::GRASS_BLOCK),
        ("dirt", items::DIRT),
        ("cobblestone", items::COBBLESTONE),
        ("oak_planks", items::OAK_PLANKS),
        ("bedrock", items::BEDROCK),
        ("sand", items::SAND),
        ("oak_log", items::OAK_LOG),
        ("oak_leaves", items::OAK_LEAVES),
        ("glass", items::GLASS),
    ];
    for (name, id) in starter_items {
        assert_eq!(
            reg.item
                .get_id_by_identifier(&Identifier::with_default_namespace(name)),
            id,
            "item {name}"
        );
        assert!(reg.item_by_name(name).is_some(), "{name} item defined");
    }
    // Non-starter entries are reserved: name/id present, no definition.
    let granite = Identifier::with_default_namespace("granite");
    assert_eq!(reg.block.get_id_by_identifier(&granite), 2);
    assert!(reg.block.is_reserved(2));
    assert!(reg.block_by_name("granite").is_none());
    assert_eq!(reg.default_block().registry_id(), 0);
    assert_eq!(reg.default_item().registry_id(), 0);
}

#[test]
fn starter_block_properties_match_og() {
    let reg = boot();
    let air = reg.block_by_name("air").unwrap();
    assert_eq!(air.kind(), BlockKind::Air);
    assert!(air.is_air());
    assert!(air.properties().replaceable);
    assert!(!air.properties().has_collision);
    assert!(!air.properties().can_occlude);
    assert_eq!(air.get_loot_table(), None);
    assert_eq!(air.get_render_shape(), RenderShape::Invisible);
    assert_eq!(air.get_description_id(), "block.minecraft.air");

    let stone = reg.block_by_name("stone").unwrap();
    assert_eq!(stone.default_destroy_time(), 1.5);
    assert_eq!(stone.get_explosion_resistance(), 6.0);
    assert!(stone.properties().requires_correct_tool_for_drops);
    assert_eq!(stone.properties().instrument, NoteBlockInstrument::Basedrum);
    assert_eq!(
        stone.properties().map_color_for_values(&[]),
        map_color::STONE
    );
    assert_eq!(
        stone
            .properties()
            .block_sound_set
            .as_ref()
            .unwrap()
            .get_path(),
        "stone"
    );
    assert_eq!(
        stone.get_loot_table().unwrap().to_string(),
        "minecraft:blocks/stone"
    );
    // Defaults not overridden by the OG chain.
    assert_eq!(stone.properties().friction, 0.6);
    assert_eq!(stone.properties().speed_factor, 1.0);
    assert_eq!(stone.properties().jump_factor, 1.0);
    assert_eq!(stone.properties().light_emission, 0);
    assert_eq!(stone.properties().push_reaction, PushReaction::PushPull);
    assert!(stone.properties().has_collision);
    assert!(stone.properties().can_occlude);

    let grass = reg.block_by_name("grass_block").unwrap();
    assert_eq!(grass.default_destroy_time(), 0.6);
    assert_eq!(grass.get_explosion_resistance(), 0.6);
    assert!(grass.properties().is_randomly_ticking);
    assert_eq!(
        grass
            .properties()
            .block_sound_set
            .as_ref()
            .unwrap()
            .get_path(),
        "grass"
    );
    assert_eq!(
        grass.properties().map_color_for_values(&[]),
        map_color::GRASS
    );

    let dirt = reg.block_by_name("dirt").unwrap();
    assert_eq!(dirt.default_destroy_time(), 0.5);
    assert_eq!(
        dirt.properties()
            .block_sound_set
            .as_ref()
            .unwrap()
            .get_path(),
        "gravel"
    );

    let cobble = reg.block_by_name("cobblestone").unwrap();
    assert_eq!(cobble.default_destroy_time(), 2.0);
    assert_eq!(cobble.get_explosion_resistance(), 6.0);
    assert!(cobble.properties().requires_correct_tool_for_drops);

    let planks = reg.block_by_name("oak_planks").unwrap();
    assert_eq!(planks.default_destroy_time(), 2.0);
    assert_eq!(planks.get_explosion_resistance(), 3.0);
    assert!(planks.properties().ignited_by_lava);
    assert_eq!(planks.properties().instrument, NoteBlockInstrument::Bass);
    assert_eq!(
        planks.properties().map_color_for_values(&[]),
        map_color::WOOD
    );

    let bedrock = reg.block_by_name("bedrock").unwrap();
    assert_eq!(bedrock.default_destroy_time(), -1.0);
    assert_eq!(bedrock.get_explosion_resistance(), 3600000.0);
    assert_eq!(bedrock.get_loot_table(), None);
    assert_eq!(
        bedrock.properties().is_valid_spawn,
        ValidSpawnPredicate::Never
    );

    let sand = reg.block_by_name("sand").unwrap();
    assert_eq!(sand.kind(), BlockKind::FallingSand);
    assert_eq!(sand.dust_color(), Some(14406560));
    assert_eq!(sand.default_destroy_time(), 0.5);
    assert_eq!(sand.properties().instrument, NoteBlockInstrument::Snare);
    assert_eq!(sand.properties().map_color_for_values(&[]), map_color::SAND);

    let log = reg.block_by_name("oak_log").unwrap();
    assert_eq!(log.default_destroy_time(), 2.0);
    assert!(log.properties().ignited_by_lava);
    // logProperties: axis Y -> WOOD (top), else PODZOL (side).
    assert_eq!(
        log.properties()
            .map_color_for_values(&[PropertyValue::Axis(Axis::Y)]),
        map_color::WOOD
    );
    assert_eq!(
        log.properties()
            .map_color_for_values(&[PropertyValue::Axis(Axis::X)]),
        map_color::PODZOL
    );

    let leaves = reg.block_by_name("oak_leaves").unwrap();
    assert_eq!(leaves.default_destroy_time(), 0.2);
    assert!(leaves.properties().is_randomly_ticking);
    assert!(!leaves.properties().can_occlude);
    assert!(leaves.properties().ignited_by_lava);
    assert_eq!(leaves.properties().push_reaction, PushReaction::Popped);
    assert_eq!(
        leaves.properties().is_valid_spawn,
        ValidSpawnPredicate::OcelotOrParrot
    );
    assert_eq!(
        leaves.properties().is_suffocating,
        StatePredicateKind::Never
    );
    assert_eq!(
        leaves.properties().is_redstone_conductor,
        StatePredicateKind::Never
    );
    assert_eq!(leaves.leaves_particle_chance(), Some(0.01));
    assert_eq!(leaves.get_light_dampening(), 1);
    assert_eq!(
        leaves.properties().map_color_for_values(&[]),
        map_color::PLANT
    );

    let glass = reg.block_by_name("glass").unwrap();
    assert_eq!(glass.kind(), BlockKind::Transparent);
    assert_eq!(glass.default_destroy_time(), 0.3);
    assert!(!glass.properties().can_occlude);
    assert!(glass.propagates_skylight_down());
    assert_eq!(glass.get_light_dampening(), 0);
    assert_eq!(glass.properties().instrument, NoteBlockInstrument::Hat);
    // No mapColor call in OG chain: default NONE.
    assert_eq!(
        glass.properties().map_color_for_values(&[]),
        map_color::NONE
    );
    assert_eq!(
        glass
            .properties()
            .block_sound_set
            .as_ref()
            .unwrap()
            .get_path(),
        "glass"
    );
}

#[test]
fn default_states_and_state_properties_match_og() {
    let reg = boot();
    // Singleton blocks: one state, no properties.
    for name in [
        "air",
        "stone",
        "dirt",
        "cobblestone",
        "oak_planks",
        "bedrock",
        "sand",
        "glass",
    ] {
        let block = reg.block_by_name(name).unwrap();
        assert!(block.get_state_definition().is_singleton_state(), "{name}");
        assert_eq!(block.get_state_definition().state_count(), 1);
        assert_eq!(block.default_block_state().state_index(), 0);
    }
    // Grass: snowy=false default, 2 states, Boolean order [true,false]
    // so state 0 is snowy=true, default index is 1.
    let grass = reg.block_by_name("grass_block").unwrap();
    assert_eq!(grass.get_state_definition().state_count(), 2);
    let default = grass.default_block_state();
    assert_eq!(
        grass.get_value(&default, "snowy"),
        PropertyValue::Boolean(false)
    );
    assert_eq!(default.state_index(), 1);
    let snowy = grass.set_value(&default, "snowy", PropertyValue::Boolean(true));
    assert_eq!(snowy.state_index(), 0);
    assert_eq!(
        grass.state_to_string(&snowy),
        "minecraft:grass_block[snowy=true]"
    );
    assert_eq!(
        grass.cycle(&default, "snowy").state_index(),
        snowy.state_index()
    );

    // Oak log: axis x/y/z, default y (index 1).
    let log = reg.block_by_name("oak_log").unwrap();
    assert_eq!(log.get_state_definition().state_count(), 3);
    let axis_values: Vec<String> = log
        .get_state_definition()
        .get_property("axis")
        .unwrap()
        .get_possible_values()
        .iter()
        .map(|v| v.serialized_name())
        .collect();
    assert_eq!(axis_values, ["x", "y", "z"]);
    let default = log.default_block_state();
    assert_eq!(
        log.get_value(&default, "axis"),
        PropertyValue::Axis(Axis::Y)
    );
    assert_eq!(default.state_index(), 1);
    assert_eq!(
        log.set_value(&default, "axis", PropertyValue::Axis(Axis::X))
            .state_index(),
        0
    );
    assert_eq!(
        log.set_value(&default, "axis", PropertyValue::Axis(Axis::Z))
            .state_index(),
        2
    );

    // Oak leaves: distance 1..=7, persistent, waterlogged;
    // 7*2*2 = 28 states, default distance=7/persistent=false/
    // waterlogged=false. Sorted property order: distance, persistent,
    // waterlogged; Boolean order [true,false], last varies fastest:
    // index = ((7-1)*2 + 1)*2 + 1 = 27.
    let leaves = reg.block_by_name("oak_leaves").unwrap();
    assert_eq!(leaves.get_state_definition().state_count(), 28);
    let names: Vec<&str> = leaves
        .get_state_definition()
        .get_properties()
        .iter()
        .map(|p| p.get_name())
        .collect();
    assert_eq!(names, ["distance", "persistent", "waterlogged"]);
    let default = leaves.default_block_state();
    assert_eq!(
        leaves.get_value(&default, "distance"),
        PropertyValue::Integer(7)
    );
    assert_eq!(
        leaves.get_value(&default, "persistent"),
        PropertyValue::Boolean(false)
    );
    assert_eq!(
        leaves.get_value(&default, "waterlogged"),
        PropertyValue::Boolean(false)
    );
    assert_eq!(default.state_index(), 27);
}

#[test]
#[should_panic(expected = "Cannot set property axis to 9 on minecraft:oak_log")]
fn set_value_rejects_disallowed_value() {
    let reg = boot();
    let log = reg.block_by_name("oak_log").unwrap();
    let default = log.default_block_state();
    let _ = log.set_value(&default, "axis", PropertyValue::Integer(9));
}

#[test]
#[should_panic(expected = "Cannot get property axis as it does not exist in minecraft:stone")]
fn get_value_rejects_unknown_property() {
    let reg = boot();
    let stone = reg.block_by_name("stone").unwrap();
    let _ = stone.get_value(&stone.default_block_state(), "axis");
}

#[test]
fn starter_items_match_og() {
    let reg = boot();
    let air = reg.item_by_name("air").unwrap();
    assert!(!air.is_block_item());
    assert_eq!(air.get_description_id(), "block.minecraft.air");
    assert_eq!(air.get_max_stack_size(), 64);

    for (name, block_id) in [
        ("stone", blocks::STONE),
        ("grass_block", blocks::GRASS_BLOCK),
        ("dirt", blocks::DIRT),
        ("cobblestone", blocks::COBBLESTONE),
        ("oak_planks", blocks::OAK_PLANKS),
        ("bedrock", blocks::BEDROCK),
        ("sand", blocks::SAND),
        ("oak_log", blocks::OAK_LOG),
        ("oak_leaves", blocks::OAK_LEAVES),
        ("glass", blocks::GLASS),
    ] {
        let item = reg.item_by_name(name).unwrap();
        assert!(item.is_block_item(), "{name}");
        assert_eq!(item.block_id(), Some(block_id), "{name}");
        assert_eq!(item.get_description_id(), format!("block.minecraft.{name}"));
        assert_eq!(item.get_max_stack_size(), 64);
    }
    assert!(
        reg.item_by_name("oak_planks")
            .unwrap()
            .properties()
            .cooking_fuel
    );
    assert!(
        reg.item_by_name("oak_log")
            .unwrap()
            .properties()
            .cooking_fuel
    );
    assert!(
        reg.item_by_name("oak_leaves")
            .unwrap()
            .properties()
            .compostable
    );
    assert!(!reg.item_by_name("stone").unwrap().properties().cooking_fuel);
}

#[test]
fn identifier_and_resource_key_semantics() {
    assert_eq!(Identifier::parse("stone").to_string(), "minecraft:stone");
    assert_eq!(Identifier::parse(":stone").to_string(), "minecraft:stone");
    assert_eq!(Identifier::parse("foo:bar/baz").get_namespace(), "foo");
    assert!(Identifier::try_parse("Stone").is_none());
    assert!(Identifier::try_parse("foo:Bar").is_none());
    assert!(Identifier::try_build("..", "x").is_none());
    assert_eq!(
        Identifier::parse("minecraft:stone").to_short_string(),
        "stone"
    );
    assert_eq!(Identifier::parse("foo:bar").to_language_key(), "foo.bar");
    // compareTo: path first, then namespace.
    assert!(Identifier::parse("zzz:aaa") < Identifier::parse("aaa:bbb"));

    let block_key = ResourceKey::create(
        &registries::block(),
        Identifier::with_default_namespace("stone"),
    );
    assert_eq!(
        block_key.to_string(),
        "ResourceKey[minecraft:block / minecraft:stone]"
    );
    assert!(block_key.is_for(&registries::block()));
    assert!(!block_key.is_for(&registries::item()));
    assert_eq!(
        block_key.registry_key().identifier().to_string(),
        "minecraft:block"
    );
    assert_eq!(
        registries::root_registry_name().to_string(),
        "minecraft:root"
    );
}

#[test]
#[should_panic(expected = "Non [a-z0-9/._-] character in path of location: minecraft:Stone")]
fn identifier_parse_panics_like_og() {
    let _ = Identifier::parse("Stone");
}

#[test]
fn mapped_registry_duplicate_and_freeze_semantics() {
    let mut reg: MappedRegistry<i32> = MappedRegistry::new(registries::block());
    let key = |name: &str| {
        ResourceKey::create(
            &registries::block(),
            Identifier::with_default_namespace(name),
        )
    };
    assert_eq!(reg.register(key("a"), 10).id(), 0);
    assert_eq!(reg.register(key("b"), 20).id(), 1);
    assert_eq!(reg.by_id_value(1), Some(&20));
    assert_eq!(reg.by_id_value(2), None);
    assert_eq!(reg.by_id_value(-1), None);
    assert_eq!(reg.get_id(&key("missing")), -1);
    reg.freeze();
    reg.freeze(); // idempotent
    assert!(reg.is_frozen());
}

#[test]
#[should_panic(expected = "Adding duplicate key")]
fn mapped_registry_rejects_duplicate() {
    let mut reg: MappedRegistry<i32> = MappedRegistry::new(registries::block());
    let key = ResourceKey::create(
        &registries::block(),
        Identifier::with_default_namespace("a"),
    );
    reg.register(key.clone(), 1);
    reg.register(key, 2);
}

#[test]
#[should_panic(expected = "Registry is already frozen")]
fn mapped_registry_rejects_register_after_freeze() {
    let mut reg: MappedRegistry<i32> = MappedRegistry::new(registries::block());
    reg.freeze();
    reg.register(
        ResourceKey::create(
            &registries::block(),
            Identifier::with_default_namespace("a"),
        ),
        1,
    );
}

#[test]
#[should_panic(expected = "Unbound values in registry")]
fn freeze_rejects_reserved_entries_like_og_unbound() {
    let mut reg = boot();
    reg.block.freeze();
}

#[test]
fn item_stack_basics_match_og() {
    let mut stack = ItemStack::new(items::STONE, 10);
    assert!(!stack.is_empty());
    assert_eq!(stack.get_count(), 10);
    let split = stack.split(4);
    assert_eq!(split.get_count(), 4);
    assert_eq!(stack.get_count(), 6);
    stack.grow(2);
    assert_eq!(stack.get_count(), 8);
    stack.shrink(3);
    assert_eq!(stack.get_count(), 5);
    assert_eq!(stack.copy_with_count(64).get_count(), 64);
    // Empty semantics: air or count <= 0; getCount reports 0.
    assert!(ItemStack::EMPTY.is_empty());
    assert!(ItemStack::new(items::AIR, 5).is_empty());
    assert_eq!(ItemStack::new(items::AIR, 5).get_count(), 0);
    assert_eq!(ItemStack::EMPTY.copy_with_count(3), ItemStack::EMPTY);
    let mut cleared = ItemStack::new(items::DIRT, 2);
    assert_eq!(cleared.copy_and_clear().get_count(), 2);
    assert!(cleared.is_empty());
    assert!(ItemStack::matches(
        &ItemStack::new(items::SAND, 3),
        &ItemStack::new(items::SAND, 3)
    ));
    assert!(!ItemStack::matches(
        &ItemStack::new(items::SAND, 3),
        &ItemStack::new(items::SAND, 4)
    ));
}
