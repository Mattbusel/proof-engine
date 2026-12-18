//! Render a periodic camera orbit around a Lorenz trace to a PPM sequence.
use glam::Vec3;
use proof_engine::math::attractors::{rk4_step, AttractorType};
use std::io::{Result, Write};
fn main() -> Result<()> {
    let a: Vec<_> = std::env::args().skip(1).collect();
    let [dir, w, n] = a.as_slice() else {
        eprintln!("expected NEW_DIRECTORY WIDTH FRAMES");
        std::process::exit(2)
    };
    let num = |s: &str| s.parse::<usize>().unwrap_or_default();
    let (w, n) = (num(w), num(n));
    if !(160..=3840).contains(&w) || w % 32 != 0 || !(2..=900).contains(&n) {
        std::process::exit(2)
    }
    std::fs::create_dir(dir)?;
    let h = w * 9 / 16;
    let mut s = Vec3::new(0.1, 0., 0.);
    let points: Vec<_> = (0..81000)
        .map(|_| {
            s = rk4_step(AttractorType::Lorenz, s, 0.004);
            s
        })
        .skip(1000)
        .collect();
    for f in 0..n {
        let (sn, cs) = (std::f32::consts::TAU * f as f32 / n as f32).sin_cos();
        let mut pixels = vec![0u8; w * h * 3];
        for p in &points {
            let x = (w as f32 * 0.5 + (cs * p.x + sn * p.y) * h as f32 / 51.) as i32;
            let y = (h as f32 * (0.5 - (p.z - 25.) / 52.)) as i32;
            let color = if p.x < 0. { [3, 21, 34] } else { [37, 11, 4] };
            for (dx, dy, scale) in [(0, 0, 1), (-1, 0, 4), (1, 0, 4), (0, 1, 4), (0, -1, 4)] {
                let (x, y) = (x + dx, y + dy);
                if (0..w as i32).contains(&x) && (0..h as i32).contains(&y) {
                    let i = 3 * (y as usize * w + x as usize);
                    for k in 0..3 {
                        pixels[i + k] = pixels[i + k].saturating_add(color[k] / scale);
                    }
                }
            }
        }
        let mut file = std::fs::File::create(format!("{dir}/{f:04}.ppm"))?;
        write!(file, "P6\n{w} {h}\n255\n")?;
        file.write_all(&pixels)?;
    }
    Ok(())
}
