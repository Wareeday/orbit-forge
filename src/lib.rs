use std::cell::RefCell;
thread_local! {static FRAME: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };}
fn hash(mut n: u32) -> f32 {
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn smooth(x: f32) -> f32 {
    x * x * (3. - 2. * x)
}
fn noise(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let n = (i as i32 + j as i32 * 7537) as u32;
    let u = smooth(x - i);
    let row = |k: u32| mix(hash(k), hash(k.wrapping_add(1)), u);
    mix(row(n), row(n.wrapping_add(7537)), smooth(y - j))
}
fn clouds(mut x: f32, mut y: f32) -> f32 {
    let (mut f, mut a) = (0., 0.5);
    for _ in 0..7 {
        f += noise(x, y) * a;
        (x, y) = (1.65 * x - 1.22 * y, 1.22 * x + 1.65 * y);
        a *= 0.51;
    }
    f
}
const COLORS: [[u32; 5]; 5] = [
    [0x41162a, 0xa73725, 0xf17640, 0xffbd83, 0xfff1d3],
    [0x061c47, 0x105088, 0x209fab, 0x89dfd4, 0xf1ffed],
    [0x251542, 0x593499, 0xa778e4, 0xf3b3e1, 0xffeee3],
    [0x231e18, 0x815c38, 0xd8a65d, 0xfad997, 0xfff8ec],
    [0x101c35, 0x395782, 0x7ba7d9, 0xc3daea, 0xffffff],
];
// Orthographic rays in the planet's tilted coordinate frame. Positive z faces us.
#[no_mangle]
pub fn render(
    w: usize,
    h: usize,
    radius: f32,
    seed: u32,
    palette: usize,
    angle: f32,
    light: f32,
    rings: bool,
    phase: f32,
) -> *const u8 {
    assert!(w <= 4096 && h <= 4096 && radius > 0.);
    let colors = COLORS[palette % 5];
    let s = hash(seed) * 250.;
    let (sn_phase, cs_phase) = phase.sin_cos();
    let spin_cos = 2.6 * cs_phase - 0.65 * sn_phase;
    let spin_sin = 2.6 * sn_phase + 0.65 * cs_phase;
    let (sn, cs) = angle.sin_cos();
    let (lz, lx) = light.sin_cos();
    FRAME.with(|frame| {
        let mut buf = frame.borrow_mut();
        buf.resize(w * h * 4, 0);
        for (i, p) in buf.chunks_exact_mut(4).enumerate() {
            let a = ((i % w) as f32 - w as f32 / 2.) / radius;
            let b = ((i / w) as f32 - h as f32 / 2.) / radius;
            let (x, y) = (a * cs - b * sn, a * sn + b * cs);
            let d = x * x + y * y;
            let z = (1. - d).max(0.).sqrt();
            let grain = hash(i as u32) - 0.5;
            let mut tone = 0.;
            let mut glow = 0.;
            let mut intensity = 0.;
            if d <= 1. {
                let lat = y * 0.965 - z * 0.262;
                let depth = y * 0.262 + z * 0.965;
                let u = s + x * spin_cos + depth * spin_sin;
                let v = lat * 6.;
                let warp = clouds(u, v);
                let turbulence = clouds(u + warp * 3., v + warp * 3.);
                let t = lat + 0.14 * (warp - 0.5) + 0.085 * (turbulence - 0.5);
                let bands = clouds(s, t * 8. + 12.);
                tone = (bands - 0.5) * 2.5
                    + 0.49
                    + (turbulence - 0.5) * 0.8
                    + 0.14 * (noise(t * 164., s) - 0.5)
                    + grain * 0.045;
                let diffuse = (-0.8 * lx * x - 0.6 * lx * y + lz * z).max(0.);
                intensity = 0.025 + diffuse.sqrt() * 1.09;
                glow = (1. - z).powi(4) * (diffuse + 0.05) * 0.95;
            } else if d < 2.6 {
                glow = 0.24 * (-(d - 1.) * 9.).exp() * (-0.8 * x - 0.6 * y + 0.15).max(0.);
            }
            let r = (x * x + y * y / 0.069).sqrt();
            if rings && (1.26..2.03).contains(&r) && (d > 1. || y > 0.) {
                let density = match r {
                    r if r < 1.44 => (r - 1.26) * 2.,
                    r if r < 1.72 => 0.86,
                    r if r < 1.76 => 0.09,
                    r if r < 1.94 => 0.56,
                    r if r < 1.99 => 0.05,
                    _ => 0.28,
                };
                // The ring point is in shadow if its ray toward the sun hits the sphere.
                let toward_sun = -lx * (0.8 * x + 0.6 * y) + lz * y * 3.673;
                let miss = r * r - toward_sun.min(0.).powi(2);
                let shadow = mix(0.13, 1., smooth(((miss - 0.90) * 5.).clamp(0., 1.)));
                let k =
                    (density * (0.48 + noise(r * 146., s) * 0.66 + grain * 0.21) * shadow).min(1.);
                tone = mix(tone, 0.88, k / (k + intensity * 0.3 + 0.001));
                intensity = mix(intensity, 1., k);
            }
            let q = tone.clamp(0., 0.9999) * 4.;
            let j = q as usize;
            for (c, ch) in p[..3].iter_mut().enumerate() {
                let channel = |n: u32| ((n >> (16 - 8 * c)) & 255) as f32;
                *ch = (mix(channel(colors[j]), channel(colors[j + 1]), q.fract()) * intensity
                    + channel(colors[2]) * glow
                    + [6., 7., 13.][c]) as u8;
            }
            p[3] = if d <= 1. {
                255
            } else {
                ((glow + intensity) * 4000.) as u8
            };
        }
        buf.as_ptr()
    })
}
#[test]
fn repeatable() {
    let sample = |seed, rings| {
        render(240, 140, 55., seed, 0, 0.3, 0.4, rings, 0.);
        FRAME.with(|f| f.borrow().clone())
    };
    let a = sample(42, true);
    assert_eq!(a, sample(42, true));
    assert_ne!(a, sample(43, true));
    assert_ne!(a, sample(42, false));
    assert_eq!(a.len(), 240 * 140 * 4);
}
