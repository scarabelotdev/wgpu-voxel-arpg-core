//! Nuvens 3D Voxel em Camadas (estilo Cube World / Wind Waker) flutuando no céu!
//! O jogador pode planar de Glider ATRAVÉS das nuvens saindo das ilhas flutuantes.
//! Gera ~25 nuvens esculpidas ao redor da câmera em < 0.08 ms com zero alocação por nuvem.

use glam::{Mat4, Vec3};
use voxel_mesh::micro_voxel::append_box;
use voxel_mesh::vertex::EntityVertex;

#[inline]
fn cloud_hash(ix: i32, iz: i32) -> u32 {
    let mut h = (ix as u32).wrapping_mul(374_761_393) ^ (iz as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

/// Adiciona nuvens 3D voxel esculpidas ao buffer de entidades ao redor de `center`.
pub fn append_voxel_clouds(
    verts: &mut Vec<EntityVertex>,
    indices: &mut Vec<u32>,
    center: Vec3,
    day_factor: f32,
    rain_factor: f32,
    time_sec: f32,
) {
    let cell_size = 54.0f32;
    let drift_x = time_sec * 1.8;
    let drift_z = time_sec * 0.6;

    let sunset = (1.0 - (day_factor - 0.46).abs() * 3.1).clamp(0.0, 1.0);

    // Paleta de nuvens aconchegante: creme solar de dia, pêssego/dourado no pôr-do-sol, prata na chuva, índigo à noite
    let day_top = Vec3::new(0.98, 0.97, 0.94);
    let sunset_top = Vec3::new(1.00, 0.78, 0.56);
    let night_top = Vec3::new(0.16, 0.20, 0.34);
    let rain_top = Vec3::new(0.64, 0.68, 0.74);

    let mut top_c = night_top
        .lerp(day_top.lerp(sunset_top, sunset * 0.65), day_factor)
        .lerp(rain_top, rain_factor * 0.65 * day_factor);
    let bot_c = top_c * Vec3::new(0.78, 0.80, 0.88);
    // Pequena elevação luminosa pra nuvem parecer fofa e iluminada sem estourar bloom
    top_c = top_c.min(Vec3::splat(1.0));

    let cx0 = ((center.x - drift_x) / cell_size).floor() as i32;
    let cz0 = ((center.z - drift_z) / cell_size).floor() as i32;
    let radius = 3i32;

    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let gx = cx0 + dx;
            let gz = cz0 + dz;
            let h = cloud_hash(gx, gz);
            // ~34% das células têm nuvem (céu limpo e ensolarado, mais denso se chovendo!)
            let threshold = if rain_factor > 0.35 { 125 } else { 86 };
            if (h & 255) > threshold {
                continue;
            }

            let ox = (((h >> 8) & 31) as f32 / 31.0 - 0.5) * 18.0;
            let oz = (((h >> 13) & 31) as f32 / 31.0 - 0.5) * 18.0;
            let wy = 74.0 + (((h >> 18) & 15) as f32 / 15.0) * 15.0;
            let wx = (gx as f32 + 0.5) * cell_size + drift_x + ox;
            let wz = (gz as f32 + 0.5) * cell_size + drift_z + oz;

            // Dimensões orgânicas por nuvem
            let sx = 6.5 + (((h >> 22) & 7) as f32) * 1.4;
            let sz = 4.5 + (((h >> 25) & 7) as f32) * 1.1;
            let sy = 1.65 + (((h >> 28) & 3) as f32) * 0.45;
            let bob = (time_sec * 0.45 + (h & 63) as f32).sin() * 0.35;

            // Base mais larga (tom sombreado suave)
            append_box(
                verts,
                indices,
                Mat4::from_translation(Vec3::new(wx, wy + bob, wz)),
                Vec3::new(sx, sy * 0.72, sz),
                bot_c.to_array(),
                0.0,
            );
            // Cúpula fofa superior deslocada levemente
            append_box(
                verts,
                indices,
                Mat4::from_translation(Vec3::new(wx + sx * 0.14, wy + bob + sy * 0.95, wz - sz * 0.10)),
                Vec3::new(sx * 0.72, sy * 0.92, sz * 0.74),
                top_c.to_array(),
                0.0,
            );
            // Lobo lateral pra quebrar silhueta de caixa única
            append_box(
                verts,
                indices,
                Mat4::from_translation(Vec3::new(wx - sx * 0.48, wy + bob + sy * 0.32, wz + sz * 0.22)),
                Vec3::new(sx * 0.54, sy * 0.65, sz * 0.64),
                top_c.to_array(),
                0.0,
            );
        }
    }
}
