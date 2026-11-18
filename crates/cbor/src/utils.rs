pub(crate) fn shift_and_push(
    encoded: &mut Vec<u8>,
    data: u64,
    bits_to_offset: u8,
) {
    for shift in (0..=bits_to_offset).step_by(8).rev() {
        encoded.push((data >> shift) as u8);
    }
}
