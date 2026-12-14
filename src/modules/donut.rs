//! Spinning 3D donut animation for the ASCII logo.
//!
//! The logo is wrapped around the surface of a torus, which is rotated in 3D
//! and projected onto the terminal with perspective and simple diffuse
//! lighting. Activated with `infors --donut`.

use std::io::{IsTerminal, Write};
use std::thread;
use std::time::Duration;

use std::collections::HashMap;

const TAU: f64 = std::f64::consts::TAU;

/// Luminance ramp used where the logo texture is transparent.
const SHADES: &[u8] = b".,-~:;=!*#$@";

const MAJOR_RADIUS: f64 = 1.0;
const MINOR_RADIUS: f64 = 0.45;
const CAMERA_DISTANCE: f64 = 3.2;

const THETA_STEP: f64 = 0.05;
const PHI_STEP: f64 = 0.03;

/// Direction the light comes from (roughly upper-left, slightly in front).
const LIGHT: [f64; 3] = [0.35, 0.5, -0.79];

const FRAME_DELAY: Duration = Duration::from_millis(33);

#[derive(Clone, Copy)]
struct Vec3 {
    x: f64,
    y: f64,
    z: f64,
}

/// Rotates a point around the X axis, then around the Y axis.
fn rotate(p: Vec3, angle_x: f64, angle_y: f64) -> Vec3 {
    let (sin_x, cos_x) = angle_x.sin_cos();
    let y = p.y * cos_x - p.z * sin_x;
    let z = p.y * sin_x + p.z * cos_x;

    let (sin_y, cos_y) = angle_y.sin_cos();
    Vec3 {
        x: p.x * cos_y + z * sin_y,
        y,
        z: -p.x * sin_y + z * cos_y,
    }
}

/// The logo, prepared for use as a torus texture.
struct Logo {
    rows: Vec<Vec<char>>,
    width: usize,
    height: usize,
}

impl Logo {
    fn new(text: &str) -> Self {
        let cleaned = strip_color_placeholders(&crate::ansi::strip(text));
        let mut rows: Vec<Vec<char>> = cleaned
            .lines()
            .map(|line| {
                line.trim_end_matches('\r')
                    .replace('\t', "    ")
                    .chars()
                    .collect()
            })
            .collect();

        while rows
            .last()
            .map(|row| row.iter().all(|c| c.is_whitespace()))
            .unwrap_or(false)
        {
            rows.pop();
        }

        if rows.is_empty() {
            rows.push("infors".chars().collect());
        }

        let width = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let height = rows.len().max(1);

        Self {
            rows,
            width,
            height,
        }
    }

    /// Samples the logo at normalized coordinates `u`/`v` in `[0, 1)`.
    ///
    /// Returns `None` where the logo is empty so the donut shading shows through.
    fn sample(&self, u: f64, v: f64) -> Option<char> {
        let row_index = ((v * self.height as f64) as usize) % self.rows.len();
        let row = &self.rows[row_index];
        if row.is_empty() {
            return None;
        }

        let col_index = ((u * self.width as f64) as usize) % row.len();
        let ch = row[col_index];
        if ch.is_whitespace() { None } else { Some(ch) }
    }
}

/// Removes `${c1}`-style color placeholders from ASCII art.
fn strip_color_placeholders(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '$' && chars.peek() == Some(&'{') {
            chars.next(); // consume '{'
            for next in chars.by_ref() {
                if next == '}' {
                    break;
                }
            }
        } else {
            output.push(ch);
        }
    }

    output
}

/// Renders one frame of the spinning logo donut.
///
/// `palette` contains ANSI color codes; when empty the frame is plain text.
pub fn render_frame(
    logo: &str,
    angle_x: f64,
    angle_y: f64,
    width: usize,
    height: usize,
    palette: &[&str],
) -> Vec<String> {
    let width = width.max(8);
    let height = height.max(6);
    let logo = Logo::new(logo);

    let mut zbuffer = vec![0.0f64; width * height];
    let mut cells = vec![(' ', usize::MAX); width * height];

    // Fit the torus inside the viewport. Terminal cells are roughly twice as
    // tall as they are wide, so the vertical scale is halved to keep the
    // donut looking round.
    let max_projected_radius = (MAJOR_RADIUS + MINOR_RADIUS) / CAMERA_DISTANCE;
    let scale_x = (width as f64 * 0.44) / max_projected_radius;
    let scale_y = (scale_x * 0.5).min((height as f64 * 0.44) / max_projected_radius);

    let mut theta = 0.0;
    while theta < TAU {
        let (sin_theta, cos_theta) = theta.sin_cos();
        let mut phi = 0.0;

        while phi < TAU {
            let (sin_phi, cos_phi) = phi.sin_cos();

            let ring = MAJOR_RADIUS + MINOR_RADIUS * cos_phi;
            let point = Vec3 {
                x: ring * cos_theta,
                y: ring * sin_theta,
                z: MINOR_RADIUS * sin_phi,
            };
            let normal = Vec3 {
                x: cos_phi * cos_theta,
                y: cos_phi * sin_theta,
                z: sin_phi,
            };

            let rotated_point = rotate(point, angle_x, angle_y);
            let rotated_normal = rotate(normal, angle_x, angle_y);

            let perspective = 1.0 / (CAMERA_DISTANCE - rotated_point.z);
            let screen_x = width as f64 / 2.0 + rotated_point.x * perspective * scale_x;
            let screen_y = height as f64 / 2.0 - rotated_point.y * perspective * scale_y;

            phi += PHI_STEP;

            if screen_x < 0.0 || screen_y < 0.0 {
                continue;
            }

            let x = screen_x as usize;
            let y = screen_y as usize;
            if x >= width || y >= height {
                continue;
            }

            let index = y * width + x;
            if perspective <= zbuffer[index] {
                continue;
            }
            zbuffer[index] = perspective;

            let luminance = (rotated_normal.x * LIGHT[0]
                + rotated_normal.y * LIGHT[1]
                + rotated_normal.z * LIGHT[2])
                .clamp(0.0, 1.0);
            let shade_index =
                ((luminance * (SHADES.len() - 1) as f64).round() as usize).min(SHADES.len() - 1);
            let shade = SHADES[shade_index] as char;

            let u = theta / TAU;
            let v = phi / TAU;
            let glyph = logo.sample((u * 2.0) % 1.0, v).unwrap_or(shade);

            let color = if palette.is_empty() {
                usize::MAX
            } else {
                ((u * palette.len() as f64 * 2.0) as usize) % palette.len()
            };
            cells[index] = (glyph, color);
        }

        theta += THETA_STEP;
    }

    let mut lines = Vec::with_capacity(height);
    for y in 0..height {
        let mut line = String::new();
        let mut current_color = usize::MAX;

        for x in 0..width {
            let (glyph, color) = cells[y * width + x];

            if palette.is_empty() {
                line.push(glyph);
                continue;
            }

            if color != current_color {
                if current_color != usize::MAX {
                    line.push_str("\x1b[0m");
                }
                if color != usize::MAX {
                    line.push_str(palette[color]);
                }
                current_color = color;
            }
            line.push(glyph);
        }

        if !palette.is_empty() && current_color != usize::MAX {
            line.push_str("\x1b[0m");
        }

        let line = if palette.is_empty() {
            line.trim_end().to_string()
        } else {
            line
        };
        lines.push(line);
    }

    lines
}

/// Runs the donut animation against the terminal.
///
/// When stdout is not a terminal (pipes, CI) a single frame is printed and the
/// function returns instead of looping forever.
pub fn run(logo: &str, colors: &HashMap<&str, &str>, use_color: bool) {
    let interactive = std::io::stdout().is_terminal();

    // Plain output when piped or when the user asked for no color.
    let palette = if interactive && use_color && std::env::var_os("NO_COLOR").is_none() {
        ordered_palette(colors)
    } else {
        Vec::new()
    };
    let palette_refs: Vec<&str> = palette.iter().map(String::as_str).collect();
    let (width, height) = viewport();
    let mut angle_x = 0.0;
    let mut angle_y = 0.0;
    let mut first = true;

    loop {
        let frame = render_frame(logo, angle_x, angle_y, width, height, &palette_refs);

        if interactive && !first {
            print!("\x1b[{}A", frame.len());
        }
        for line in &frame {
            println!("{line}");
        }
        let _ = std::io::stdout().flush();

        if !interactive {
            return;
        }

        first = false;
        thread::sleep(FRAME_DELAY);
        angle_x += 0.10;
        angle_y += 0.05;
    }
}

/// Collects the distro palette in `c1..c16` order.
fn ordered_palette(colors: &HashMap<&str, &str>) -> Vec<String> {
    let mut palette = Vec::new();

    for index in 1..=16 {
        let key = format!("c{index}");
        if let Some(code) = colors.get(key.as_str()) {
            palette.push((*code).to_string());
        }
    }

    palette
}

/// Terminal viewport in character cells, with sensible fallbacks.
fn viewport() -> (usize, usize) {
    match terminal_size() {
        Some((columns, rows)) => (
            columns.saturating_sub(2).clamp(20, 110),
            rows.saturating_sub(1).clamp(8, 45),
        ),
        None => (80, 24),
    }
}

#[cfg(unix)]
fn terminal_size() -> Option<(usize, usize)> {
    #[repr(C)]
    struct Winsize {
        ws_row: u16,
        ws_col: u16,
        ws_xpixel: u16,
        ws_ypixel: u16,
    }

    let mut size = Winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };

    // SAFETY: `size` is a valid, writable `Winsize` for the duration of the call.
    let result = unsafe {
        libc::ioctl(
            libc::STDOUT_FILENO,
            libc::TIOCGWINSZ,
            &mut size as *mut Winsize,
        )
    };

    if result == 0 && size.ws_col > 0 && size.ws_row > 0 {
        Some((size.ws_col as usize, size.ws_row as usize))
    } else {
        None
    }
}

#[cfg(not(unix))]
fn terminal_size() -> Option<(usize, usize)> {
    let columns = std::env::var("COLUMNS").ok()?.parse().ok()?;
    let rows = std::env::var("LINES").ok()?.parse().ok()?;
    Some((columns, rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_piped_input_with_crlf_and_ansi() {
        let piped = "\x1b[31mAB\x1b[0m\r\nCD\r\n";
        let frame = render_frame(piped, 0.3, 0.1, 32, 14, &[]);
        let joined = frame.join("");
        assert!(joined.contains('A') || joined.contains('B'));
        assert!(joined.contains('C') || joined.contains('D'));
    }

    #[test]
    fn strips_color_placeholders() {
        assert_eq!(
            strip_color_placeholders("${c1}hello ${c2}world${reset}"),
            "hello world"
        );
        assert_eq!(
            strip_color_placeholders("no placeholders"),
            "no placeholders"
        );
    }

    #[test]
    fn frame_has_requested_dimensions() {
        let frame = render_frame("##", 0.0, 0.0, 40, 16, &[]);
        assert_eq!(frame.len(), 16);
        assert!(frame.iter().all(|line| line.chars().count() <= 40));
    }

    #[test]
    fn frame_is_deterministic() {
        let first = render_frame("##", 1.2, 0.4, 30, 12, &[]);
        let second = render_frame("##", 1.2, 0.4, 30, 12, &[]);
        assert_eq!(first, second);
    }

    #[test]
    fn animation_changes_between_angles() {
        let first = render_frame("##", 0.0, 0.0, 40, 16, &[]);
        let second = render_frame("##", 0.8, 0.3, 40, 16, &[]);
        assert_ne!(first, second);
    }

    #[test]
    fn renders_something_visible() {
        let frame = render_frame("##", 0.5, 0.25, 40, 16, &[]);
        let painted: usize = frame
            .iter()
            .map(|line| line.chars().filter(|c| *c != ' ').count())
            .sum();
        assert!(
            painted > 20,
            "expected a visible donut, got {painted} painted cells"
        );
    }

    #[test]
    fn applies_palette_colors() {
        let palette = ["\x1b[1;31m", "\x1b[1;32m"];
        let frame = render_frame("##", 0.5, 0.25, 40, 16, &palette);
        let joined = frame.join("\n");
        assert!(joined.contains("\x1b[1;31m") || joined.contains("\x1b[1;32m"));
        assert!(joined.contains("\x1b[0m"));
    }

    #[test]
    fn empty_logo_falls_back() {
        let frame = render_frame("   \n  ", 0.0, 0.0, 30, 12, &[]);
        let painted: usize = frame
            .iter()
            .map(|line| line.chars().filter(|c| *c != ' ').count())
            .sum();
        assert!(painted > 0);
    }
}
