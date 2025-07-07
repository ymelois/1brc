#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FixedPoint<const DECIMAL: u32>(pub isize);

impl<const DECIMAL: u32> core::fmt::Display for FixedPoint<DECIMAL> {
    fn fmt(
        &self,
        formatter: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let integer_part = self.0.abs() / 10_isize.pow(DECIMAL);
        let fractional_part = self.0.abs() % 10_isize.pow(DECIMAL);

        if let Some(precision) = formatter.precision() {
            write!(
                formatter,
                "{sign}{integer_part}.{fractional_part:0precision$}",
            )
        } else if fractional_part == 0 {
            write!(formatter, "{sign}{integer_part}")
        } else {
            write!(
                formatter,
                "{sign}{integer_part}.{fractional_part:0width$}",
                width = DECIMAL as usize
            )
        }
    }
}

impl<const DECIMAL: u32> core::ops::Div<isize> for FixedPoint<DECIMAL> {
    type Output = Self;

    fn div(
        self,
        rhs: isize,
    ) -> Self::Output {
        let offset = rhs.abs() / 2;

        Self(if self.0 >= 0 {
            (self.0 + offset) / rhs
        } else {
            (self.0 - offset) / rhs
        })
    }
}

impl<const DECIMAL: u32> core::ops::Div<usize> for FixedPoint<DECIMAL> {
    type Output = Self;

    fn div(
        self,
        rhs: usize,
    ) -> Self::Output {
        self / rhs.cast_signed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_point_display() {
        assert_eq!(FixedPoint::<1>(0).to_string(), 0.0.to_string());
        assert_eq!(FixedPoint::<1>(1234).to_string(), 123.4.to_string());
        assert_eq!(FixedPoint::<2>(1234).to_string(), 12.34.to_string());
        assert_eq!(FixedPoint::<3>(1234).to_string(), 1.234.to_string());
        assert_eq!(FixedPoint::<4>(1234).to_string(), 0.1234.to_string());
        assert_eq!(FixedPoint::<5>(1234).to_string(), 0.01234.to_string());

        assert_eq!(format!("{:.1}", FixedPoint::<1>(0)), format!("{:.1}", 0.0));
        assert_eq!(format!("{:.1}", FixedPoint::<2>(0)), format!("{:.1}", 0.0));
        assert_eq!(format!("{:.2}", FixedPoint::<1>(0)), format!("{:.2}", 0.0));
    }
}
