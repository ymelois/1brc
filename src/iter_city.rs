use crate::util::FindByte as _;

macro_rules! ctoi {
    ($value:expr) => {
        i32::from($value - b'0')
    };
}

macro_rules! atoi {
    ($d2:expr, $d1:expr, $d0:expr) => {
        ctoi!($d2) * 100 + ctoi!($d1) * 10 + ctoi!($d0)
    };
    ($d1:expr, $d0:expr) => {
        ctoi!($d1) * 10 + ctoi!($d0)
    };
}

pub struct ToCityTemperatures<'chunk> {
    chunk: &'chunk [u8],
    position: usize,
}

impl<'chunk> Iterator for ToCityTemperatures<'chunk> {
    type Item = (&'chunk [u8], i32);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.position >= self.chunk.len() {
            return None;
        }

        let chunk = &self.chunk[self.position..];

        // Since city names have at least 3 characters, we can skip the first 3 bytes.
        let city_len = 3 + chunk[3..].find_byte::<b';'>().expect("City name not found");
        let city = &chunk[..city_len];

        // We don't need to check for the length of the temperature by finding the next
        // line break. We can assume that the temperature is always 2 or 3
        // digits long.
        let (temp, temp_len) = match &chunk[city_len + 1..] {
            [b'-', d2, d1, b'.', d0, ..] => (-atoi!(d2, d1, d0), 5),
            [b'-', d1, b'.', d0, ..] => (-atoi!(d1, d0), 4),
            [d2, d1, b'.', d0, ..] => (atoi!(d2, d1, d0), 4),
            [d1, b'.', d0, ..] => (atoi!(d1, d0), 3),
            _ => unreachable!(),
        };

        self.position += city_len + temp_len + 2;

        Some((city, temp))
    }
}

pub trait IterCityTemperatures {
    type Output;

    fn iter_city_temperatures(self) -> Self::Output;
}

impl<'chunk> IterCityTemperatures for &'chunk [u8] {
    type Output = ToCityTemperatures<'chunk>;

    #[inline]
    fn iter_city_temperatures(self) -> Self::Output {
        ToCityTemperatures {
            chunk: self,
            position: 0,
        }
    }
}
