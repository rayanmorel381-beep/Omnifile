use super::{bits::Writer, prefix::ORDER};

pub(super) struct Code {
    codes: Vec<u16>,
    lengths: Vec<u8>,
    single: bool,
}

impl Code {
    pub(super) fn write(writer: &mut Writer, frequencies: &[u32]) -> Self {
        let (tree, mut active) = Self::build(frequencies);
        if active.len() <= 2 && active.iter().all(|&i| i < 256) {
            active.sort_unstable();
            simple(writer, &active);
        } else {
            write_lengths(writer, &tree.lengths);
        }
        tree
    }

    fn build(frequencies: &[u32]) -> (Self, Vec<usize>) {
        let mut active: Vec<usize> = (0..frequencies.len())
            .filter(|&i| frequencies[i] != 0)
            .collect();
        active.sort_by_key(|&i| (std::cmp::Reverse(frequencies[i]), i));
        let mut lengths = vec![0; frequencies.len()];
        let mut codes = vec![0; frequencies.len()];
        let count = active.len();
        if count == 1 {
            lengths[active[0]] = 1;
            return (
                Self {
                    codes,
                    lengths,
                    single: count == 1,
                },
                active,
            );
        }
        let max_depth = count.next_power_of_two().ilog2() as u8;
        let short = (1 << max_depth) - count;
        for (i, &symbol) in active.iter().enumerate() {
            lengths[symbol] = max_depth - u8::from(i < short);
        }
        let mut next = 0;
        for depth in 1..=max_depth {
            next <<= 1;
            for (symbol, &length) in lengths.iter().enumerate() {
                if length == depth {
                    codes[symbol] = next;
                    next += 1;
                }
            }
        }
        (
            Self {
                codes,
                lengths,
                single: count == 1,
            },
            active,
        )
    }

    pub(super) fn emit(&self, writer: &mut Writer, symbol: usize) {
        if !self.single {
            writer.prefix(self.codes[symbol], self.lengths[symbol]);
        }
    }
}

pub(super) fn simple(writer: &mut Writer, active: &[usize]) {
    writer.write(1, 1);
    writer.write(active.len() - 1, 1);
    let first = active[0];
    let long = first > 1;
    writer.write(usize::from(long), 1);
    writer.write(first, if long { 8 } else { 1 });
    if let Some(&symbol) = active.get(1) {
        writer.write(symbol, 8);
    }
}

fn write_lengths(writer: &mut Writer, lengths: &[u8]) {
    let mut tokens = Vec::with_capacity(lengths.len());
    let mut index = 0;
    while index < lengths.len() {
        let len = lengths[index];
        let mut run = lengths[index..].iter().take_while(|&&l| l == len).count();
        index += run;
        if len == 0 {
            while run >= 11 {
                let part = run.min(138);
                tokens.push((18, part - 11, 7));
                run -= part;
            }
            if run >= 3 {
                tokens.push((17, run - 3, 3));
                run = 0;
            }
        } else {
            tokens.push((usize::from(len), 0, 0));
            run -= 1;
            while run >= 3 {
                let part = run.min(6);
                tokens.push((16, part - 3, 2));
                run -= part;
            }
        }
        for _ in 0..run {
            tokens.push((usize::from(len), 0, 0));
        }
    }

    let mut frequency = [0; 19];
    for &(symbol, _, _) in &tokens {
        frequency[symbol] += 1;
    }
    let (meta, _) = Code::build(&frequency);
    let used = ORDER
        .iter()
        .rposition(|&s| meta.lengths[s] != 0)
        .unwrap_or(3)
        + 1;
    let count = used.max(4);
    writer.write(0, 1); // Normal prefix tree with an encoded code-length alphabet.
    writer.write(count - 4, 4);
    for &symbol in &ORDER[..count] {
        writer.write(usize::from(meta.lengths[symbol]), 3);
    }
    writer.write(0, 1); // Cover the complete alphabet.
    for (symbol, extra, bits) in tokens {
        meta.emit(writer, symbol);
        writer.write(extra, bits);
    }
}
