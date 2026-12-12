pub(super) struct BitWriter {
    pub out: Vec<u8>,
    current: u8,
    used: u8,
}

impl BitWriter {
    pub fn new(out: Vec<u8>) -> Self {
        Self {
            out,
            current: 0,
            used: 0,
        }
    }

    pub fn bits(&mut self, value: u16, length: u8) {
        for position in (0..length).rev() {
            self.current = self.current << 1 | (value >> position) as u8 & 1;
            self.used += 1;
            if self.used == 8 {
                self.out.push(self.current);
                if self.current == 0xff {
                    self.out.push(0);
                }
                self.used = 0;
                self.current = 0;
            }
        }
    }

    pub fn amplitude(&mut self, value: i32, length: u8) {
        let bits = if value < 0 {
            value + (1 << length) - 1
        } else {
            value
        };
        self.bits(bits as u16, length);
    }

    pub fn finish(mut self) -> Vec<u8> {
        if self.used != 0 {
            let padding = 8 - self.used;
            self.bits((1 << padding) - 1, padding);
        }
        self.out
    }
}
