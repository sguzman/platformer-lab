//! Non-canonical composition study. Pure drawing instructions, independent of collision.
pub fn background(mut rect: impl FnMut(f32, f32, f32, f32, u32), x: f32) {
    // Gentle parallax within the fixed single-room frame; no camera-induced collision changes.
    let far = (x - 480.0) * 0.014;
    let mid = (x - 480.0) * 0.035;
    // Smooth vertical atmospheric gradient using two-pixel bands.
    for i in 0..270 {
        let t = i as f32 / 269.0;
        let r = (22.0 + 54.0 * t) as u32;
        let g = (39.0 + 60.0 * t) as u32;
        let b = (57.0 + 61.0 * t) as u32;
        rect(0.0, i as f32 * 2.0, 960.0, 2.0, (r << 24) | (g << 16) | (b << 8) | 255);
    }
    // Remote stepped silhouettes, intentionally abstract and without a setting.
    for (left, top, width) in [
        (-50.0, 235.0, 190.0), (105.0, 190.0, 130.0),
        (205.0, 260.0, 170.0), (350.0, 160.0, 125.0),
        (460.0, 205.0, 170.0), (600.0, 135.0, 110.0),
        (690.0, 215.0, 160.0), (820.0, 175.0, 190.0),
    ] {
        rect(left - far, top, width, 540.0 - top, 0x466076ff);
    }
    // Dominant asymmetric looming shapes. Facets and recessed seams suggest depth,
    // not a particular material, structure, civilization, or geographical location.
    for (left, top, width, bottom) in [
        (-75.0, -60.0, 240.0, 460.0),
        (125.0, -45.0, 110.0, 370.0),
        (278.0, -100.0, 193.0, 402.0),
        (470.0, -50.0, 82.0, 310.0),
        (650.0, -100.0, 150.0, 420.0),
        (782.0, -70.0, 255.0, 480.0),
    ] {
        let left = left - mid;
        rect(left, top, width, bottom - top, 0x203649ff);
        rect(left + width * 0.73, top, width * 0.27, bottom - top, 0x182b3cff);
        rect(left + width * 0.73, top, 2.0, bottom - top, 0x52708755);
        rect(left + 9.0, top, 3.0, bottom - top, 0x7594a326);
    }
    // Layered low haze unifies depth without adding texture noise or obscuring the route.
    for i in 0..80 {
        let y = 280.0 + i as f32 * 2.0;
        let alpha = ((i as f32 / 79.0) * 72.0) as u32;
        rect(0.0, y, 960.0, 2.0, 0x90a9ba00 | alpha);
    }
    // Sparse distant light seams, never repeated like a UI grid.
    rect(249.0 - mid, 89.0, 3.0, 130.0, 0x9abac85a);
    rect(578.0 - mid, 150.0, 2.0, 82.0, 0x9abac850);
}

pub fn player(mut rect: impl FnMut(f32, f32, f32, f32, u32), x: f32, y: f32, vx: f32, grounded: bool, time: f32) {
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
