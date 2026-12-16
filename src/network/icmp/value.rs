#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcmpMessage {
    pub message_type: u8,
    pub code: u8,
    pub rest_of_header: u32,
    pub payload: Vec<u8>,
}
