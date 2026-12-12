pub(crate) struct Cursor<'a> {
    pub input: &'a [u8],
    pub offset: usize,
}
impl<'a> Cursor<'a> {
    pub(crate) fn new(input: &'a [u8]) -> Self {
        Self { input, offset: 0 }
    }
}
