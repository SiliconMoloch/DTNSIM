#[derive(Debug)]
pub struct BundleControlFlags {
    is_fragment:        bool,
    is_admin:           bool,
    do_not_fragment:    bool,
    e2e_ack_request:    bool,
    status_report_time_requested:   bool,
    received_status_requested:      bool,
    forwarded_status_requested:      bool,
    delivered_status_requested:      bool,
    deleted_status_requested:      bool,
}

impl BundleControlFlags {
    pub fn new() -> Self {
        Self {
            is_fragment: false,
    is_admin:           false,
    do_not_fragment:    false,
    e2e_ack_request:    false,
    status_report_time_requested:   false,
    received_status_requested:      false,
    forwarded_status_requested:      false,
    delivered_status_requested:      false,
    deleted_status_requested:      false,
        }
    }
}
