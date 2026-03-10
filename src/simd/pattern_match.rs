pub fn masked_match_at(haystack: &[u8], needle: &[u8], mask: &[u8], offset: usize) -> bool {
    if needle.len() != mask.len() || offset + needle.len() > haystack.len() {
        return false;
    }
    for index in 0..needle.len() {
        if (haystack[offset + index] & mask[index]) != (needle[index] & mask[index]) {
            return false;
        }
    }
    true
}

pub fn count_masked_matches(haystack: &[u8], needle: &[u8], mask: &[u8]) -> usize {
    if needle.is_empty() || needle.len() != mask.len() || needle.len() > haystack.len() {
        return 0;
    }
    let mut matches = 0usize;
    for offset in 0..=(haystack.len() - needle.len()) {
        if masked_match_at(haystack, needle, mask, offset) {
            matches += 1;
        }
    }
    matches
}
