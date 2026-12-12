//! Compressed-stream inspection and prefix-table reading.

/// Walks DEFLATE blocks and exposes ZIP inspection without materializing bytes.
#[cfg(any(feature = "pdf", feature = "png", feature = "zip"))]
pub(crate) mod deflate {
    pub(in crate::core::omni::compression) const LENGTH_BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    pub(in crate::core::omni::compression) const LENGTH_EXTRA: [u8; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    pub(in crate::core::omni::compression) const DIST_BASE: [usize; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    pub(in crate::core::omni::compression) const DIST_EXTRA: [u8; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];

    fn fixed_litlen_table() -> Option<DeflateHuffman> {
        let mut lengths = vec![0u8; 288];
        lengths[..=143].fill(8);
        lengths[144..=255].fill(9);
        lengths[256..=279].fill(7);
        lengths[280..=287].fill(8);
        DeflateHuffman::from_lengths(&lengths)
    }

    fn fixed_dist_table() -> Option<DeflateHuffman> {
        DeflateHuffman::from_lengths(&[5u8; 32])
    }

    fn dynamic_huffman_tables(
        reader: &mut DeflateBitReader<'_>,
    ) -> Option<(DeflateHuffman, DeflateHuffman)> {
        const CODE_LENGTH_ORDER: [usize; 19] = [
            16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
        ];

        let hlit = reader.read_bits(5)? as usize + 257;
        if hlit > 286 {
            return None;
        }
        let hdist = reader.read_bits(5)? as usize + 1;
        let hclen = reader.read_bits(4)? as usize + 4;

        let mut code_lengths = [0u8; 19];
        for index in 0..hclen {
            code_lengths[CODE_LENGTH_ORDER[index]] = reader.read_bits(3)? as u8;
        }

        let code_length_tree = DeflateHuffman::from_lengths(&code_lengths)?;
        let mut lengths = Vec::with_capacity(hlit + hdist);
        while lengths.len() < hlit + hdist {
            let symbol = code_length_tree.decode(reader)?;
            match symbol {
                0..=15 => lengths.push(symbol as u8),
                16 => {
                    let repeat = reader.read_bits(2)? as usize + 3;
                    let previous = *lengths.last()?;
                    lengths.extend(std::iter::repeat_n(previous, repeat));
                }
                17 => {
                    let repeat = reader.read_bits(3)? as usize + 3;
                    lengths.extend(std::iter::repeat_n(0u8, repeat));
                }
                18 => {
                    let repeat = reader.read_bits(7)? as usize + 11;
                    lengths.extend(std::iter::repeat_n(0u8, repeat));
                }
                _ => return None,
            }
        }
        if lengths.len() != hlit + hdist || lengths[256] == 0 {
            return None;
        }

        let litlen = DeflateHuffman::from_lengths(&lengths[..hlit])?;
        let dist_lengths = &lengths[hlit..];
        let dist = DeflateHuffman::from_lengths(dist_lengths)?;
        Some((litlen, dist))
    }

    /// Structural information obtained without reconstructing the payload.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct DeflateInfo {
        pub compressed_bytes: usize,
        pub uncompressed_bytes: usize,
        pub stored_blocks: usize,
        pub fixed_blocks: usize,
        pub dynamic_blocks: usize,
    }

    pub(in crate::core::omni::compression) enum Token<'a> {
        Stored(&'a [u8]),
        Literal(u8),
        Copy { length: usize, distance: usize },
    }

    #[cfg(feature = "zip")]
    pub(crate) fn inspect(input: &[u8], max_bytes: usize) -> Option<DeflateInfo> {
        scan(input, max_bytes, |_| ())
    }

    /// Walks block headers and symbols. Only the consumer decides whether to materialize bytes.
    pub(in crate::core::omni::compression) fn scan<'a>(
        input: &'a [u8],
        max_bytes: usize,
        mut visit: impl FnMut(Token<'a>),
    ) -> Option<DeflateInfo> {
        let mut reader = DeflateBitReader::new(input);
        let mut info = DeflateInfo::default();
        let mut fixed = None;
        loop {
            let last = reader.read_bit()? != 0;
            match reader.read_bits(2)? {
                0 => {
                    let bytes = reader.stored()?;
                    extend_length(&mut info, bytes.len(), max_bytes)?;
                    info.stored_blocks += 1;
                    visit(Token::Stored(bytes));
                }
                1 => {
                    if fixed.is_none() {
                        fixed = Some((fixed_litlen_table()?, fixed_dist_table()?));
                    }
                    let (litlen, dist) = fixed.as_ref()?;
                    huffman_block(&mut reader, litlen, dist, &mut info, max_bytes, &mut visit)?;
                    info.fixed_blocks += 1;
                }
                2 => {
                    let (litlen, dist) = dynamic_huffman_tables(&mut reader)?;
                    huffman_block(
                        &mut reader,
                        &litlen,
                        &dist,
                        &mut info,
                        max_bytes,
                        &mut visit,
                    )?;
                    info.dynamic_blocks += 1;
                }
                _ => return None,
            }
            if last {
                info.compressed_bytes = reader.byte_index + usize::from(reader.bit_index != 0);
                return Some(info);
            }
        }
    }

    fn extend_length(info: &mut DeflateInfo, len: usize, max_bytes: usize) -> Option<()> {
        info.uncompressed_bytes = info
            .uncompressed_bytes
            .checked_add(len)
            .filter(|&size| size <= max_bytes)?;
        Some(())
    }

    fn huffman_block<'a>(
        reader: &mut DeflateBitReader<'a>,
        litlen: &DeflateHuffman,
        dist: &DeflateHuffman,
        info: &mut DeflateInfo,
        max_bytes: usize,
        visit: &mut impl FnMut(Token<'a>),
    ) -> Option<()> {
        loop {
            match litlen.decode(reader)? {
                symbol @ 0..=255 => {
                    extend_length(info, 1, max_bytes)?;
                    visit(Token::Literal(symbol as u8));
                }
                256 => return Some(()),
                symbol @ 257..=285 => {
                    let i = symbol - 257;
                    let length = LENGTH_BASE[i] + reader.read_bits(LENGTH_EXTRA[i])? as usize;
                    let i = dist.decode(reader)?;
                    let distance = *DIST_BASE.get(i)? + reader.read_bits(DIST_EXTRA[i])? as usize;
                    if distance > info.uncompressed_bytes {
                        return None;
                    }
                    extend_length(info, length, max_bytes)?;
                    visit(Token::Copy { length, distance });
                }
                _ => return None,
            }
        }
    }

    struct DeflateBitReader<'a> {
        bytes: &'a [u8],
        byte_index: usize,
        bit_index: u8,
    }

    impl<'a> DeflateBitReader<'a> {
        const fn new(bytes: &'a [u8]) -> Self {
            Self {
                bytes,
                byte_index: 0,
                bit_index: 0,
            }
        }

        fn read_bit(&mut self) -> Option<u8> {
            let byte = *self.bytes.get(self.byte_index)?;
            let bit = (byte >> self.bit_index) & 1;
            self.bit_index += 1;
            if self.bit_index == 8 {
                self.bit_index = 0;
                self.byte_index += 1;
            }
            Some(bit)
        }

        fn read_bits(&mut self, count: u8) -> Option<u32> {
            (0..count).try_fold(0, |acc, shift| {
                Some(acc | (u32::from(self.read_bit()?) << shift))
            })
        }

        fn stored(&mut self) -> Option<&'a [u8]> {
            self.byte_index += usize::from(self.bit_index != 0);
            self.bit_index = 0;
            let len = self.read_bits(16)? as u16;
            if self.read_bits(16)? as u16 != !len {
                return None;
            }
            let start = self.byte_index;
            let end = start.checked_add(usize::from(len))?;
            let bytes = self.bytes.get(start..end)?;
            self.byte_index = end;
            Some(bytes)
        }
    }

    /// A canonical table: symbols are ordered by code length, then symbol number.
    struct DeflateHuffman {
        counts: [u16; 16],
        symbols: Vec<usize>,
        max_len: u8,
    }

    impl DeflateHuffman {
        fn from_lengths(lengths: &[u8]) -> Option<Self> {
            let max_len = *lengths.iter().max()?;
            if max_len > 15 {
                return None;
            }
            let mut counts = [0u16; 16];
            for &length in lengths {
                if length > 0 {
                    counts[usize::from(length)] += 1;
                }
            }
            let mut available = 1_i32;
            let mut symbols = Vec::new();
            for len in 1..=max_len {
                available = available * 2 - i32::from(counts[usize::from(len)]);
                if available < 0 {
                    return None;
                }
                symbols.extend(
                    lengths
                        .iter()
                        .enumerate()
                        .filter_map(|(i, &v)| (v == len).then_some(i)),
                );
            }
            Some(Self {
                counts,
                symbols,
                max_len,
            })
        }

        fn decode(&self, reader: &mut DeflateBitReader<'_>) -> Option<usize> {
            let mut code = 0_usize;
            let mut first = 0_usize;
            let mut offset = 0;
            for len in 1..=usize::from(self.max_len) {
                code = (code << 1) | usize::from(reader.read_bit()?);
                let count = usize::from(self.counts[len]);
                if let Some(distance) = code.checked_sub(first).filter(|&i| i < count) {
                    return self.symbols.get(offset + distance).copied();
                }
                offset += count;
                first = (first + count) << 1;
            }
            None
        }
    }
}

/// Canonical prefix ranges shared by baseline JPEG and lossless WebP.
#[cfg(any(feature = "jpeg", feature = "webp"))]
pub(crate) mod huffman {
    /// Canonical prefix ranges indexed by code length (slot zero is unused).
    pub(crate) struct Ranges {
        pub(crate) first: [u32; 17],
        pub(crate) offset: [usize; 17],
        pub(crate) count: [u16; 17],
    }

    impl Ranges {
        pub(crate) fn new(count: [u16; 17]) -> Option<Self> {
            let mut first = [0; 17];
            let mut offset = [0; 17];
            for depth in 1..17 {
                first[depth] = (first[depth - 1] + u32::from(count[depth - 1])) << 1;
                offset[depth] = offset[depth - 1] + usize::from(count[depth - 1]);
                if first[depth] + u32::from(count[depth]) > 1 << depth {
                    return None;
                }
            }
            Some(Self {
                first,
                offset,
                count,
            })
        }

        pub(crate) fn symbol_index<E>(
            &self,
            max_depth: usize,
            missing: E,
            mut next_bit: impl FnMut() -> Result<u32, E>,
        ) -> Result<usize, E> {
            let mut code = 0;
            for depth in 1..=max_depth {
                code = (code << 1) | next_bit()?;
                if let Some(local) = code.checked_sub(self.first[depth]) {
                    if local < u32::from(self.count[depth]) {
                        return Ok(self.offset[depth] + local as usize);
                    }
                }
            }
            Err(missing)
        }
    }
}
