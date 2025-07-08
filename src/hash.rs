pub const SIZE: usize = 1 << 13;

pub trait Hash {
    fn hash(&self) -> u16;
}

impl Hash for &[u8] {
    #[inline]
    #[allow(clippy::cast_possible_truncation, reason = "Hashing algorithm")]
    fn hash(&self) -> u16 {
        let len = self.len();

        let part_a = (len as u16) << 1;
        let part_b = u16::from(self[0]) << 2;
        let part_c = u16::from(self[1]);
        let part_d = u16::from(self[2]);
        let part_e = u16::from(self[len - 3]) << 3;

        let mut hash = part_a;
        hash = hash.wrapping_sub(part_b);
        hash = hash.rotate_left(3) ^ part_c;
        hash = hash.rotate_left(4) ^ part_d;
        hash = hash.wrapping_add(part_e);

        hash & const { SIZE as u16 - 1 }
    }
}
