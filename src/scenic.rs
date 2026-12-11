//! Original, replaceable scenic studies. No geometry here is collision geometry.
type Point = (f32, f32);
type RectFn = fn(f32, f32, f32, f32, u32);
type TriFn = fn(Point, Point, Point, u32);
type GradientFn = fn(f32, f32, f32, f32, u32, u32);

#[derive(Clone, Copy, Debug, Default)]
pub enum Study {
    #[default]
    Original,
    Cobalt,
    Violet,
    Refuge,
}
impl Study {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "original" => Some(Self::Original),
            "cobalt" => Some(Self::Cobalt),
            "violet" => Some(Self::Violet),
            "refuge" => Some(Self::Refuge),
            _ => None,
        }
    }
    pub fn palette(self) -> [u32; 3] {
        match self {
            Self::Original => [0x080f18ff, 0x68859aff, 0x22394bff],
            Self::Cobalt => [0x080e23ff, 0x9ec7faff, 0x1c3159ff],
            Self::Violet => [0x170d26ff, 0xe3bdeaff, 0x42305bff],
            Self::Refuge => [0x271b22ff, 0xf5c98dff, 0x64402eff],
        }
    }
}

fn quad(tri: TriFn, a: Point, b: Point, c: Point, d: Point, color: u32) {
    tri(a, b, c, color);
    tri(a, c, d, color);
}
fn ridge(tri: TriFn, points: &[Point], shift: f32, bottom: f32, color: u32) {
    for p in points.windows(2) {
        let a = (p[0].0 - shift, p[0].1);
        let b = (p[1].0 - shift, p[1].1);
        quad(tri, a, b, (b.0, bottom), (a.0, bottom), color);
    }
}
fn arc(
    tri: TriFn,
    center: Point,
    radius: (f32, f32),
    thickness: f32,
    start: f32,
    end: f32,
    color: u32,
) {
    let point = |t: f32, inset: f32| {
        (
            center.0 + (radius.0 - inset) * t.cos(),
            center.1 + (radius.1 - inset) * t.sin(),
        )
    };
    for i in 0..96 {
        let a = start + (end - start) * i as f32 / 96.0;
        let b = start + (end - start) * (i + 1) as f32 / 96.0;
        quad(
            tri,
            point(a, 0.0),
            point(b, 0.0),
            point(b, thickness),
            point(a, thickness),
            color,
        );
    }
}
fn cobalt(rect: RectFn, tri: TriFn, grad: GradientFn, x: f32, time: f32) {
    let far = (x - 480.0) * 0.018;
    let near = (x - 480.0) * 0.05;
    grad(0.0, 0.0, 960.0, 540.0, 0x101b53ff, 0x83c9efff);
    // Distant ranges and immense converging planes, with a bright central horizon.
    ridge(
        tri,
        &[
            (-100.0, 220.0),
            (50.0, 183.0),
            (116.0, 201.0),
            (192.0, 154.0),
            (250.0, 180.0),
            (332.0, 135.0),
            (405.0, 211.0),
            (477.0, 197.0),
            (555.0, 245.0),
            (654.0, 171.0),
            (719.0, 192.0),
            (818.0, 116.0),
            (903.0, 181.0),
            (1060.0, 148.0),
        ],
        far,
        540.0,
        0x4c79bbff,
    );
    ridge(
        tri,
        &[
            (-100.0, 304.0),
            (76.0, 220.0),
            (148.0, 254.0),
            (210.0, 192.0),
            (300.0, 311.0),
            (425.0, 337.0),
            (560.0, 320.0),
            (650.0, 254.0),
            (715.0, 278.0),
            (800.0, 199.0),
            (1050.0, 272.0),
        ],
        far * 1.8,
        540.0,
        0x315d9aff,
    );
    for (left, top, right, bottom) in [
        (35.0, 35.0, 195.0, 356.0),
        (202.0, 88.0, 289.0, 324.0),
        (760.0, -45.0, 920.0, 379.0),
    ] {
        let l = left - near;
        let r = right - near;
        quad(
            tri,
            (l, top),
            (r, top + 28.0),
            (r - 31.0, bottom),
            (l + 45.0, bottom - 20.0),
            0x162b63ff,
        );
        tri((l, top), (r, top + 28.0), (r - 31.0, bottom), 0x2855a1ff);
        for j in 1..8 {
            let t = j as f32 / 8.0;
            let ax = l + (r - l) * t;
            quad(
                tri,
                (ax, top + 28.0 * t),
                (ax + 1.0, top + 28.0 * t),
                (ax + 45.0 - 76.0 * t, bottom - 20.0 + 20.0 * t),
                (ax + 44.0 - 76.0 * t, bottom - 20.0 + 20.0 * t),
                0x7fb5ef36,
            );
        }
    }
    // Remote infrastructure, deliberately low contrast and above the route.
    for (base, height, width) in [
        (365.0, 96.0, 24.0),
        (420.0, 130.0, 15.0),
        (590.0, 76.0, 32.0),
    ] {
        let px = base - far;
        rect(px, 320.0 - height, width, height, 0x274b814d);
        rect(px + width * 0.72, 320.0 - height, 2.0, height, 0x9cc9e036);
        for i in 0..4 {
            rect(
                px + 3.0,
                327.0 - height + i as f32 * 12.0,
                width - 6.0,
                1.0,
                0x9cc9e02a,
            );
        }
    }
    // A single vast diagonal spanning form, not a repeated column wall.
    quad(
        tri,
        (-70.0 - near, -30.0),
        (460.0 - near, -30.0),
        (327.0 - near, 104.0),
        (-70.0 - near, 204.0),
        0x0c173dff,
    );
    quad(
        tri,
        (-70.0 - near, 204.0),
        (327.0 - near, 104.0),
        (310.0 - near, 121.0),
        (-70.0 - near, 232.0),
        0x23437aff,
    );
    for i in 0..24 {
        let s = i as f32 * 3.0;
        tri(
            (533.0 - far - s, 0.0),
            (550.0 - far + s, 0.0),
            (380.0 - far - s, 440.0),
            0xc5edff03,
        );
    }
    drifting_haze(grad, time, far, 0x8ec8ee00, 0x8ec8ee19);
    grad(0.0, 265.0, 960.0, 175.0, 0x8ec8ee00, 0x80bde66e);
    grad(0.0, 420.0, 960.0, 120.0, 0x080e2300, 0x080e23ff);
}
fn violet(rect: RectFn, tri: TriFn, grad: GradientFn, x: f32, time: f32) {
    let far = (x - 480.0) * 0.012;
    let mid = (x - 480.0) * 0.03;
    grad(0.0, 0.0, 960.0, 540.0, 0x200d3eff, 0xe6a4d8ff);
    // Wide concave monumental silhouette, contrasted with the cobalt diagonals.
    let center = (515.0 - far, 221.0);
    arc(tri, center, (317.0, 310.0), 48.0, -3.05, -0.12, 0x4b246fff);
    arc(tri, center, (317.0, 310.0), 3.0, -3.05, -0.12, 0xc395e8ff);
    arc(tri, center, (258.0, 251.0), 9.0, -2.86, -0.36, 0x9254baff);
    for i in 0..17 {
        let t = -3.02 + 2.86 * i as f32 / 16.0;
        let point = |r: f32, angle: f32| (center.0 + r * angle.cos(), center.1 + r * angle.sin());
        quad(
            tri,
            point(270.0, t),
            point(321.0, t),
            point(321.0, t + 0.008),
            point(270.0, t + 0.008),
            0xe0a9ee38,
        );
    }
    ridge(
        tri,
        &[
            (-90.0, 306.0),
            (80.0, 281.0),
            (190.0, 315.0),
            (260.0, 267.0),
            (370.0, 342.0),
            (480.0, 321.0),
            (580.0, 349.0),
            (720.0, 279.0),
            (815.0, 309.0),
            (1050.0, 231.0),
        ],
        far,
        540.0,
        0x85519aff,
    );
    // Faint ribs of a deeper structure behind the nearer terraces.
    for (px, height) in [
        (310.0, 101.0),
        (348.0, 124.0),
        (390.0, 88.0),
        (607.0, 116.0),
        (647.0, 149.0),
    ] {
        let px = px - far;
        quad(
            tri,
            (px, 360.0),
            (px + 8.0, 360.0),
            (px + 23.0, 360.0 - height),
            (px + 17.0, 360.0 - height),
            0x58377665,
        );
        rect(px + 17.0, 360.0 - height, 10.0, 2.0, 0xc38bc64d);
    }
    // Layered terrace silhouettes create a different horizontal rhythm.
    for (a, b, top, depth) in [
        (-100.0, 244.0, 197.0, 26.0),
        (35.0, 290.0, 256.0, 20.0),
        (725.0, 1050.0, 142.0, 32.0),
        (674.0, 1050.0, 225.0, 26.0),
    ] {
        let l = a - mid;
        let r = b - mid;
        quad(
            tri,
            (l, top),
            (r, top),
            (r - 20.0, top + depth),
            (l - 15.0, top + depth),
            0x754394ff,
        );
        quad(
            tri,
            (l - 15.0, top + depth),
            (r - 20.0, top + depth),
            (r - 20.0, 445.0),
            (l - 15.0, 445.0),
            0x39204fff,
        );
        rect(l, top, r - l, 1.0, 0xd59ae6a0);
        // Recessed panels break the uniform facade without mimicking platforms.
        for i in 0..5 {
            let px = l + 18.0 + (r - l - 45.0) * i as f32 / 5.0;
            rect(px, top + depth + 18.0, 11.0, 64.0, 0x25163846);
            rect(px + 10.0, top + depth + 19.0, 1.0, 60.0, 0xb780cc35);
        }
        for i in 0..12 {
            let p = l + (r - l) * i as f32 / 12.0;
            rect(p, top + depth + 10.0, 1.0, 52.0, 0xbe83d52a);
        }
    }
    drifting_haze(grad, time, far, 0xf0b2db00, 0xf0b2db16);
    grad(0.0, 276.0, 960.0, 154.0, 0xf0b2db00, 0xe9a5d970);
    grad(0.0, 420.0, 960.0, 120.0, 0x170d2600, 0x170d26ff);
}
fn refuge(rect: RectFn, tri: TriFn, grad: GradientFn, time: f32) {
    grad(0.0, 0.0, 960.0, 540.0, 0x332239ff, 0xd5a46fff);
    ridge(
        tri,
        &[
            (-100.0, 185.0),
            (88.0, 118.0),
            (175.0, 168.0),
            (300.0, 107.0),
            (465.0, 227.0),
            (610.0, 151.0),
            (758.0, 190.0),
            (1030.0, 98.0),
        ],
        0.0,
        540.0,
        0x705365ff,
    );
    ridge(
        tri,
        &[
            (-100.0, 260.0),
            (80.0, 215.0),
            (193.0, 250.0),
            (352.0, 211.0),
            (500.0, 285.0),
            (650.0, 220.0),
            (810.0, 263.0),
            (1050.0, 203.0),
        ],
        0.0,
        540.0,
        0x89645fff,
    );
    grad(0.0, 210.0, 960.0, 225.0, 0xe7bc8a00, 0xe7bc8a65);
    // Distant foliage and rooftops sit behind the inhabited foreground.
    for (x, h) in [
        (9.0, 75.0),
        (184.0, 93.0),
        (314.0, 68.0),
        (578.0, 90.0),
        (723.0, 74.0),
        (931.0, 111.0),
    ] {
        rect(x - 2.0, 440.0 - h, 4.0, h, 0x50423fff);
        for (dx, dy, w) in [(-14.0, 0.0, 28.0), (-21.0, 16.0, 42.0), (-16.0, 31.0, 32.0)] {
            tri(
                (x + dx, 440.0 - h + dy + 22.0),
                (x + dx + w * 0.48, 440.0 - h + dy - 12.0),
                (x + dx + w, 440.0 - h + dy + 22.0),
                0x65564cff,
            );
        }
    }
    // Original shelter forms on an intentionally non-canonical composition study.
    for (x, w, h, roof, windows) in [
        (30.0, 152.0, 128.0, 0, 3),
        (195.0, 105.0, 72.0, 1, 1),
        (359.0, 205.0, 106.0, 2, 3),
        (604.0, 126.0, 78.0, 1, 2),
        (762.0, 159.0, 116.0, 0, 2),
    ] {
        let y = 440.0 - h;
        grad(x, y, w, h, 0x76504aff, 0x49313eff);
        rect(x + w * 0.72, y, w * 0.28, h, 0x3b2b37ff);
        match roof {
            0 => {
                tri(
                    (x - 11.0, y),
                    (x + w * 0.40, y - 47.0),
                    (x + w + 11.0, y),
                    0x352733ff,
                );
                tri(
                    (x - 11.0, y),
                    (x + w * 0.40, y - 47.0),
                    (x + w * 0.39, y),
                    0x81514aff,
                );
                rect(x + w * 0.65, y - 48.0, 9.0, 40.0, 0x49313eff);
            }
            1 => {
                quad(
                    tri,
                    (x - 8.0, y - 17.0),
                    (x + w + 9.0, y - 30.0),
                    (x + w + 9.0, y),
                    (x - 8.0, y),
                    0x3d2c36ff,
                );
            }
            _ => {
                quad(
                    tri,
                    (x - 13.0, y),
                    (x + 22.0, y - 32.0),
                    (x + w - 36.0, y - 32.0),
                    (x + w + 13.0, y),
                    0x634149ff,
                );
                rect(x - 16.0, y - 2.0, w + 32.0, 8.0, 0x362733ff);
            }
        }
        rect(x - 9.0, y - 1.0, w + 18.0, 2.0, 0xf3c08a80);
        // Timber posts, foundation stone and roof-edge detail.
        for px in [x + 5.0, x + w * 0.69] {
            rect(px, y + 3.0, 3.0, h - 3.0, 0x382a35a0);
            rect(px + 3.0, y + 3.0, 1.0, h - 3.0, 0xc08a6350);
        }
        for i in 0..(w / 13.0) as usize {
            rect(
                x + i as f32 * 13.0,
                432.0 + (i % 2) as f32 * 2.0,
                11.0,
                5.0,
                0x8d6a5d65,
            );
        }
        if roof == 0 {
            // Thin drifting chimney wisps, deterministic and bounded.
            for i in 0..5 {
                let t = (time * 0.16 + i as f32 / 5.0).fract();
                let px = x + w * 0.65 + 4.0 + t * 22.0 + (time + i as f32).sin() * 2.0;
                let py = y - 50.0 - t * 42.0;
                let alpha = ((1.0 - t) * 28.0) as u32;
                grad(
                    px - 4.0 - t * 5.0,
                    py,
                    8.0 + t * 10.0,
                    7.0,
                    0xd7b8b000,
                    0xd7b8b000 | alpha,
                );
            }
        }
        for j in 0..windows {
            let wx = x + 15.0 + j as f32 * 33.0;
            grad(wx - 10.0, y + 12.0, 38.0, 49.0, 0xffba6424, 0xffba6400);
            rect(wx - 2.0, y + 22.0, 21.0, 24.0, 0x392932ff);
            rect(wx, y + 24.0, 17.0, 20.0, 0xffd798ff);
            rect(wx - 3.0, y + 45.0, 23.0, 2.0, 0xc69065ff);
            rect(wx + 8.0, y + 24.0, 1.0, 20.0, 0x916044ff);
            rect(wx, y + 33.0, 17.0, 1.0, 0x916044ff);
        }
        rect(x + w - 35.0, 400.0, 19.0, 40.0, 0x2e242fff);
        rect(x + w - 32.0, 404.0, 2.0, 36.0, 0xd69b6890);
    }
    // A central covered gathering space: architectural study, not interaction.
    grad(378.0, 370.0, 164.0, 50.0, 0xffc0782e, 0xffc07800);
    rect(383.0, 373.0, 150.0, 5.0, 0x302430ff);
    for x in [385.0, 528.0] {
        rect(x, 378.0, 4.0, 42.0, 0x3c2b37ff);
    }
    rect(427.0, 398.0, 60.0, 4.0, 0xe1ac75ff);
    rect(432.0, 402.0, 3.0, 18.0, 0x49313eff);
    rect(479.0, 402.0, 3.0, 18.0, 0x49313eff);
    rect(455.0, 382.0, 6.0, 9.0, 0xffe3a5ff);
    for (x, y) in [(325.0, 376.0), (574.0, 382.0), (742.0, 368.0)] {
        rect(x, y, 2.0, 64.0, 0x362831ff);
        grad(x - 24.0, y - 4.0, 50.0, 58.0, 0xffc77c20, 0xffc77c00);
        rect(x - 3.0, y - 4.0, 8.0, 9.0, 0xffdfabff);
    }
    // Small background planters and stored wood; never block the player.
    for x in [73.0, 278.0, 622.0, 804.0] {
        rect(x, 429.0, 18.0, 11.0, 0x79523eff);
        rect(x - 1.0, 427.0, 20.0, 3.0, 0xb38259ff);
        for j in 0..3 {
            let px = x + 4.0 + j as f32 * 5.0;
            let sway = (time * 1.8 + px).sin() * 1.5;
            tri(
                (px - 3.0, 428.0),
                (px + sway, 418.0 - j as f32),
                (px + 4.0, 428.0),
                0x8b9160ff,
            );
        }
    }
    grad(0.0, 428.0, 960.0, 112.0, 0x271b2200, 0x271b22ff);
}
fn drifting_haze(grad: GradientFn, time: f32, shift: f32, clear: u32, tint: u32) {
    for i in 0..3 {
        let x = (time * (4.0 + i as f32) + i as f32 * 390.0).rem_euclid(1350.0) - 390.0 - shift;
        let y = 240.0 + i as f32 * 36.0;
        grad(x, y, 390.0, 18.0, clear, tint);
        grad(x, y + 18.0, 390.0, 18.0, tint, clear);
    }
}
pub fn background(study: Study, rect: RectFn, tri: TriFn, grad: GradientFn, x: f32, time: f32) {
    match study {
        Study::Original => crate::scene::background(rect, tri, x),
        Study::Cobalt => cobalt(rect, tri, grad, x, time),
        Study::Violet => violet(rect, tri, grad, x, time),
        Study::Refuge => refuge(rect, tri, grad, time),
    }
}
