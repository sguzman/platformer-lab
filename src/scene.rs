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

pub fn player(
    mut rect: impl FnMut(f32, f32, f32, f32, u32),
    x: f32,
    y: f32,
    vx: f32,
    grounded: bool,
    time: f32,
) {
    let stride = if grounded && vx.abs() > 10.0 {
        (time * 20.0).sin() * 3.0
    } else {
        0.0
    };
    let facing = if vx < -1.0 { -1.0 } else { 1.0 };
    // Original neutral silhouette; no identity, occupation or costume lore.
    rect(x - 4.0, y - 26.0, 8.0, 7.0, 0xc4d5dfff);
    rect(x - 5.0, y - 19.0, 10.0, 12.0, 0x9aafbeff);
    rect(x - 7.0, y - 17.0, 2.0, 9.0, 0x6e899dff);
    rect(x + 5.0, y - 17.0, 2.0, 9.0, 0x6e899dff);
    rect(x - 5.0 + stride, y - 7.0, 4.0, 7.0, 0x9aafbeff);
    rect(x + 1.0 - stride, y - 7.0, 4.0, 7.0, 0x9aafbeff);
    rect(x + facing * 2.0 - 1.0, y - 24.0, 3.0, 2.0, 0x78d6e5ff);
}
