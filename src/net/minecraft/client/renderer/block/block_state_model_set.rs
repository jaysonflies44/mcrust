//! Partial port of
//! `net/minecraft/client/renderer/block/BlockStateModelSet` plus
//! the model-resolution slice of the OG model bakery it depends
//! on — C5 (workstream B), TESTED_PARTIAL (tests/c5_meshing.rs).
//!
//! OG BlockStateModelSet (decompiled individually 2026-12-30) is
//! just a `Map<BlockState, BlockStateModel>` plus a missing
//! model; all the work happens earlier in the model bakery
//! (blockstate JSON -> Variant dispatch -> cuboid model parent
//! chains -> baked quads). This C5 subset folds that bakery
//! slice into this file as a documented adaptation: it resolves,
//! for each requested block, every blockstate variant key to a
//! list of weighted `VariantChoice`s whose `ResolvedModel` has
//! fully-resolved texture ids per face.
//!
//! OG data facts preserved (verified against the supplied JAR's
//! JSON 2026-12-30):
//! * Blockstate JSON: `{"variants": {"<key>": <variant>|[<variant>...]}}`
//!   where a variant is `{"model": "minecraft:block/<name>",
//!   "x": deg, "y": deg, "weight": n}` (x/y/weight optional,
//!   defaults 0/0/1). Keys are `""` or comma-joined
//!   `name=value` pairs (e.g. `"snowy=false"`, `"axis=y"`).
//! * Model JSON: optional `"parent"` (model id, namespace
//!   optional), `"textures"` map merged child-over-parent, and
//!   `"elements"` inherited from the nearest ancestor that
//!   defines them when the child defines none.
//! * Texture values are either a texture id string (namespace
//!   optional), a `"#ref"` to another texture slot, or an object
//!   `{"sprite": "<id>", "force_translucent": bool}` (glass).
//!   `#ref`s resolve through the merged texture map, following
//!   chains (`#all` -> `#side` -> `block/oak_log` style), and
//!   `force_translucent` propagates from the terminal object.
//! * Element faces: `"texture": "#slot"`, optional `"uv":
//!   [u0,v0,u1,v1]` in 16-space, `"rotation"` degrees,
//!   `"tintindex"`, `"cullface"`. When `"uv"` is absent the OG
//!   default is FaceBakery.defaultFaceUV (decompiled
//!   2026-12-30): down `[from.x, 16-to.z, to.x, 16-from.z]`,
//!   up `[from.x, from.z, to.x, to.z]`,
//!   north `[16-to.x, 16-to.y, 16-from.x, 16-from.y]`,
//!   south `[from.x, 16-to.y, to.x, 16-from.y]`,
//!   west `[from.z, 16-to.y, to.z, 16-from.y]`,
//!   east `[16-to.z, 16-to.y, 16-from.z, 16-from.y]`.
//!
//! G7: display transforms (ItemTransforms; nearest
//! defining model in the parent chain, left-hand contexts
//! fall back to right-hand per the OG deserializer),
//! ambientocclusion flag (nearest defining model, default
//! true) and element shade flag are parsed, and every
//! resolved model is retained by id for held items.
//! J: multipart blockstates expand to synthesized variant
//! keys (when-conditions with `|` alternatives; applies for
//! one key merge when rotations agree — leaf_litter segment
//! 3 stacks two models) and element rotation/rescale is
//! parsed for the mesher (cross plants). Deferred: uvlock,
//! the missing-model fallback, particle material.
//! Unsupported input is an `Err`, never a guess.

use crate::net::minecraft::client::resources::model::cuboid::{
    item_transform::ItemTransform, item_transforms::ItemTransforms,
};
use crate::net::minecraft::core::direction::Direction;
use crate::platform::json::{self, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// One resolved element face: texture id is namespace-stripped
/// (e.g. `"block/dirt"`), uv is `[u0, v0, u1, v1]` in 16-space
/// with a top-left origin (v grows downward in texture space).
#[derive(Clone, Debug, PartialEq)]
pub struct ModelFace {
    pub direction: Direction,
    pub texture: String,
    pub uv: [f32; 4],
    /// Face texture rotation in degrees (0/90/180/270).
    pub rotation: i32,
    /// -1 when the face is not tinted.
    pub tint_index: i32,
    pub cullface: Option<Direction>,
    pub force_translucent: bool,
}

/// Element "rotation" (OG CuboidModelElement.Rotation):
/// origin in 16-space, axis, angle degrees, rescale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElementRotation {
    pub origin: [f32; 3],
    pub axis: Direction,
    pub angle: f32,
    pub rescale: bool,
}

/// One cuboid element, `from`/`to` in 16-space model units.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelElement {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub faces: Vec<ModelFace>,
    /// Element "shade_direction_override" (26.4.1;
    /// legacy "shade" is not read by the OG deserializer).
    pub shade_direction_override: Option<Direction>,
    pub rotation: Option<ElementRotation>,
}

/// A model with parent chain and texture refs fully resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedModel {
    pub elements: Vec<ModelElement>,
    pub ambient_occlusion: bool,
    pub display: ItemTransforms,
}

/// One weighted blockstate variant choice (OG `Variant` +
/// weight from the weighted dispatch).
#[derive(Clone, Debug, PartialEq)]
pub struct VariantChoice {
    pub model: ResolvedModel,
    pub x_rotation: i32,
    pub y_rotation: i32,
    pub weight: i32,
}

/// Resolved models for a set of blocks, keyed by
/// (block name, variant key).
#[derive(Clone, Debug, Default)]
pub struct BlockStateModelSet {
    /// block name -> variant key -> weighted choices, in JSON order.
    variants: BTreeMap<String, BTreeMap<String, Vec<VariantChoice>>>,
    /// G7: every resolved model by id (held-item models
    /// such as block/oak_log, block/grass_block).
    models_by_id: BTreeMap<String, ResolvedModel>,
}

impl BlockStateModelSet {
    /// Build from caller-supplied JSON sources. `blockstate_json`
    /// is keyed by block name (`"grass_block"`), `model_json` by
    /// model id without namespace (`"block/grass_block"`).
    /// A missing blockstate for a requested block, a missing
    /// model in a chain, or malformed JSON is an `Err` naming
    /// the gap (OG would substitute the missing model; that
    /// fallback is deferred, see module docs).
    pub fn from_sources(
        block_names: &[&str],
        blockstate_json: &dyn Fn(&str) -> Option<String>,
        model_json: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Self, String> {
        let mut set = BlockStateModelSet::default();
        let mut model_cache: HashMap<String, ResolvedModel> = HashMap::new();
        for &block_name in block_names {
            let text = blockstate_json(block_name)
                .ok_or_else(|| format!("no blockstate JSON for block '{block_name}'"))?;
            let root = json::parse(&text).map_err(|e| format!("blockstate '{block_name}': {e}"))?;
            if let Some(multipart) = root.get("multipart") {
                let by_key =
                    resolve_multipart(block_name, multipart, model_json, &mut model_cache)?;
                set.variants.insert(block_name.to_owned(), by_key);
                continue;
            }
            let variants = root
                .get("variants")
                .and_then(Value::as_object)
                .ok_or_else(|| format!("blockstate '{block_name}': missing 'variants' object"))?;
            let mut by_key: BTreeMap<String, Vec<VariantChoice>> = BTreeMap::new();
            for (key, value) in variants {
                let choices = match value {
                    Value::Array(items) => items.iter().collect::<Vec<_>>(),
                    single => vec![single],
                };
                if choices.is_empty() {
                    return Err(format!(
                        "blockstate '{block_name}' variant '{key}': empty choice list"
                    ));
                }
                let mut resolved = Vec::with_capacity(choices.len());
                for choice in choices {
                    resolved.push(resolve_variant(
                        block_name,
                        key,
                        choice,
                        model_json,
                        &mut model_cache,
                    )?);
                }
                by_key.insert(key.clone(), resolved);
            }
            set.variants.insert(block_name.to_owned(), by_key);
        }
        set.models_by_id = model_cache.into_iter().collect();
        Ok(set)
    }

    /// Weighted choices for an exact variant key (`""`,
    /// `"axis=y"`, ...), in JSON order.
    /// G7 held-item lookup by model id (`block/oak_log`).
    pub fn model_by_id(&self, model_id: &str) -> Option<&ResolvedModel> {
        self.models_by_id.get(model_id)
    }

    pub fn get(&self, block_name: &str, variant_key: &str) -> Option<&Vec<VariantChoice>> {
        self.variants.get(block_name)?.get(variant_key)
    }

    /// All variant keys known for a block (sorted). The section
    /// compiler uses this to match a state against the keys OG
    /// actually defines (a state's full property list is not
    /// necessarily a key: oak_leaves has distance/persistent/
    /// waterlogged properties but only the `""` variant).
    pub fn variant_keys(&self, block_name: &str) -> Vec<&str> {
        match self.variants.get(block_name) {
            Some(by_key) => by_key.keys().map(String::as_str).collect(),
            None => Vec::new(),
        }
    }

    /// Sorted unique texture ids referenced by any resolved
    /// face, e.g. `"block/dirt"` (namespace stripped).
    pub fn texture_names(&self) -> Vec<String> {
        let mut names = BTreeSet::new();
        for by_key in self.variants.values() {
            for choices in by_key.values() {
                for choice in choices {
                    for element in &choice.model.elements {
                        for face in &element.faces {
                            names.insert(face.texture.clone());
                        }
                    }
                }
            }
        }
        names.into_iter().collect()
    }
}

/// J multipart expansion: each entry {apply, when} where
/// when is a property object with `|` alternatives expands
/// to synthesized variant keys; applies landing on the same
/// key merge into one choice (elements concatenated) when
/// their x/y rotations agree, else Err (never a guess).
fn resolve_multipart(
    block_name: &str,
    multipart: &Value,
    model_json: &dyn Fn(&str) -> Option<String>,
    cache: &mut HashMap<String, ResolvedModel>,
) -> Result<BTreeMap<String, Vec<VariantChoice>>, String> {
    let entries = multipart
        .as_array()
        .ok_or_else(|| format!("blockstate '{block_name}': multipart must be an array"))?;
    let mut by_key: BTreeMap<String, Vec<VariantChoice>> = BTreeMap::new();
    for entry in entries {
        let when = entry.get("when");
        // Expand when-conditions into concrete key list.
        let mut keys: Vec<Vec<(String, String)>> = vec![Vec::new()];
        if let Some(when) = when {
            let object = when.as_object().ok_or_else(|| {
                format!("blockstate '{block_name}': multipart when must be an object")
            })?;
            for (prop, value) in object {
                if prop == "OR" || prop == "AND" {
                    return Err(format!(
                        "blockstate '{block_name}': multipart {prop} conditions unsupported"
                    ));
                }
                let text = value.as_str().ok_or_else(|| {
                    format!("blockstate '{block_name}': multipart when value must be a string")
                })?;
                let mut next = Vec::new();
                for key in &keys {
                    for alternative in text.split('|') {
                        let mut key = key.clone();
                        key.push((prop.clone(), alternative.to_owned()));
                        next.push(key);
                    }
                }
                keys = next;
            }
        }
        let apply = entry
            .get("apply")
            .ok_or_else(|| format!("blockstate '{block_name}': multipart entry missing apply"))?;
        let applies = match apply {
            Value::Array(items) => items.iter().collect::<Vec<_>>(),
            single => vec![single],
        };
        for mut pairs in keys {
            pairs.sort();
            let key = pairs
                .iter()
                .map(|(prop, value)| format!("{prop}={value}"))
                .collect::<Vec<_>>()
                .join(",");
            for choice in &applies {
                let resolved = resolve_variant(block_name, &key, choice, model_json, cache)?;
                let slot = by_key.entry(key.clone()).or_default();
                if slot.is_empty() {
                    slot.push(resolved);
                } else {
                    let existing = &mut slot[0];
                    if existing.x_rotation != resolved.x_rotation
                        || existing.y_rotation != resolved.y_rotation
                    {
                        return Err(format!(
                            "blockstate '{block_name}': multipart applies for '{key}' disagree on rotation"
                        ));
                    }
                    existing.model.elements.extend(resolved.model.elements);
                    existing.model.ambient_occlusion &= resolved.model.ambient_occlusion;
                }
            }
        }
    }
    if by_key.is_empty() {
        return Err(format!(
            "blockstate '{block_name}': multipart produced no variants"
        ));
    }
    Ok(by_key)
}

fn resolve_variant(
    block_name: &str,
    key: &str,
    choice: &Value,
    model_json: &dyn Fn(&str) -> Option<String>,
    cache: &mut HashMap<String, ResolvedModel>,
) -> Result<VariantChoice, String> {
    let model_id = choice.get("model").and_then(Value::as_str).ok_or_else(|| {
        format!("blockstate '{block_name}' variant '{key}': missing 'model' string")
    })?;
    let model_id = strip_namespace(model_id);
    let model = resolve_model(&model_id, model_json, cache, &mut Vec::new())?;
    Ok(VariantChoice {
        model,
        x_rotation: int_field(choice, "x", 0)?,
        y_rotation: int_field(choice, "y", 0)?,
        weight: int_field(choice, "weight", 1)?,
    })
}

/// Strip a leading `namespace:` from an id, if present.
fn strip_namespace(id: &str) -> String {
    match id.split_once(':') {
        Some((_, path)) => path.to_owned(),
        None => id.to_owned(),
    }
}

fn int_field(value: &Value, field: &str, default: i32) -> Result<i32, String> {
    match value.get(field) {
        None => Ok(default),
        Some(Value::Number(n)) if n.fract() == 0.0 => Ok(*n as i32),
        Some(_) => Err(format!("field '{field}' must be an integer")),
    }
}

/// A texture slot value before `#ref` resolution.
#[derive(Clone, Debug)]
enum TextureSlot {
    /// `"#other"` reference to another slot.
    Ref(String),
    /// Terminal texture id + force_translucent flag.
    Sprite { id: String, force_translucent: bool },
}

/// Resolve one model id through its parent chain. `chain` is the
/// ancestor stack, for cycle detection.
fn resolve_model(
    model_id: &str,
    model_json: &dyn Fn(&str) -> Option<String>,
    cache: &mut HashMap<String, ResolvedModel>,
    chain: &mut Vec<String>,
) -> Result<ResolvedModel, String> {
    if let Some(model) = cache.get(model_id) {
        return Ok(model.clone());
    }
    if chain.iter().any(|id| id == model_id) {
        return Err(format!(
            "model parent cycle: {} -> {model_id}",
            chain.join(" -> ")
        ));
    }
    let text =
        model_json(model_id).ok_or_else(|| format!("no model JSON for model '{model_id}'"))?;
    let root = json::parse(&text).map_err(|e| format!("model '{model_id}': {e}"))?;

    // Walk the chain child-first, collecting texture maps and
    // the first (nearest) elements definition.
    let mut texture_maps: Vec<Vec<(String, TextureSlot)>> = Vec::new();
    let mut elements_json: Option<Value> = None;
    let mut ambient_occlusion: Option<bool> = None;
    let mut display_json: Option<Value> = None;
    let mut current_id = model_id.to_owned();
    let mut current = root;
    chain.push(model_id.to_owned());
    loop {
        if let Some(textures) = current.get("textures") {
            let object = textures
                .as_object()
                .ok_or_else(|| format!("model '{current_id}': 'textures' must be an object"))?;
            let mut map = Vec::with_capacity(object.len());
            for (slot, value) in object {
                map.push((slot.clone(), parse_texture_slot(&current_id, slot, value)?));
            }
            texture_maps.push(map);
        }
        if elements_json.is_none() {
            if let Some(elements) = current.get("elements") {
                elements_json = Some(elements.clone());
            }
        }
        if ambient_occlusion.is_none() {
            if let Some(value) = current.get("ambientocclusion") {
                ambient_occlusion = value.as_bool();
            }
        }
        if display_json.is_none() {
            if let Some(display) = current.get("display") {
                display_json = Some(display.clone());
            }
        }
        match current.get("parent") {
            None => break,
            Some(parent) => {
                let parent_id = parent
                    .as_str()
                    .ok_or_else(|| format!("model '{current_id}': 'parent' must be a string"))?;
                let parent_id = strip_namespace(parent_id);
                if chain.iter().any(|id| id == &parent_id) {
                    chain.pop();
                    return Err(format!(
                        "model parent cycle: {} -> {parent_id}",
                        chain.join(" -> ")
                    ));
                }
                let parent_text = model_json(&parent_id).ok_or_else(|| {
                    format!("no model JSON for model '{parent_id}' (parent of '{current_id}')")
                })?;
                current =
                    json::parse(&parent_text).map_err(|e| format!("model '{parent_id}': {e}"))?;
                chain.push(parent_id.clone());
                current_id = parent_id;
            }
        }
    }
    chain.pop();

    // Merge textures: ancestors first, child overrides.
    let mut textures: BTreeMap<String, TextureSlot> = BTreeMap::new();
    for map in texture_maps.iter().rev() {
        for (slot, value) in map {
            textures.insert(slot.clone(), value.clone());
        }
    }

    // OG block/air has no elements (empty model, RenderShape
    // INVISIBLE); a model chain without elements resolves empty.
    let empty: Vec<Value> = Vec::new();
    let elements_array = match &elements_json {
        Some(value) => value
            .as_array()
            .ok_or_else(|| format!("model '{model_id}': 'elements' must be an array"))?,
        None => &empty,
    };
    let mut elements = Vec::with_capacity(elements_array.len());
    for element in elements_array {
        elements.push(resolve_element(model_id, element, &textures)?);
    }
    let model = ResolvedModel {
        elements,
        ambient_occlusion: ambient_occlusion.unwrap_or(true),
        display: parse_display(display_json.as_ref()),
    };
    cache.insert(model_id.to_owned(), model.clone());
    Ok(model)
}

fn parse_texture_slot(model_id: &str, slot: &str, value: &Value) -> Result<TextureSlot, String> {
    match value {
        Value::String(s) => {
            if let Some(reference) = s.strip_prefix('#') {
                Ok(TextureSlot::Ref(reference.to_owned()))
            } else {
                Ok(TextureSlot::Sprite {
                    id: strip_namespace(s),
                    force_translucent: false,
                })
            }
        }
        Value::Object(_) => {
            let sprite = value.get("sprite").and_then(Value::as_str).ok_or_else(|| {
                format!("model '{model_id}' texture '{slot}': object form needs 'sprite'")
            })?;
            let force_translucent = value
                .get("force_translucent")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if let Some(reference) = sprite.strip_prefix('#') {
                // Not present in the starter set; treat a #ref
                // sprite as a ref, keeping the flag if set by
                // wrapping it back as a terminal only when the
                // flag is false. With the flag set we cannot
                // represent it yet — say so.
                if force_translucent {
                    return Err(format!(
                        "model '{model_id}' texture '{slot}': force_translucent on a #ref sprite is not supported yet"
                    ));
                }
                Ok(TextureSlot::Ref(reference.to_owned()))
            } else {
                Ok(TextureSlot::Sprite {
                    id: strip_namespace(sprite),
                    force_translucent,
                })
            }
        }
        _ => Err(format!(
            "model '{model_id}' texture '{slot}': must be a string or object"
        )),
    }
}

/// Follow `#ref` chains in the merged texture map to a terminal
/// sprite. `start` is the slot name without '#'.
fn resolve_texture_ref(
    model_id: &str,
    start: &str,
    textures: &BTreeMap<String, TextureSlot>,
) -> Result<(String, bool), String> {
    let mut slot = start.to_owned();
    let mut seen: Vec<String> = Vec::new();
    loop {
        if seen.contains(&slot) {
            return Err(format!(
                "model '{model_id}': texture reference cycle at '#{slot}'"
            ));
        }
        seen.push(slot.clone());
        match textures.get(&slot) {
            None => {
                return Err(format!(
                    "model '{model_id}': unresolved texture reference '#{slot}'"
                ))
            }
            Some(TextureSlot::Ref(next)) => slot = next.clone(),
            Some(TextureSlot::Sprite {
                id,
                force_translucent,
            }) => return Ok((id.clone(), *force_translucent)),
        }
    }
}

fn resolve_element(
    model_id: &str,
    element: &Value,
    textures: &BTreeMap<String, TextureSlot>,
) -> Result<ModelElement, String> {
    let from = vec3_field(model_id, element, "from")?;
    let to = vec3_field(model_id, element, "to")?;
    let faces_object = element
        .get("faces")
        .and_then(Value::as_object)
        .ok_or_else(|| format!("model '{model_id}': element missing 'faces' object"))?;
    // Emit faces in OG Direction order regardless of JSON order,
    // so meshing order is deterministic.
    let mut faces = Vec::with_capacity(faces_object.len());
    for direction in Direction::VALUES {
        let Some(face) = faces_object
            .iter()
            .rev()
            .find(|(name, _)| name == direction.get_name())
            .map(|(_, value)| value)
        else {
            continue;
        };
        faces.push(resolve_face(model_id, direction, face, from, to, textures)?);
    }
    for (name, _) in faces_object {
        if Direction::by_name(name).is_none() {
            return Err(format!(
                "model '{model_id}': unknown face direction '{name}'"
            ));
        }
    }
    let shade_direction_override = match element.get("shade_direction_override") {
        None => None,
        Some(value) => Some(
            value
                .as_str()
                .and_then(Direction::by_name)
                .ok_or_else(|| format!("model '{model_id}': unknown shade direction override"))?,
        ),
    };
    let rotation = match element.get("rotation") {
        None => None,
        Some(value) => {
            let axis_name = value
                .get("axis")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("model '{model_id}': element rotation missing axis"))?;
            let axis = match axis_name {
                "x" => Direction::East,
                "y" => Direction::Up,
                "z" => Direction::South,
                other => return Err(format!("model '{model_id}': element rotation axis {other}")),
            };
            Some(ElementRotation {
                origin: json_vec3(value.get("origin"), [8.0, 8.0, 8.0]),
                axis,
                angle: value
                    .get("angle")
                    .and_then(number)
                    .ok_or_else(|| format!("model '{model_id}': element rotation missing angle"))?,
                rescale: value
                    .get("rescale")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            })
        }
    };
    Ok(ModelElement {
        from,
        to,
        faces,
        shade_direction_override,
        rotation,
    })
}

fn json_vec3(value: Option<&Value>, default: [f32; 3]) -> [f32; 3] {
    let Some(items) = value.and_then(Value::as_array) else {
        return default;
    };
    if items.len() != 3 {
        return default;
    }
    [
        number(&items[0]).unwrap_or(default[0]),
        number(&items[1]).unwrap_or(default[1]),
        number(&items[2]).unwrap_or(default[2]),
    ]
}

fn parse_item_transform(value: Option<&Value>) -> Option<ItemTransform> {
    let value = value?;
    Some(ItemTransform::from_json_values(
        json_vec3(value.get("rotation"), [0.0, 0.0, 0.0]),
        json_vec3(value.get("translation"), [0.0, 0.0, 0.0]),
        json_vec3(value.get("scale"), [1.0, 1.0, 1.0]),
    ))
}

/// ItemTransforms deserializer subset: missing left-hand
/// contexts fall back to the right-hand transform.
fn parse_display(display: Option<&Value>) -> ItemTransforms {
    let Some(display) = display else {
        return ItemTransforms::NO_TRANSFORMS;
    };
    let get = |name: &str| parse_item_transform(display.get(name));
    let third_right = get("thirdperson_righthand").unwrap_or(ItemTransform::NO_TRANSFORM);
    let first_right = get("firstperson_righthand").unwrap_or(ItemTransform::NO_TRANSFORM);
    ItemTransforms {
        third_person_left_hand: get("thirdperson_lefthand").unwrap_or(third_right),
        third_person_right_hand: third_right,
        first_person_left_hand: get("firstperson_lefthand").unwrap_or(first_right),
        first_person_right_hand: first_right,
        head: get("head").unwrap_or(ItemTransform::NO_TRANSFORM),
        gui: get("gui").unwrap_or(ItemTransform::NO_TRANSFORM),
        ground: get("ground").unwrap_or(ItemTransform::NO_TRANSFORM),
        fixed: get("fixed").unwrap_or(ItemTransform::NO_TRANSFORM),
        fixed_from_bottom: get("on_shelf").unwrap_or(ItemTransform::NO_TRANSFORM),
    }
}

fn vec3_field(model_id: &str, element: &Value, field: &str) -> Result<[f32; 3], String> {
    let array = element
        .get(field)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("model '{model_id}': element missing '{field}' array"))?;
    if array.len() != 3 {
        return Err(format!(
            "model '{model_id}': element '{field}' must have 3 numbers"
        ));
    }
    let mut out = [0.0f32; 3];
    for (i, value) in array.iter().enumerate() {
        out[i] = number(value)
            .ok_or_else(|| format!("model '{model_id}': element '{field}' must be numbers"))?;
    }
    Ok(out)
}

fn number(value: &Value) -> Option<f32> {
    match value {
        Value::Number(n) => Some(*n as f32),
        _ => None,
    }
}

fn resolve_face(
    model_id: &str,
    direction: Direction,
    face: &Value,
    from: [f32; 3],
    to: [f32; 3],
    textures: &BTreeMap<String, TextureSlot>,
) -> Result<ModelFace, String> {
    let texture_ref = face.get("texture").and_then(Value::as_str).ok_or_else(|| {
        format!(
            "model '{model_id}': face '{}' missing 'texture'",
            direction.get_name()
        )
    })?;
    let (texture, force_translucent) = match texture_ref.strip_prefix('#') {
        Some(slot) => resolve_texture_ref(model_id, slot, textures)?,
        None => (strip_namespace(texture_ref), false),
    };
    let uv = match face.get("uv") {
        None => default_face_uv(from, to, direction),
        Some(value) => {
            let array = value.as_array().ok_or_else(|| {
                format!(
                    "model '{model_id}': face '{}' uv must be an array",
                    direction.get_name()
                )
            })?;
            if array.len() != 4 {
                return Err(format!(
                    "model '{model_id}': face '{}' uv must have 4 numbers",
                    direction.get_name()
                ));
            }
            let mut uv = [0.0f32; 4];
            for (i, item) in array.iter().enumerate() {
                uv[i] = number(item).ok_or_else(|| {
                    format!(
                        "model '{model_id}': face '{}' uv must be numbers",
                        direction.get_name()
                    )
                })?;
            }
            uv
        }
    };
    let cullface = match face.get("cullface") {
        None => None,
        Some(value) => {
            let name = value.as_str().ok_or_else(|| {
                format!(
                    "model '{model_id}': face '{}' cullface must be a string",
                    direction.get_name()
                )
            })?;
            Some(Direction::by_name(name).ok_or_else(|| {
                format!("model '{model_id}': unknown cullface direction '{name}'")
            })?)
        }
    };
    Ok(ModelFace {
        direction,
        texture,
        uv,
        rotation: int_field(face, "rotation", 0)?,
        tint_index: int_field(face, "tintindex", -1)?,
        cullface,
        force_translucent,
    })
}

/// OG `FaceBakery.defaultFaceUV(from, to, facing)` — see module
/// docs for the decompiled formulas.
fn default_face_uv(from: [f32; 3], to: [f32; 3], facing: Direction) -> [f32; 4] {
    match facing {
        Direction::Down => [from[0], 16.0 - to[2], to[0], 16.0 - from[2]],
        Direction::Up => [from[0], from[2], to[0], to[2]],
        Direction::North => [16.0 - to[0], 16.0 - to[1], 16.0 - from[0], 16.0 - from[1]],
        Direction::South => [from[0], 16.0 - to[1], to[0], 16.0 - from[1]],
        Direction::West => [from[2], 16.0 - to[1], to[2], 16.0 - from[1]],
        Direction::East => [16.0 - to[2], 16.0 - to[1], 16.0 - from[2], 16.0 - from[1]],
    }
}
