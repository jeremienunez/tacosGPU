//! 32 int8 activations as bit planes, for the popcount product.

/// Reusable activation workspace, one block per 32 int8 activations.
/// Planes represent signed two's-complement values, including -128 exactly.
#[derive(Debug, Clone, Copy, Default)]
pub struct ActivationBlock {
    planes: [u32; 8],
    sum: i32,
}

impl ActivationBlock {
    pub(super) fn from_values(values: &[i8]) -> Self {
        let mut block = Self::default();
        for (index, &value) in values.iter().enumerate() {
            block.sum += i32::from(value);
            let raw = value as u8;
            for (p, plane) in block.planes.iter_mut().enumerate() {
                *plane |= u32::from((raw >> p) & 1) << index;
            }
        }
        block
    }

    pub(super) fn dot_planes(&self, positive: u32, negative: u32) -> i32 {
        let mut sum = 0;
        for (p, &plane) in self.planes.iter().enumerate() {
            let count = (positive & plane).count_ones() as i32
                - (negative & plane).count_ones() as i32;
            let coefficient = if p == 7 { -128 } else { 1 << p };
            sum += count * coefficient;
        }
        sum
    }

    pub(super) fn dot_binary(&self, positive: u32) -> i32 {
        2 * self.dot_planes(positive, 0) - self.sum
    }
}
