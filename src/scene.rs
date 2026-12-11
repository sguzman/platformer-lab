//! Non-canonical composition study. All shapes are original and replaceable.
type Point = (f32, f32);

pub fn background(
    mut rect: impl FnMut(f32, f32, f32, f32, u32),
    mut tri: impl FnMut(Point, Point, Point, u32),
    x: f32,
) {
    let far = (x - 480.0) * 0.014;
    let mid = (x - 480.0) * 0.035;
    for i in 0..270 {
        let t = i as f32 / 269.0;
        let r = (16.0 + 87.0 * t) as u32;
        let g = (27.0 + 94.0 * t) as u32;
        let b = (43.0 + 99.0 * t) as u32;
        rect(
            0.0,
            i as f32 * 2.0,
            960.0,
            2.0,
            (r << 24) | (g << 16) | (b << 8) | 255,
        );
    }

    // Distant uneven mass profile, with an atmospheric opening off center.
    let ridge = [
        (-90.0, 295.0),
        (35.0, 240.0),
        (115.0, 261.0),
        (215.0, 165.0),
        (291.0, 202.0),
        (378.0, 132.0),
        (450.0, 215.0),
        (528.0, 278.0),
        (600.0, 258.0),
        (682.0, 162.0),
        (740.0, 196.0),
        (850.0, 120.0),
        (935.0, 200.0),
        (1050.0, 180.0),
    ];
    for pair in ridge.windows(2) {
        let a = (pair[0].0 - far, pair[0].1);
        let b = (pair[1].0 - far, pair[1].1);
        tri(a, b, (a.0, 540.0), 0x506d82ff);
        tri(b, (b.0, 540.0), (a.0, 540.0), 0x506d82ff);
    }
    // Nearer abstract masses are deliberately irregular, not a repeated skyline.
    let masses = [
        (-80.0, -40.0, 290.0, 362.0),
        (158.0, -90.0, 178.0, 275.0),
        (352.0, -75.0, 136.0, 192.0),
        (650.0, -65.0, 137.0, 338.0),
        (766.0, -90.0, 290.0, 405.0),
    ];
    for (left, top, width, bottom) in masses {
        let a = left - mid;
        let b = a + width;
        let shoulder = a + width * 0.68;
        rect(a, top, width, bottom - top - 46.0, 0x203547ff);
        tri(
            (a, bottom - 46.0),
            (b, bottom - 46.0),
            (shoulder, bottom),
            0x203547ff,
        );
        rect(shoulder, top, b - shoulder, bottom - top - 46.0, 0x172938ff);
        tri(
            (shoulder, bottom - 46.0),
            (b, bottom - 46.0),
            (shoulder, bottom),
            0x172938ff,
        );
        rect(shoulder, top, 1.0, bottom - top - 46.0, 0x6b8b9e45);
    }
    // Uneven soft light aperture: nested translucent bands, no literal light source.
    for i in 0..24 {
        let spread = i as f32 * 3.0;
        tri(
            (570.0 - far - spread, 0.0),
            (584.0 - far + spread, 0.0),
            (480.0 - far - spread * 2.0, 440.0),
            0xadc4d102,
        );
    }
    for i in 0..100 {
        let y = 240.0 + i as f32 * 2.0;
        let alpha = ((i as f32 / 99.0).powi(2) * 94.0) as u32;
        rect(0.0, y, 960.0, 2.0, 0x9bb2c000 | alpha);
    }
    // Darken the visual void below the traversable edges: gaps must not look solid.
    for i in 0..50 {
        let alpha = (i as f32 / 49.0 * 230.0) as u32;
        rect(0.0, 440.0 + i as f32 * 2.0, 960.0, 2.0, 0x080f1800 | alpha);
    }
    rect(336.0 - mid, 52.0, 2.0, 113.0, 0x9abac848);
    rect(807.0 - mid, 120.0, 2.0, 95.0, 0x9abac840);
}

// Presentation-only poses. Physics coordinates remain the sole source of position.
use platformer_lab::Player;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Idle,
    Walk,
    Rise,
    Fall,
    Land,
}

pub fn pose(p: Player, landing: f32) -> Pose {
    if p.grounded {
        if landing > 0.0 {
            Pose::Land
        } else if p.vx.abs() > 10.0 {
            Pose::Walk
        } else {
            Pose::Idle
        }
    } else if p.vy < 0.0 {
        Pose::Rise
    } else {
        Pose::Fall
    }
}

pub fn player(mut rect: impl FnMut(f32, f32, f32, f32, u32), p: Player, time: f32, landing: f32) {
    let x = p.x;
    let y = p.y;
    let facing = if p.vx < -1.0 { -1.0 } else { 1.0 };
    let phase = time * 20.0;
    let (bob, lean, stride, tuck, arm) = match pose(p, landing) {
        Pose::Idle => (0.4 * (time * 3.0).sin(), 0.0, 0.0, 0.0, 0.0),
        Pose::Walk => (
            phase.cos().abs() * 1.4,
            facing * 1.5,
            phase.sin() * 3.5,
            0.0,
            phase.sin() * 2.0,
        ),
        Pose::Rise => (0.0, facing * 1.5, 2.0, 3.0, 4.0),
        Pose::Fall => (0.0, facing, -1.5, 1.0, 5.0),
        Pose::Land => (
            -3.0 * (landing / 0.12).clamp(0.0, 1.0),
            facing,
            2.0,
            0.0,
            1.0,
        ),
    };
    let top = y - 27.0 - bob;
    let cx = x + lean;
    // Original layered silhouette; a small scarf accent, not canonical clothing.
    rect(cx - 4.0, top, 8.0, 8.0, 0xc9dbe3ff);
    rect(cx - 3.0, top - 1.0, 6.0, 2.0, 0xe2ecedff);
    rect(cx + facing * 2.0 - 1.0, top + 3.0, 3.0, 2.0, 0x264754ff);
    rect(cx - 5.5, top + 8.0, 11.0, 12.0, 0x385a70ff);
    rect(cx - 4.0, top + 8.0, 8.0, 3.0, 0x8bd3d9ff);
    rect(
        cx - facing * 6.0 - 1.5,
        top + 11.0,
        3.0,
        8.0 - arm.abs() * 0.3,
        0x547e92ff,
    );
    rect(
        cx + facing * 5.0 - 1.0,
        top + 11.0 - arm,
        3.0,
        8.0,
        0xa5c4cfff,
    );
    rect(
        x - 4.5 + stride,
        top + 19.0,
        3.5,
        (y - tuck - top - 19.0).max(2.0),
        0x6d93a7ff,
    );
    rect(
        x + 1.0 - stride,
        top + 19.0,
        3.5,
        (y - tuck - top - 19.0).max(2.0),
        0x9ebbc8ff,
    );
    rect(x - 5.0 + stride, y - tuck - 2.0, 5.0, 2.0, 0x263b48ff);
    rect(x + 0.5 - stride, y - tuck - 2.0, 5.0, 2.0, 0x263b48ff);
}

pub fn inhabitant(
    mut rect: impl FnMut(f32, f32, f32, f32, u32),
    x: f32,
    y: f32,
    time: f32,
    hearth: bool,
) {
    let bob = (time * 2.0 + if hearth { 1.7 } else { 0.0 }).sin() * 0.5;
    let (width, height, cloth, trim) = if hearth {
        (13.0, 19.0, 0x9b664dff, 0xe7bb86ff)
    } else {
        (10.0, 17.0, 0x817b55ff, 0xd9c79aff)
    };
    let top = y - height - 8.0 + bob;
    rect(x - 4.0, top, 8.0, 7.0, 0xe4bb93ff);
    rect(x - width / 2.0, top - 1.0, width, 3.0, trim);
    rect(x - width / 2.0, top + 7.0, width, height - 4.0, cloth);
    rect(x - width / 2.0, top + 9.0, width, 2.0, trim);
    let arm = (time * 2.5 + x).sin() * 1.5;
    rect(x + width / 2.0, top + 9.0 + arm, 2.5, 7.0, trim);
    rect(x - 4.0, y - 5.0, 3.0, 5.0, 0x4d4140ff);
    rect(x + 1.0, y - 5.0, 3.0, 5.0, 0x4d4140ff);
}

/// Decorative activity only; no NPC pathfinding, collision or task simulation.
pub fn communal_activity(
    mut rect: impl FnMut(f32, f32, f32, f32, u32),
    time: f32,
) {
    // A resident carries a small basket between two nearby houses.
    let phase = time * 0.38;
    let x = 650.0 + phase.sin() * 45.0;
    inhabitant(&mut rect, x, 440.0, time, false);
    let side = if phase.cos() >= 0.0 { 1.0 } else { -1.0 };
    rect(x + side * 8.0 - 4.0, 426.0, 8.0, 7.0, 0xad8056ff);
    rect(x + side * 8.0 - 3.0, 425.0, 6.0, 2.0, 0xd5ad78ff);
    // Someone seated under the shelter, handling a cup.
    rect(405.0, 431.0, 15.0, 3.0, 0x987352ff);
    rect(408.0, 434.0, 2.0, 6.0, 0x513e35ff);
    rect(416.0, 434.0, 2.0, 6.0, 0x513e35ff);
    rect(410.0, 408.0, 7.0, 7.0, 0xcfa783ff);
    rect(408.0, 415.0, 10.0, 15.0, 0x716681ff);
    rect(418.0, 424.0, 7.0, 5.0, 0x716681ff);
    let lift = ((time * 0.8).sin().max(0.0)) * 7.0;
    rect(417.0, 422.0 - lift, 7.0, 3.0, 0xcfa783ff);
    rect(423.0, 418.0 - lift, 5.0, 5.0, 0xd9bc90ff);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pose_selection_distinguishes_motion_and_landing() {
        let mut p = Player::on_floor(70.0, 440.0);
        assert_eq!(pose(p, 0.0), Pose::Idle);
        p.vx = 100.0;
        assert_eq!(pose(p, 0.0), Pose::Walk);
        assert_eq!(pose(p, 0.12), Pose::Land);
        p.grounded = false;
        p.vy = -100.0;
        assert_eq!(pose(p, 0.0), Pose::Rise);
        p.vy = 100.0;
        assert_eq!(pose(p, 0.0), Pose::Fall);
    }
}
