//! Spinning 3D donut animation for the ASCII logo.
//!
//! The logo is rasterised once into an ink-coverage mask and that mask is what
//! the animation shows: it is drawn as a lit plate that turns in 3D above a
//! spinning torus, and brightness comes from the ink, so the distro logo reads
//! as a silhouette instead of a scattering of strokes. The torus behind it is
//! rotated in 3D and projected with perspective, and its light sets the logo's
//! shading. Activated with `infors --donut`.

use std::io::{IsTerminal, Write};
use std::thread;
use std::time::Duration;

use std::collections::HashMap;

const TAU: f64 = std::f64::consts::TAU;

/// Luminance ramp the ink coverage is shaded with.
const SHADES: &[u8] = b".,-~:;=!*#$@";

const MAJOR_RADIUS: f64 = 1.0;
const MINOR_RADIUS: f64 = 0.45;
const CAMERA_DISTANCE: f64 = 3.2;

const THETA_STEP: f64 = 0.05;
const PHI_STEP: f64 = 0.03;

/// Direction the light comes from (roughly upper-left, slightly in front).
const LIGHT: [f64; 3] = [0.35, 0.5, -0.79];

/// Sub-cells per logo character on each axis in the coverage mask, so sampling
/// an edge interpolates over part of a glyph instead of a whole one.
const MASK_SUPERSAMPLE: usize = 4;

/// Ink coverage below which a sample is background and stays blank.
const INK_CUTOFF: f64 = 0.10;

/// Share of a pixel's brightness that ignores the light, so the part of the
/// logo facing away from it still shows instead of fading into the dark.
const AMBIENT: f64 = 0.55;

/// Share of the frame the logo occupies at most.
const LOGO_FIT: f64 = 0.88;

/// Brightness of the torus behind the logo, from its unlit to its lit side.
const RING_DARK: f64 = 0.02;
const RING_LIGHT: f64 = 0.50;

/// Narrowest the logo gets while it turns through edge-on.
const PLATE_MIN_SCALE: f64 = 0.10;

/// How far the logo's surface bulges towards the viewer, in plate radii.
const DOME: f64 = 0.45;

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

/// The logo, prepared for use as a brightness mask.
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
}

/// The logo as an ink-coverage mask (`0.0` background, `1.0` solid), sampled
/// bilinearly by the renderer.
///
/// Rasterising is the expensive half of the work and the result never changes,
/// so one mask is built per run and reused for every frame.
struct LogoMask {
    width: usize,
    height: usize,
    coverage: Vec<f64>,
}

impl LogoMask {
    fn new(logo: &Logo) -> Self {
        let width = logo.width * MASK_SUPERSAMPLE;
        let height = logo.height * MASK_SUPERSAMPLE;
        let mut coverage = vec![0.0; width * height];

        for (row_index, row) in logo.rows.iter().enumerate() {
            for (column_index, ch) in row.iter().enumerate() {
                let ink = glyph_coverage(*ch);
                if ink <= 0.0 {
                    continue;
                }

                for sub_y in 0..MASK_SUPERSAMPLE {
                    let y = row_index * MASK_SUPERSAMPLE + sub_y;
                    let start = y * width + column_index * MASK_SUPERSAMPLE;
                    for pixel in &mut coverage[start..start + MASK_SUPERSAMPLE] {
                        *pixel = ink;
                    }
                }
            }
        }

        Self {
            width,
            height,
            coverage,
        }
    }

    fn parse(text: &str) -> Self {
        Self::new(&Logo::new(text))
    }

    /// Bilinear sample at normalized coordinates; anything outside the logo is
    /// background rather than the opposite edge, so the logo does not tile.
    fn sample(&self, u: f64, v: f64) -> f64 {
        if self.coverage.is_empty() || !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            return 0.0;
        }

        let x = u * self.width as f64 - 0.5;
        let y = v * self.height as f64 - 0.5;
        let (x0, y0) = (x.floor(), y.floor());
        let fx = x - x0;
        let fy = y - y0;

        let at = |px: f64, py: f64| {
            let px = px.clamp(0.0, self.width as f64 - 1.0) as usize;
            let py = py.clamp(0.0, self.height as f64 - 1.0) as usize;
            self.coverage[py * self.width + px]
        };

        let top = lerp(at(x0, y0), at(x0 + 1.0, y0), fx);
        let bottom = lerp(at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0), fx);
        lerp(top, bottom, fy)
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// How much ink a logo glyph puts on the page, in `[0, 1]`.
///
/// Keeping each glyph's weight means strokes inside the logo keep their own
/// density (a `.` stays faint, a `#` stays solid) instead of the mask
/// collapsing into one flat blob.
fn glyph_coverage(ch: char) -> f64 {
    match ch {
        c if c.is_whitespace() => 0.0,
        '.' | ',' | '\'' | '`' | ':' | ';' | '"' | '-' | '_' | '~' => 0.25,
        '|' | '!' | 'i' | 'j' | 'l' | '/' | '\\' | '(' | ')' | '[' | ']' | '{' | '}' | '<'
        | '>' | '+' | '=' | '*' | '^' | 'v' => 0.55,
        '#' | '@' | '%' | '&' | 'M' | 'W' | 'Q' | 'B' | '8' | '█' | '▓' | '▒' | '░' | '●' | '◆'
        | '★' | '♦' => 1.0,
        _ => 0.82,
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

/// Maps a brightness in `[0, 1]` to a ramp glyph.
fn ramp_glyph(brightness: f64) -> char {
    let index = (brightness.clamp(0.0, 1.0) * (SHADES.len() - 1) as f64).round() as usize;
    SHADES[index.min(SHADES.len() - 1)] as char
}

/// Maps a brightness to a glyph, dropping anything dimmer than the background
/// so the empty space around the logo stays empty.
fn shade_glyph(brightness: f64) -> char {
    if brightness < INK_CUTOFF {
        return ' ';
    }

    ramp_glyph((brightness - INK_CUTOFF) / (1.0 - INK_CUTOFF))
}

/// Keeps `candidate` where it is brighter than what the cell already holds.
fn keep_brighter(cells: &mut [char], index: usize, candidate: char) {
    if candidate == ' ' {
        return;
    }

    let brightness = |ch: char| {
        SHADES
            .iter()
            .position(|shade| *shade as char == ch)
            .unwrap_or(0)
    };
    if cells[index] == ' ' || brightness(candidate) >= brightness(cells[index]) {
        cells[index] = candidate;
    }
}

/// Renders one frame of the spinning logo donut.
///
/// `palette` contains ANSI color codes; when empty the frame is plain text.
fn render_frame(
    mask: &LogoMask,
    angle_x: f64,
    angle_y: f64,
    width: usize,
    height: usize,
    palette: &[&str],
) -> Vec<String> {
    let width = width.max(8);
    let height = height.max(6);

    let mut zbuffer = vec![0.0f64; width * height];
    let mut cells = vec![' '; width * height];
    let mut colors = vec![usize::MAX; width * height];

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
            let shade = ramp_glyph(RING_DARK + (RING_LIGHT - RING_DARK) * luminance);
            let color = if palette.is_empty() {
                usize::MAX
            } else {
                ((theta / TAU * palette.len() as f64) as usize) % palette.len()
            };

            cells[index] = shade;
            colors[index] = color;
        }

        theta += THETA_STEP;
    }

    paint_logo(
        mask,
        angle_y,
        width,
        height,
        palette,
        &mut cells,
        &mut colors,
    );

    let mut lines = Vec::with_capacity(height);
    for y in 0..height {
        let mut line = String::new();
        let mut current_color = usize::MAX;

        for x in 0..width {
            let glyph = cells[y * width + x];
            let color = colors[y * width + x];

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

/// Width of the plate as a share of its full width while it turns: it narrows
/// by the cosine of the angle, and past edge-on the logo is seen from behind,
/// which mirrors it.
fn plate_scale(angle_y: f64) -> f64 {
    angle_y.cos().abs().max(PLATE_MIN_SCALE)
}

/// Draws the logo over the torus as a lit plate that turns around the vertical
/// axis, so the logo itself is what appears to spin.
fn paint_logo(
    mask: &LogoMask,
    angle_y: f64,
    width: usize,
    height: usize,
    palette: &[&str],
    cells: &mut [char],
    colors: &mut [usize],
) {
    let columns = (mask.width / MASK_SUPERSAMPLE).max(1) as f64;
    let rows = (mask.height / MASK_SUPERSAMPLE).max(1) as f64;
    let cell = (width as f64 * LOGO_FIT / columns).min(height as f64 * LOGO_FIT / rows);

    let scale = plate_scale(angle_y);

    // The plate is lit from the viewer's side, upper left, and turning it moves
    // the highlight across the logo.
    let light = Vec3 {
        x: LIGHT[0],
        y: LIGHT[1],
        z: -LIGHT[2],
    };

    let half_columns = columns * cell * 0.5;
    let half_rows = rows * cell * 0.5;

    for y in 0..height {
        for x in 0..width {
            let dx = (x as f64 + 0.5) - width as f64 / 2.0;
            let dy = (y as f64 + 0.5) - height as f64 / 2.0;

            let u = 0.5 + dx / (2.0 * half_columns * scale);
            let v = 0.5 + dy / (2.0 * half_rows);
            let ink = mask.sample(u, v);
            if ink < INK_CUTOFF {
                continue;
            }

            // A shallow dome over the plate gives the logo volume, so the ink
            // is shaded rather than filled flat.
            let nx = DOME * (dx / half_columns).clamp(-1.0, 1.0);
            let ny = DOME * (dy / half_rows).clamp(-1.0, 1.0);
            let length = (nx * nx + ny * ny + 1.0).sqrt();
            let diffuse = ((nx * light.x + ny * light.y + light.z) / length).clamp(0.0, 1.0);
            let brightness = ink * (AMBIENT + (1.0 - AMBIENT) * diffuse);

            let index = y * width + x;
            keep_brighter(cells, index, shade_glyph(brightness));

            if !palette.is_empty() {
                let color = (u * palette.len() as f64) as usize % palette.len();
                if cells[index] != ' ' {
                    colors[index] = color;
                }
            }
        }
    }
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
    let mask = LogoMask::parse(logo);
    let mut angle_x = 0.0;
    let mut angle_y = 0.0;
    let mut first = true;

    loop {
        let frame = render_frame(&mask, angle_x, angle_y, width, height, &palette_refs);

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
        angle_x += 0.03;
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

    fn painted(frame: &[String]) -> usize {
        frame
            .iter()
            .map(|line| line.chars().filter(|c| *c != ' ').count())
            .sum()
    }

    fn arch_like_logo() -> String {
        let mut art = String::new();
        for row in 0..19 {
            for column in 0..38 {
                let inside = column > 19 - row && column < 19 + row;
                art.push(if inside { '#' } else { ' ' });
            }
            art.push('\n');
        }
        art
    }

    #[test]
    fn handles_piped_input_with_crlf_and_ansi() {
        let piped = "\x1b[31mAB\x1b[0m\r\nCD\r\n";
        let mask = LogoMask::parse(piped);
        let frame = render_frame(&mask, 0.3, 0.1, 32, 14, &[]);
        assert!(painted(&frame) > 0);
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
        let mask = LogoMask::parse("##");
        let frame = render_frame(&mask, 0.0, 0.0, 40, 16, &[]);
        assert_eq!(frame.len(), 16);
        assert!(frame.iter().all(|line| line.chars().count() <= 40));
    }

    #[test]
    fn frame_is_deterministic() {
        let mask = LogoMask::parse("##");
        let first = render_frame(&mask, 1.2, 0.4, 30, 12, &[]);
        let second = render_frame(&mask, 1.2, 0.4, 30, 12, &[]);
        assert_eq!(first, second);
    }

    #[test]
    fn animation_changes_between_angles() {
        let mask = LogoMask::parse("##");
        let first = render_frame(&mask, 0.0, 0.0, 40, 16, &[]);
        let second = render_frame(&mask, 0.8, 0.3, 40, 16, &[]);
        assert_ne!(first, second);
    }

    #[test]
    fn renders_something_visible() {
        let mask = LogoMask::parse("##");
        let frame = render_frame(&mask, 0.5, 0.25, 40, 16, &[]);
        assert!(
            painted(&frame) > 20,
            "expected a visible donut, got {} painted cells",
            painted(&frame)
        );
    }

    #[test]
    fn applies_palette_colors() {
        let palette = ["\x1b[1;31m", "\x1b[1;32m"];
        let mask = LogoMask::parse("##");
        let frame = render_frame(&mask, 0.5, 0.25, 40, 16, &palette);
        let joined = frame.join("\n");
        assert!(joined.contains("\x1b[1;31m") || joined.contains("\x1b[1;32m"));
        assert!(joined.contains("\x1b[0m"));
    }

    #[test]
    fn empty_logo_falls_back() {
        let mask = LogoMask::parse("   \n  ");
        let frame = render_frame(&mask, 0.0, 0.0, 30, 12, &[]);
        assert!(painted(&frame) > 0);
    }

    #[test]
    fn mask_marks_ink_and_background() {
        let mask = LogoMask::parse(" # \n # ");
        assert!(mask.sample(0.5, 0.5) > 0.9, "solid glyph should be ink");
        assert_eq!(mask.sample(0.1, 0.5), 0.0, "leading blank should be empty");
        assert_eq!(mask.sample(1.4, 0.5), 0.0, "outside the logo is background");
    }

    #[test]
    fn mask_interpolates_across_an_edge() {
        let mask = LogoMask::parse(" ## ");
        let values: Vec<f64> = (0..=20)
            .map(|step| mask.sample(step as f64 / 20.0, 0.5))
            .collect();
        assert!(values.iter().any(|value| *value > 0.9));
        assert!(values.iter().any(|value| *value < 0.1));
        assert!(
            values.windows(2).any(|pair| pair[0] != pair[1]),
            "expected an interpolated edge, got a hard step"
        );
    }

    #[test]
    fn glyph_coverage_follows_glyph_weight() {
        assert_eq!(glyph_coverage(' '), 0.0);
        assert!(glyph_coverage('.') < glyph_coverage('|'));
        assert!(glyph_coverage('|') < glyph_coverage('#'));
        assert_eq!(glyph_coverage('#'), 1.0);
    }

    #[test]
    fn logo_ink_drives_brightness() {
        // A sparse logo lights far fewer cells than a solid one of equal size:
        // brightness comes from the ink, not from the torus normal alone.
        let sparse =
            LogoMask::parse("                    \n    ##              \n                    ");
        let solid = LogoMask::parse(&format!("{}\n", "##".repeat(20)).repeat(3));

        let sparse_cells = painted_logo(&sparse, 0.0, 60, 24);
        let solid_cells = painted_logo(&solid, 0.0, 60, 24);

        assert!(sparse_cells > 0, "sparse logo should still show");
        assert!(
            sparse_cells * 3 < solid_cells,
            "sparse {sparse_cells} vs solid {solid_cells} painted cells"
        );
    }

    /// Paints the logo onto an empty frame, without the torus behind it.
    fn painted_logo(mask: &LogoMask, angle_y: f64, width: usize, height: usize) -> usize {
        let mut cells = vec![' '; width * height];
        let mut colors = vec![usize::MAX; width * height];
        paint_logo(mask, angle_y, width, height, &[], &mut cells, &mut colors);
        cells.iter().filter(|cell| **cell != ' ').count()
    }

    #[test]
    fn plate_scale_turns_through_edge_on() {
        assert!((plate_scale(0.0) - 1.0).abs() < 1e-9);
        assert!((plate_scale(std::f64::consts::FRAC_PI_2) - PLATE_MIN_SCALE).abs() < 1e-9);
        assert!(
            plate_scale(0.6) < plate_scale(0.2),
            "narrower the further it turns"
        );
        assert!((plate_scale(std::f64::consts::PI) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn logo_narrows_as_it_turns_edge_on() {
        let mask = LogoMask::parse(&arch_like_logo());
        let front = painted_logo(&mask, 0.0, 80, 30);
        let edge = painted_logo(&mask, std::f64::consts::FRAC_PI_2, 80, 30);
        assert!(
            front > edge * 4,
            "front {front} vs edge-on {edge} painted cells"
        );
    }

    #[test]
    fn logo_keeps_its_blank_areas() {
        // The triangle fills about half of its own box, so the box corner stays
        // blank: the picture is the ink, not a filled block.
        let mask = LogoMask::parse(&arch_like_logo());
        let mut cells = vec![' '; 80 * 30];
        let mut colors = vec![usize::MAX; 80 * 30];
        paint_logo(&mask, 0.0, 80, 30, &[], &mut cells, &mut colors);

        assert_ne!(cells[15 * 80 + 40], ' ', "the logo should be painted");
        assert_eq!(
            cells[3 * 80 + 16],
            ' ',
            "a blank top-left corner stays blank"
        );
        assert_eq!(
            cells[3 * 80 + 64],
            ' ',
            "a blank top-right corner stays blank"
        );
    }

    #[test]
    fn torus_keeps_spinning_behind_the_logo() {
        let mask = LogoMask::parse(&arch_like_logo());
        let first = render_frame(&mask, 0.0, 0.0, 80, 30, &[]);
        let second = render_frame(&mask, 0.6, 0.0, 80, 30, &[]);
        assert_ne!(first, second);
    }

    #[test]
    #[ignore = "timing measurement; run with --ignored --nocapture on the target hardware"]
    fn frame_timing() {
        let mask = LogoMask::parse(&arch_like_logo());
        let palette = ["\x1b[1;34m"];
        let frames = 200;
        let started = std::time::Instant::now();
        for index in 0..frames {
            let frame = render_frame(
                &mask,
                index as f64 * 0.03,
                index as f64 * 0.05,
                98,
                29,
                &palette,
            );
            std::hint::black_box(&frame);
        }
        let elapsed = started.elapsed();
        println!(
            "{frames} frames of 98x29 in {elapsed:?} = {:?} per frame",
            elapsed / frames
        );
    }
}
