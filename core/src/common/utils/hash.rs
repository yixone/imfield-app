/// Applies the SplitMix64 mixing function to a 64-bit integer
#[must_use]
pub fn splitmix64(mut i: u64) -> u64 {
    i = (i ^ (i >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    i = (i ^ (i >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    i ^ (i >> 31)
}
