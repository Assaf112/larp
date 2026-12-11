//! The title's hash of an input context or action name: Jenkins'
//! one-at-a-time over the name's bytes, the 32-bit id its control data and
//! its action table use for a name.

/// The hash of `name`, case ignored (the lower-case bytes): the id in the
/// title's control data.
pub const fn joaat(name: &str) -> u32 {
    one_at_a_time(name, true)
}

/// The hash of `name` as written (the bytes as they are): the id the title's
/// action enum also holds.
pub const fn joaat_as_written(name: &str) -> u32 {
    one_at_a_time(name, false)
}

const fn one_at_a_time(name: &str, lower: bool) -> u32 {
    let bytes = name.as_bytes();
    let mut h: u32 = 0;
    let mut i = 0;
    while i < bytes.len() {
        let b = if lower { bytes[i].to_ascii_lowercase() } else { bytes[i] };
        h = h.wrapping_add(b as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

#[cfg(test)]
mod tests {
    use super::{joaat, joaat_as_written};

    #[test]
    fn action_name_hashes_match_title_vectors() {
        assert_eq!(joaat("INPUT_PREV_CAMERA"), 0x098c_0832);
        assert_eq!(joaat_as_written("INPUT_PREV_CAMERA"), 0x04ee_4cd5);
        assert_eq!(joaat("INPUT_LOOK_LR"), 0xa987_235f);
        assert_eq!(joaat_as_written("INPUT_LOOK_LR"), 0x84ac_c8c7);
    }

    #[test]
    fn case_insensitive_hash_uses_lowercase_bytes() {
        assert_eq!(joaat("AbC"), joaat("aBc"));
        assert_ne!(joaat_as_written("AbC"), joaat_as_written("aBc"));
        assert_eq!(joaat(""), 0);
        assert_eq!(joaat_as_written(""), 0);
    }
}
