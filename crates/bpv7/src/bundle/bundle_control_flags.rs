#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BundleControlFlags(u64);

impl BundleControlFlags {
    const FRAGMENT: u64 = 1 << 0;
    const ADMINISTRATIVE_RECORD: u64 = 1 << 1;
    const MUST_NOT_FRAGMENT: u64 = 1 << 2;
    const USER_APPLICATION_ACK: u64 = 1 << 5;
    const STATUS_TIME: u64 = 1 << 6;
    const STATUS_RECEIVED: u64 = 1 << 14;
    const STATUS_FORWARDED: u64 = 1 << 16;
    const STATUS_DELIVERED: u64 = 1 << 17;
    const STATUS_DELETED: u64 = 1 << 18;

    pub fn new() -> Self {
        Self(0)
    }

    pub fn is_fragment(&self) -> bool {
        (self.0 & Self::FRAGMENT) != 0
    }

    pub fn is_administrative_record(&self) -> bool {
        (self.0 & Self::ADMINISTRATIVE_RECORD) != 0
    }

    pub fn must_not_fragment(&self) -> bool {
        (self.0 & Self::MUST_NOT_FRAGMENT) != 0
    }

    pub fn request_user_application_ack(&self) -> bool {
        (self.0 & Self::USER_APPLICATION_ACK) != 0
    }

    pub fn request_status_time(&self) -> bool {
        (self.0 & Self::STATUS_TIME) != 0
    }

    pub fn request_status_received(&self) -> bool {
        (self.0 & Self::STATUS_RECEIVED) != 0
    }

    pub fn request_status_forwarded(&self) -> bool {
        (self.0 & Self::STATUS_FORWARDED) != 0
    }

    pub fn request_status_delivered(&self) -> bool {
        (self.0 & Self::STATUS_DELIVERED) != 0
    }

    pub fn request_status_deleted(&self) -> bool {
        (self.0 & Self::STATUS_DELETED) != 0
    }

    pub fn bits(&self) -> u64 {
        self.0
    }

    pub fn from_bits(bits: u64) -> Self {
        Self(bits)
    }
}
