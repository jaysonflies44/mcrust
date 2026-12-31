//! Port of `net/minecraft/util/SimpleBitStorage` — C2, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30
//! (tools/evidence_c2.py verifies the 192-entry MAGIC table against
//! the decompiled source and constant pool, and that the magic
//! cellIndex division equals index/valuesPerLong for bits 1..32).
//! Packing: valuesPerLong = 64/bits (entries never span longs; the
//! tail bits of each long are unused), entry i at bit offset
//! (i % valuesPerLong) * bits within long i / valuesPerLong,
//! mask = (1<<bits)-1. Constructor validates bits in [1,32] and raw
//! data length == ceil(size/valuesPerLong), else
//! InitializationException with OG message.

use super::bit_storage::{validate_inclusive_between, BitStorage, BitStorageImpl};

/// `SimpleBitStorage.InitializationException` (RuntimeException).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitializationException(pub String);

impl std::fmt::Display for InitializationException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for InitializationException {}

const MAGIC: [i32; 192] = [
    -1,
    -1,
    0,
    -2147483648,
    0,
    0,
    1431655765,
    1431655765,
    0,
    -2147483648,
    0,
    1,
    858993459,
    858993459,
    0,
    715827882,
    715827882,
    0,
    613566756,
    613566756,
    0,
    -2147483648,
    0,
    2,
    477218588,
    477218588,
    0,
    429496729,
    429496729,
    0,
    390451572,
    390451572,
    0,
    357913941,
    357913941,
    0,
    330382099,
    330382099,
    0,
    306783378,
    306783378,
    0,
    286331153,
    286331153,
    0,
    -2147483648,
    0,
    3,
    252645135,
    252645135,
    0,
    238609294,
    238609294,
    0,
    226050910,
    226050910,
    0,
    214748364,
    214748364,
    0,
    204522252,
    204522252,
    0,
    195225786,
    195225786,
    0,
    186737708,
    186737708,
    0,
    178956970,
    178956970,
    0,
    171798691,
    171798691,
    0,
    165191049,
    165191049,
    0,
    159072862,
    159072862,
    0,
    153391689,
    153391689,
    0,
    148102320,
    148102320,
    0,
    143165576,
    143165576,
    0,
    138547332,
    138547332,
    0,
    -2147483648,
    0,
    4,
    130150524,
    130150524,
    0,
    126322567,
    126322567,
    0,
    122713351,
    122713351,
    0,
    119304647,
    119304647,
    0,
    116080197,
    116080197,
    0,
    113025455,
    113025455,
    0,
    110127366,
    110127366,
    0,
    107374182,
    107374182,
    0,
    104755299,
    104755299,
    0,
    102261126,
    102261126,
    0,
    99882960,
    99882960,
    0,
    97612893,
    97612893,
    0,
    95443717,
    95443717,
    0,
    93368854,
    93368854,
    0,
    91382282,
    91382282,
    0,
    89478485,
    89478485,
    0,
    87652393,
    87652393,
    0,
    85899345,
    85899345,
    0,
    84215045,
    84215045,
    0,
    82595524,
    82595524,
    0,
    81037118,
    81037118,
    0,
    79536431,
    79536431,
    0,
    78090314,
    78090314,
    0,
    76695844,
    76695844,
    0,
    75350303,
    75350303,
    0,
    74051160,
    74051160,
    0,
    72796055,
    72796055,
    0,
    71582788,
    71582788,
    0,
    70409299,
    70409299,
    0,
    69273666,
    69273666,
    0,
    68174084,
    68174084,
    0,
    -2147483648,
    0,
    5,
];

#[derive(Clone, Debug, PartialEq)]
pub struct SimpleBitStorage {
    data: Vec<i64>,
    bits: i32,
    mask: i64,
    size: i32,
    values_per_long: i32,
    divide_mul: i32,
    divide_add: i32,
    divide_shift: i32,
}

impl SimpleBitStorage {
    pub fn new_with_values(bits: i32, size: i32, values: &[i32]) -> Self {
        let mut storage = Self::new(bits, size);
        let mut output_index = 0usize;
        let mut input_offset = 0i32;
        while input_offset <= size - storage.values_per_long {
            let mut packed_value: i64 = 0;
            for index_in_long in (0..storage.values_per_long).rev() {
                packed_value <<= bits;
                packed_value |=
                    values[(input_offset + index_in_long) as usize] as i64 & storage.mask;
            }
            storage.data[output_index] = packed_value;
            output_index += 1;
            input_offset += storage.values_per_long;
        }
        let remainder_count = size - input_offset;
        if remainder_count > 0 {
            let mut last_packed_value: i64 = 0;
            for index_in_long in (0..remainder_count).rev() {
                last_packed_value <<= bits;
                last_packed_value |=
                    values[(input_offset + index_in_long) as usize] as i64 & storage.mask;
            }
            storage.data[output_index] = last_packed_value;
        }
        storage
    }

    pub fn new(bits: i32, size: i32) -> Self {
        Self::new_with_data(bits, size, None).expect("fresh storage cannot fail length validation")
    }

    pub fn new_with_data(
        bits: i32,
        size: i32,
        data: Option<Vec<i64>>,
    ) -> Result<Self, InitializationException> {
        validate_inclusive_between(1, 32, bits as i64);
        let mask: i64 = (1i64 << bits) - 1;
        let values_per_long = 64 / bits;
        let row = (3 * (values_per_long - 1)) as usize;
        let divide_mul = MAGIC[row];
        let divide_add = MAGIC[row + 1];
        let divide_shift = MAGIC[row + 2];
        let required_length = (size + values_per_long - 1) / values_per_long;
        let data = match data {
            Some(data) => {
                if data.len() as i32 != required_length {
                    return Err(InitializationException(format!(
                        "Invalid length given for storage, got: {} but expected: {}",
                        data.len(),
                        required_length
                    )));
                }
                data
            }
            None => vec![0; required_length as usize],
        };
        Ok(Self {
            data,
            bits,
            mask,
            size,
            values_per_long,
            divide_mul,
            divide_add,
            divide_shift,
        })
    }

    fn cell_index(&self, bit_index: i32) -> i32 {
        let mul = self.divide_mul as u32 as i64;
        let add = self.divide_add as u32 as i64;
        ((bit_index as i64 * mul + add) >> 32 >> self.divide_shift) as i32
    }

    pub fn values_per_long(&self) -> i32 {
        self.values_per_long
    }
}

impl BitStorage for SimpleBitStorage {
    fn get_and_set(&mut self, index: i32, value: i32) -> i32 {
        validate_inclusive_between(0, (self.size - 1) as i64, index as i64);
        validate_inclusive_between(0, self.mask, value as i64);
        let cell_index = self.cell_index(index);
        let cell_value = self.data[cell_index as usize];
        let bit_index = (index - cell_index * self.values_per_long) * self.bits;
        let old_value = (cell_value >> bit_index & self.mask) as i32;
        self.data[cell_index as usize] =
            cell_value & !(self.mask << bit_index) | ((value as i64 & self.mask) << bit_index);
        old_value
    }

    fn set(&mut self, index: i32, value: i32) {
        validate_inclusive_between(0, (self.size - 1) as i64, index as i64);
        validate_inclusive_between(0, self.mask, value as i64);
        let cell_index = self.cell_index(index);
        let cell_value = self.data[cell_index as usize];
        let bit_index = (index - cell_index * self.values_per_long) * self.bits;
        self.data[cell_index as usize] =
            cell_value & !(self.mask << bit_index) | ((value as i64 & self.mask) << bit_index);
    }

    fn fill(&mut self, value: i32) {
        validate_inclusive_between(0, self.mask, value as i64);
        let mut cell_value = value as i64 & self.mask;
        let mut offset = self.bits;
        loop {
            cell_value |= cell_value << offset;
            offset <<= 1;
            if offset >= 64 {
                break;
            }
        }
        self.data.fill(cell_value);
    }

    fn get(&self, index: i32) -> i32 {
        validate_inclusive_between(0, (self.size - 1) as i64, index as i64);
        let cell_index = self.cell_index(index);
        let cell_value = self.data[cell_index as usize];
        let bit_index = (index - cell_index * self.values_per_long) * self.bits;
        (cell_value >> bit_index & self.mask) as i32
    }

    fn get_raw(&self) -> &[i64] {
        &self.data
    }

    fn get_raw_mut(&mut self) -> &mut [i64] {
        &mut self.data
    }

    fn get_size(&self) -> i32 {
        self.size
    }

    fn get_bits(&self) -> i32 {
        self.bits
    }

    fn get_all(&self, output: &mut dyn FnMut(i32)) {
        let mut count = 0;
        for &cell in &self.data {
            let mut cell_value = cell;
            for _ in 0..self.values_per_long {
                output((cell_value & self.mask) as i32);
                cell_value >>= self.bits;
                count += 1;
                if count >= self.size {
                    return;
                }
            }
        }
    }

    fn unpack(&self, output: &mut [i32]) {
        let data_length = self.data.len();
        let mut output_offset = 0usize;
        for i in 0..data_length.saturating_sub(1) {
            let mut cell_value = self.data[i];
            for index_in_long in 0..self.values_per_long as usize {
                output[output_offset + index_in_long] = (cell_value & self.mask) as i32;
                cell_value >>= self.bits;
            }
            output_offset += self.values_per_long as usize;
        }
        let remainder = self.size as usize - output_offset;
        if remainder > 0 {
            let mut cell_value = self.data[data_length - 1];
            for index_in_long in 0..remainder {
                output[output_offset + index_in_long] = (cell_value & self.mask) as i32;
                cell_value >>= self.bits;
            }
        }
    }

    fn copy(&self) -> BitStorageImpl {
        BitStorageImpl::Simple(
            Self::new_with_data(self.bits, self.size, Some(self.data.clone()))
                .expect("copy of valid storage"),
        )
    }
}
