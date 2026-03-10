pub fn byte_histogram(bytes: &[u8], out: &mut [u32; 256]) {
    for count in out.iter_mut() {
        *count = 0;
    }
    for &byte in bytes {
        out[byte as usize] += 1;
    }
}
