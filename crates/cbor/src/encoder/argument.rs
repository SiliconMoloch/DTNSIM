use super::CborEncoder;
use crate::constants::{*};
use crate::major_type::MajorType;
use crate::utils::shift_and_push;

impl CborEncoder {
    pub fn encode_argument(major_type: MajorType, data: u64, encoded: &mut Vec<u8>) {
        let initial_byte = major_type as u8;

        match data {
            0..=DIRECT_ARG_MAX => encoded.push(initial_byte | data as u8),
            DIRECT_ARG_MAX_PLUS_ONE..=U8_MAX => {
                encoded.push(initial_byte | 24);
                shift_and_push(encoded, data, 0);
            }
            U8_MAX_PLUS_ONE..=U16_MAX => {
                encoded.push(initial_byte | 25);
                shift_and_push(encoded, data, 8);
            }
            U16_MAX_PLUS_ONE..=U32_MAX => {
                encoded.push(initial_byte | 26);
                shift_and_push(encoded, data, 24);
            }
            _ => {
                encoded.push(initial_byte | 27);
                shift_and_push(encoded, data, 56);
            }
        }
    }
}
