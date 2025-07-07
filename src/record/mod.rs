mod records;

pub use records::Records;

use crate::num::FixedPoint;

pub struct Record {
    city: Box<[u8]>,
    min: i32,
    max: i32,
    sum: i32,
    count: usize,
}

impl core::fmt::Display for Record {
    #[inline]
    fn fmt(
        &self,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        write!(
            f,
            "{};{:.1};{:.1};{:.1}",
            core::str::from_utf8(&self.city).expect("Invalid UTF-8"),
            FixedPoint::<1>(self.min as isize),
            FixedPoint::<1>(self.sum as isize) / self.count,
            FixedPoint::<1>(self.max as isize),
        )
    }
}

impl Record {
    #[inline]
    pub fn city(&self) -> &[u8] { &self.city }

    #[inline]
    pub fn new(
        city: &[u8],
        temperature: i32,
    ) -> Self {
        Self {
            city: Box::from(city),
            min: temperature,
            max: temperature,
            sum: temperature,
            count: 1,
        }
    }

    #[inline]
    pub fn add(
        &mut self,
        temperature: i32,
    ) {
        if temperature < self.min {
            self.min = temperature;
        } else if temperature > self.max {
            self.max = temperature;
        }

        self.sum += temperature;
        self.count += 1;
    }

    #[cfg(feature = "thread")]
    #[inline]
    pub fn merge(
        &mut self,
        other: &Self,
    ) {
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
        self.sum += other.sum;
        self.count += other.count;
    }
}
