//! Port of `net/minecraft/world/level/chunk/DataLayer` — C4,
//! TESTED_PARTIAL.
//!
//! Decompiled individually + bytecode-checked 2026-12-30. Nibble
//! storage for one 16x16x16 section: LAYER_COUNT=16,
//! LAYER_SIZE=128, SIZE=2048 bytes, index = y<<8 | z<<4 | x,
//! byte = index>>1, nibble = index&1 (low nibble first). A null
//! backing array means every cell reads `defaultValue`
//! (isDefinitelyHomogenous); getData() materialises it, filling
//! with packFilled(defaultValue) when nonzero. fill() drops the
//! array and sets the default. The byte[] constructor throws
//! IllegalArgumentException("DataLayer should be 2048 bytes not:
//! N") for other lengths (DevUtil.pauseInIde wrapper not ported).

pub const LAYER_COUNT: i32 = 16;
pub const LAYER_SIZE: i32 = 128;
pub const SIZE: i32 = 2048;
const NIBBLE_SIZE: i32 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataLayer {
    data: Option<Vec<u8>>,
    default_value: i32,
}

impl Default for DataLayer {
    fn default() -> Self {
        Self::new()
    }
}

impl DataLayer {
    pub fn new() -> Self {
        Self::with_default_value(0)
    }

    pub fn with_default_value(default_value: i32) -> Self {
        Self {
            data: None,
            default_value,
        }
    }

    pub fn from_data(data: Vec<u8>) -> Self {
        if data.len() != SIZE as usize {
            panic!(
                "IllegalArgumentException: DataLayer should be 2048 bytes not: {}",
                data.len()
            );
        }
        Self {
            data: Some(data),
            default_value: 0,
        }
    }

    pub fn get(&self, x: i32, y: i32, z: i32) -> i32 {
        self.get_at(Self::index(x, y, z))
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32, val: i32) {
        self.set_at(Self::index(x, y, z), val);
    }

    fn index(x: i32, y: i32, z: i32) -> i32 {
        y << 8 | z << 4 | x
    }

    fn get_at(&self, index: i32) -> i32 {
        match &self.data {
            None => self.default_value,
            Some(data) => {
                let position = (index >> 1) as usize;
                let nibble = index & 1;
                (data[position] as i32) >> (NIBBLE_SIZE * nibble) & 15
            }
        }
    }

    fn set_at(&mut self, index: i32, val: i32) {
        let position = (index >> 1) as usize;
        let nibble = index & 1;
        let mask = !(15 << (NIBBLE_SIZE * nibble));
        let value_to_set = (val & 15) << (NIBBLE_SIZE * nibble);
        let data = self.get_data();
        data[position] = ((data[position] as i32 & mask) | value_to_set) as u8;
    }

    pub fn fill(&mut self, value: i32) {
        self.default_value = value;
        self.data = None;
    }

    fn pack_filled(value: i32) -> u8 {
        let mut packed = value as u8;
        let mut i = 4;
        while i < 8 {
            packed |= (value << i) as u8;
            i += 4;
        }
        packed
    }

    pub fn get_data(&mut self) -> &mut [u8] {
        if self.data.is_none() {
            let mut data = vec![0u8; SIZE as usize];
            if self.default_value != 0 {
                data.fill(Self::pack_filled(self.default_value));
            }
            self.data = Some(data);
        }
        self.data.as_mut().expect("data materialised")
    }

    /// Backing bytes without materialising (None = homogeneous
    /// default). Adaptation for C5 meshing / C9 save; OG getData()
    /// always materialises.
    pub fn data_if_present(&self) -> Option<&[u8]> {
        self.data.as_deref()
    }

    pub fn default_value(&self) -> i32 {
        self.default_value
    }

    pub fn copy(&self) -> DataLayer {
        match &self.data {
            None => DataLayer::with_default_value(self.default_value),
            Some(data) => DataLayer::from_data(data.clone()),
        }
    }

    pub fn is_definitely_homogenous(&self) -> bool {
        self.data.is_none()
    }

    pub fn is_definitely_filled_with(&self, value: i32) -> bool {
        self.data.is_none() && self.default_value == value
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_none() && self.default_value == 0
    }

    /// OG layerToString(layer): first 256 nibbles (the layer
    /// argument is unused in OG — preserved).
    pub fn layer_to_string(&self, _layer: i32) -> String {
        let mut out = String::new();
        for i in 0..256 {
            out.push_str(&format!("{:x}", self.get_at(i)));
            if i & 15 == 15 {
                out.push('\n');
            }
        }
        out
    }
}

impl std::fmt::Display for DataLayer {
    /// OG toString: 4096 hex nibbles, newline every 16, blank line
    /// every 256.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in 0..4096 {
            write!(f, "{:x}", self.get_at(i))?;
            if i & 15 == 15 {
                writeln!(f)?;
            }
            if i & 0xFF == 255 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}
