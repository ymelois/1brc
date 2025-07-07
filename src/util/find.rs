pub trait FindByte {
    fn find_byte<const BYTE: u8>(&self) -> Option<usize>;
}

#[cfg(all(
    target_arch = "x86_64",
    target_feature = "sse",
    target_feature = "sse2",
    // not(any(target_feature = "avx", target_feature = "avx2"))
))]
impl FindByte for [u8] {
    #[inline]
    fn find_byte<const BYTE: u8>(&self) -> Option<usize> {
        use core::arch::x86_64::{
            __m128i,
            _mm_cmpeq_epi8,
            _mm_loadu_si128,
            _mm_movemask_epi8,
            _mm_set1_epi8,
        };

        const SIMD_WIDTH: usize = 16; // one 128-bit SSE register

        // Prepare the broadcast register once.
        let needle: __m128i = unsafe { _mm_set1_epi8(BYTE.cast_signed()) };

        let chunks_exact = self.chunks_exact(SIMD_WIDTH);
        let chunks_count = chunks_exact.len();
        let remainder = chunks_exact.remainder();

        // Main SIMD loop
        for (i, chunk) in chunks_exact.enumerate() {
            // SAFETY: `chunk` has exactly 16 bytes.
            let chunk: __m128i = unsafe { _mm_loadu_si128(chunk.as_ptr().cast()) };

            // Compare each lane with the needle
            let cmp: __m128i = unsafe { _mm_cmpeq_epi8(chunk, needle) };

            // Compress the MSBs of every byte into one 16-bit mask
            #[allow(
                clippy::cast_possible_truncation,
                reason = "mask is always 16 bytes long, so it can't overflow"
            )]
            let mask: u16 = unsafe { _mm_movemask_epi8(cmp).cast_unsigned() } as u16;

            if mask != 0 {
                let offset = mask.trailing_zeros() as usize;
                return Some(i * SIMD_WIDTH + offset);
            }
        }

        // Handle the remaining bytes
        remainder
            .iter()
            .position(|&c| c == BYTE)
            .map(|offset| chunks_count * SIMD_WIDTH + offset)
    }
}
