pub(crate) fn unpack(input: &[u8], exact: usize) -> Option<Vec<u8>> {
    let mut bits = Bits { input, pos: 0 };
    if bits.read(9)? != 256 {
        return None;
    }
    let mut width = 9;
    let mut next = 258;
    let mut previous = None;
    let mut prefixes = [0u16; 4096];
    let mut suffixes = [0u8; 4096];
    let mut reverse = [0u8; 4096];
    let mut output = Vec::with_capacity(exact);
    loop {
        let code = bits.read(width)?;
        match code {
            256 => {
                width = 9;
                next = 258;
                previous = None;
                continue;
            }
            257 => return (output.len() == exact).then_some(output),
            n if n > next || (n == next && previous.is_none()) => return None,
            _ => {}
        }
        let special = code == next;
        let mut current = if special { previous? } else { code };
        let mut count = 0;
        while current >= 258 {
            *reverse.get_mut(count)? = suffixes[current];
            count += 1;
            current = usize::from(prefixes[current]);
        }
        let first = u8::try_from(current).ok()?;
        if output.len().checked_add(count + 1 + usize::from(special))? > exact {
            return None;
        }
        output.push(first);
        output.extend(reverse[..count].iter().rev().copied());
        if special {
            output.push(first);
        }
        if let Some(prefix) = previous
            && next < 4096
        {
            prefixes[next] = prefix as u16;
            suffixes[next] = first;
            next += 1;
            if width < 12 && next == (1 << width) - 1 {
                width += 1;
            }
        }
        previous = Some(code);
    }
}

struct Bits<'a> {
    input: &'a [u8],
    pos: usize,
}

impl Bits<'_> {
    fn read(&mut self, width: usize) -> Option<usize> {
        (0..width).try_fold(0, |value, _| {
            let bit = self.input.get(self.pos / 8)? >> (7 - self.pos % 8) & 1;
            self.pos += 1;
            Some((value << 1) | usize::from(bit))
        })
    }
}
