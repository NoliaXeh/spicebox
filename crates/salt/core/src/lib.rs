pub const TYPE_OPEN: u8 = 0x01;
pub const TYPE_ACK:  u8 = 0x02;
pub const TYPE_SNAP: u8 = 0x03;
pub const TYPE_UPD:  u8 = 0x04;
pub const TYPE_HEART:u8 = 0x05;
pub const TYPE_ERR:  u8 = 0x06;

pub fn salt_version() -> &'static str { "SALT v0.1 draft" }
