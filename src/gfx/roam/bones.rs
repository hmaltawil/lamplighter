//! The horse's bones as it stands: each one's joint, and the next. Written
//! by `tools/figures/horse.py`, which models the horse on them.

pub const BONES: usize = 35;
pub const CROUP: usize = 0;
pub const LOIN: usize = 1;
pub const CHEST: usize = 2;
pub const NECK_1: usize = 3;
pub const NECK_2: usize = 4;
pub const NECK_3: usize = 5;
pub const HEAD: usize = 6;
pub const EAR_R: usize = 7;
pub const EAR_L: usize = 8;
pub const TAIL_1: usize = 9;
pub const TAIL_2: usize = 10;
pub const TAIL_3: usize = 11;
pub const TAIL_4: usize = 12;
pub const BLADE_R: usize = 13;
pub const ARM_R: usize = 14;
pub const FORE_R: usize = 15;
pub const CANNON_R: usize = 16;
pub const PASTERN_R: usize = 17;
pub const HOOF_R: usize = 18;
pub const BLADE_L: usize = 19;
pub const ARM_L: usize = 20;
pub const FORE_L: usize = 21;
pub const CANNON_L: usize = 22;
pub const PASTERN_L: usize = 23;
pub const HOOF_L: usize = 24;
pub const THIGH_R: usize = 25;
pub const GASKIN_R: usize = 26;
pub const SHANK_R: usize = 27;
pub const HIND_PASTERN_R: usize = 28;
pub const HIND_HOOF_R: usize = 29;
pub const THIGH_L: usize = 30;
pub const GASKIN_L: usize = 31;
pub const SHANK_L: usize = 32;
pub const HIND_PASTERN_L: usize = 33;
pub const HIND_HOOF_L: usize = 34;

pub const REST: [[[f32; 3]; 2]; BONES] = [
    [[-0.45, 1.36, 0.0], [-0.84, 1.33, 0.0]],
    [[-0.45, 1.36, 0.0], [-0.12, 1.32, 0.0]],
    [[-0.12, 1.32, 0.0], [0.44, 1.25, 0.0]],
    [[0.44, 1.25, 0.0], [0.7, 1.49, 0.0]],
    [[0.7, 1.49, 0.0], [0.9, 1.69, 0.0]],
    [[0.9, 1.69, 0.0], [1.055, 1.85, 0.0]],
    [[1.055, 1.85, 0.0], [1.45, 1.36, 0.0]],
    [[1.045, 1.925, 0.052], [1.055, 2.08, 0.075]],
    [[1.045, 1.925, -0.052], [1.055, 2.08, -0.075]],
    [[-0.86, 1.375, 0.0], [-0.99, 1.25, 0.0]],
    [[-0.99, 1.25, 0.0], [-1.045, 1.02, 0.0]],
    [[-1.045, 1.02, 0.0], [-1.055, 0.78, 0.0]],
    [[-1.055, 0.78, 0.0], [-1.04, 0.5, 0.0]],
    [[0.32, 1.44, 0.12], [0.6, 1.09, 0.155]],
    [[0.6, 1.09, 0.155], [0.375, 0.93, 0.155]],
    [[0.375, 0.93, 0.155], [0.385, 0.5, 0.145]],
    [[0.385, 0.5, 0.145], [0.372, 0.205, 0.14]],
    [[0.372, 0.205, 0.14], [0.432, 0.085, 0.14]],
    [[0.432, 0.085, 0.14], [0.49, 0.0, 0.14]],
    [[0.32, 1.44, -0.12], [0.6, 1.09, -0.155]],
    [[0.6, 1.09, -0.155], [0.375, 0.93, -0.155]],
    [[0.375, 0.93, -0.155], [0.385, 0.5, -0.145]],
    [[0.385, 0.5, -0.145], [0.372, 0.205, -0.14]],
    [[0.372, 0.205, -0.14], [0.432, 0.085, -0.14]],
    [[0.432, 0.085, -0.14], [0.49, 0.0, -0.14]],
    [[-0.64, 1.2, 0.125], [-0.46, 0.95, 0.175]],
    [[-0.46, 0.95, 0.175], [-0.838, 0.545, 0.15]],
    [[-0.838, 0.545, 0.15], [-0.803, 0.21, 0.145]],
    [[-0.803, 0.21, 0.145], [-0.743, 0.085, 0.145]],
    [[-0.743, 0.085, 0.145], [-0.685, 0.0, 0.145]],
    [[-0.64, 1.2, -0.125], [-0.46, 0.95, -0.175]],
    [[-0.46, 0.95, -0.175], [-0.838, 0.545, -0.15]],
    [[-0.838, 0.545, -0.15], [-0.803, 0.21, -0.145]],
    [[-0.803, 0.21, -0.145], [-0.743, 0.085, -0.145]],
    [[-0.743, 0.085, -0.145], [-0.685, 0.0, -0.145]],
];

/// Where the hips of its rider are, on the chest's bone.
pub const SEAT: [f32; 3] = [-0.02, 1.64, 0.0];

/// The right stirrup's tread, on the chest's bone.
pub const TREAD: [f32; 3] = [0.075, 0.872, 0.375];

/// The right ring of the bit, on the head's.
pub const BIT: [f32; 3] = [1.3724, 1.417, 0.0546];

/// The end of the pole over the rider's shoulder, on the loin's.
pub const CROOK: [f32; 3] = [0.045, 2.49, 0.514];
