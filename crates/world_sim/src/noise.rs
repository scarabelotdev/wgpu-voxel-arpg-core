//! Ruído 2D/3D determinístico em Rust puro (zero dependência pesada, idêntico entre clientes Co-op).

#[inline]
fn hash3(x: i32, y: i32, z: i32, seed: u64) -> u64 {
    let mut h = seed
        ^ (x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (z as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

#[inline]
pub fn hash_unit(x: i32, y: i32, z: i32, seed: u64) -> f32 {
    let h = hash3(x, y, z, seed);
    ((h >> 40) as f32) * (1.0 / 16_777_216.0)
}

#[inline]
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn value_noise_2d(x: f32, z: f32, seed: u64) -> f32 {
    let xi = x.floor() as i32;
    let zi = z.floor() as i32;
    let xf = fade(x - xi as f32);
    let zf = fade(z - zi as f32);

    let v00 = hash_unit(xi, 0, zi, seed);
    let v10 = hash_unit(xi + 1, 0, zi, seed);
    let v01 = hash_unit(xi, 0, zi + 1, seed);
    let v11 = hash_unit(xi + 1, 0, zi + 1, seed);

    let x0 = lerp(v00, v10, xf);
    let x1 = lerp(v01, v11, xf);
    lerp(x0, x1, zf) * 2.0 - 1.0
}

pub fn value_noise_3d(x: f32, y: f32, z: f32, seed: u64) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let zi = z.floor() as i32;
    let xf = fade(x - xi as f32);
    let yf = fade(y - yi as f32);
    let zf = fade(z - zi as f32);

    let c000 = hash_unit(xi, yi, zi, seed);
    let c100 = hash_unit(xi + 1, yi, zi, seed);
    let c010 = hash_unit(xi, yi + 1, zi, seed);
    let c110 = hash_unit(xi + 1, yi + 1, zi, seed);
    let c001 = hash_unit(xi, yi, zi + 1, seed);
    let c101 = hash_unit(xi + 1, yi, zi + 1, seed);
    let c011 = hash_unit(xi, yi + 1, zi + 1, seed);
    let c111 = hash_unit(xi + 1, yi + 1, zi + 1, seed);

    let x00 = lerp(c000, c100, xf);
    let x10 = lerp(c010, c110, xf);
    let x01 = lerp(c001, c101, xf);
    let x11 = lerp(c011, c111, xf);

    let y0 = lerp(x00, x10, yf);
    let y1 = lerp(x01, x11, yf);
    lerp(y0, y1, zf) * 2.0 - 1.0
}

pub fn fbm_2d(x: f32, z: f32, seed: u64, octaves: u32) -> f32 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut norm = 0.0;
    for i in 0..octaves {
        sum += amp * value_noise_2d(x * freq, z * freq, seed.wrapping_add(i as u64 * 1013));
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}

pub fn fbm_3d(x: f32, y: f32, z: f32, seed: u64, octaves: u32) -> f32 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut norm = 0.0;
    for i in 0..octaves {
        sum += amp
            * value_noise_3d(
                x * freq,
                y * freq,
                z * freq,
                seed.wrapping_add(i as u64 * 2027),
            );
        norm += amp;
        amp *= 0.5;
        freq *= 2.01;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}
