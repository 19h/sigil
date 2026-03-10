pub fn byte_autocorrelation(bytes: &[u8], period: usize) -> f32 {
    if bytes.len() <= period || period == 0 {
        return 0.0;
    }
    let mut matches = 0usize;
    let mut total = 0usize;
    for idx in 0..(bytes.len() - period) {
        total += 1;
        if bytes[idx] == bytes[idx + period] {
            matches += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    let raw = matches as f32 / total as f32;
    let baseline = 1.0f32 / 256.0f32;
    ((raw - baseline) / (1.0 - baseline)).max(0.0)
}
