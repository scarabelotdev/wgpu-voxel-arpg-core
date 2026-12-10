use crate::blocks::{BlockId, BLOCK_AIR};
use glam::{IVec3, Vec3};

#[derive(Debug, Clone, Copy)]
pub struct VoxelHit {
    pub block_pos: IVec3,
    pub place_pos: IVec3,
    pub normal: IVec3,
    pub block_id: BlockId,
    pub distance: f32,
}

/// Amanatides & Woo 3D DDA raycast para selecionar blocos com precisão exata em 3ª pessoa.
pub fn raycast_voxel<F>(origin: Vec3, dir: Vec3, max_dist: f32, mut sample: F) -> Option<VoxelHit>
where
    F: FnMut(IVec3) -> BlockId,
{
    let dir = dir.normalize_or_zero();
    if dir == Vec3::ZERO {
        return None;
    }

    let mut voxel = IVec3::new(
        origin.x.floor() as i32,
        origin.y.floor() as i32,
        origin.z.floor() as i32,
    );

    let step_x = if dir.x > 0.0 { 1 } else if dir.x < 0.0 { -1 } else { 0 };
    let step_y = if dir.y > 0.0 { 1 } else if dir.y < 0.0 { -1 } else { 0 };
    let step_z = if dir.z > 0.0 { 1 } else if dir.z < 0.0 { -1 } else { 0 };

    let t_delta_x = if step_x != 0 { (1.0 / dir.x).abs() } else { f32::INFINITY };
    let t_delta_y = if step_y != 0 { (1.0 / dir.y).abs() } else { f32::INFINITY };
    let t_delta_z = if step_z != 0 { (1.0 / dir.z).abs() } else { f32::INFINITY };

    let mut t_max_x = if step_x > 0 {
        ((voxel.x as f32 + 1.0) - origin.x) * t_delta_x
    } else if step_x < 0 {
        (origin.x - voxel.x as f32) * t_delta_x
    } else {
        f32::INFINITY
    };

    let mut t_max_y = if step_y > 0 {
        ((voxel.y as f32 + 1.0) - origin.y) * t_delta_y
    } else if step_y < 0 {
        (origin.y - voxel.y as f32) * t_delta_y
    } else {
        f32::INFINITY
    };

    let mut t_max_z = if step_z > 0 {
        ((voxel.z as f32 + 1.0) - origin.z) * t_delta_z
    } else if step_z < 0 {
        (origin.z - voxel.z as f32) * t_delta_z
    } else {
        f32::INFINITY
    };

    let mut last_normal = IVec3::ZERO;
    let mut dist = 0.0f32;

    for _ in 0..256 {
        if dist > max_dist {
            return None;
        }
        let id = sample(voxel);
        if id != BLOCK_AIR {
            return Some(VoxelHit {
                block_pos: voxel,
                place_pos: voxel + last_normal,
                normal: last_normal,
                block_id: id,
                distance: dist,
            });
        }

        if t_max_x < t_max_y && t_max_x < t_max_z {
            dist = t_max_x;
            t_max_x += t_delta_x;
            voxel.x += step_x;
            last_normal = IVec3::new(-step_x, 0, 0);
        } else if t_max_y < t_max_z {
            dist = t_max_y;
            t_max_y += t_delta_y;
            voxel.y += step_y;
            last_normal = IVec3::new(0, -step_y, 0);
        } else {
            dist = t_max_z;
            t_max_z += t_delta_z;
            voxel.z += step_z;
            last_normal = IVec3::new(0, 0, -step_z);
        }
    }
    None
}
