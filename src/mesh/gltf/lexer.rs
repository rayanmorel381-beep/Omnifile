pub(crate) struct Cursor<'a> {
    pub input: &'a [u8],
    pub offset: usize,
}
