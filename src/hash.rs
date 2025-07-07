pub trait Hash {
    fn hash(&self) -> u16;
}

impl Hash for &[u8] {
    #[inline]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "Hashing algorithm. Also, city name length probably won't ever exceed 65535 \
                  characters"
    )]
    fn hash(&self) -> u16 {
        let len = self.len();
        let mut hash = len as u16 ^ u16::from(self[0]);
        hash = hash.rotate_left(4) ^ u16::from(self[1]);
        hash = hash.rotate_left(7) ^ u16::from(self[2]);
        hash.rotate_left(11) ^ u16::from(self[len - 3])
    }
}
