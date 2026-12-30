//! Draws a small model the way the games' own menus show one: from a little
//! above and to one side, in soft light, filling a square on a clear
//! ground. It is a plain software renderer, enough for a hat of a few
//! thousand triangles, and needs no graphics card.

use crate::output::Shown;
use std::rc::Rc;

/// The side of the picture, and how many points a pixel is tried at each
/// way, which smooths the edges.
const SIDE: usize = 256;
const FINE: usize = 3;
/// The part of the square the model fills.
const FILLED: f32 = 0.94;
/// How far the model is turned to the side and tipped towards the viewer, in
/// degrees.
const TURN: f32 = 32.0;
const TIP: f32 = 20.0;
/// How far away the viewer is, in sizes of the model.
const AWAY: f32 = 5.0;
/// Where the light comes from, seen from the viewer: left, above and in
/// front. And how much light there is from everywhere, from above and from
/// there.
const LIGHT: [f32; 3] = [-0.45, 0.65, 0.61];
const EVERYWHERE: f32 = 0.52;
const ABOVE: f32 = 0.16;
const FROM_LIGHT: f32 = 0.52;
/// The games light their models brightly and keep the pictures on them dark
/// to match, so a colour is lifted by this power.
const LIFT: f32 = 0.85;
/// Less cover than this is a hole in a picture that has holes.
const HOLE: f32 = 0.5;
/// How much of a glass's edge is seen where it turns away from the viewer,
/// and how fast that fades towards its middle. Dark glass, as the Firefly
/// Jar's, wouldn't be seen on a dark page otherwise.
const RIM: f32 = 0.55;
const RIM_FADES: i32 = 2;

/// A picture on a model, as RGBA in the rows the game keeps it in.
pub struct Texture {
    pub rgba: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

/// How a picture's alpha is meant.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cover {
    Solid,
    /// It has holes where it covers little.
    Holes,
    /// What is behind it shows through.
    Through,
    /// It is light, and brightens what is behind it.
    Light,
}

/// What a part of a model looks like.
#[derive(Clone)]
pub struct Look {
    pub picture: Option<Rc<Texture>>,
    pub tint: [f32; 4],
    pub cover: Cover,
    /// How much it shines by itself.
    pub glow: f32,
    /// How much of a gleam it has.
    pub gleam: f32,
    /// How much of the gleam and the surroundings each place shows, in the
    /// picture's green.
    pub polish: Option<Rc<Texture>>,
    /// How much each place shines by itself, in its own colour, on top of the
    /// light that falls on it.
    pub shine: Option<Rc<Texture>>,
    /// Colours it takes on more the further it turns from the viewer.
    pub sheen: Option<Sheen>,
    /// What it mirrors.
    pub surroundings: Option<Surroundings>,
}

/// Colours that change with how a place faces the viewer, as a beetle's do.
#[derive(Clone)]
pub struct Sheen {
    /// How far turned away each colour is at its fullest, from 0 to 1, in
    /// that order, starting at 0.
    pub colours: Vec<(f32, [f32; 3])>,
    /// How much of the part's own colour they change.
    pub strength: f32,
}

impl Sheen {
    fn at(&self, turned: f32) -> [f32; 3] {
        let next = self.colours.iter().position(|&(place, _)| place > turned).unwrap_or(self.colours.len());
        let Some(&(from, colour)) = self.colours.get(next.saturating_sub(1)) else {
            return [1.0; 3];
        };
        let Some(&(to, towards)) = self.colours.get(next) else {
            return colour;
        };
        let part = (turned - from) / (to - from);
        [0, 1, 2].map(|channel| colour[channel] + (towards[channel] - colour[channel]) * part)
    }
}

/// A picture of what is around a part, as a polished ball would show it.
#[derive(Clone)]
pub struct Surroundings {
    pub picture: Rc<Texture>,
    pub strength: f32,
    /// Whether they colour what they are on instead of brightening it.
    pub colouring: bool,
}

pub struct Part {
    pub places: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Colours its own is multiplied by, corner by corner, or none.
    pub colours: Vec<[f32; 4]>,
    pub on_picture: Vec<[f32; 2]>,
    pub triangles: Vec<[u16; 3]>,
    pub look: Look,
}

/// A corner ready to be drawn: where it is on the square, how far away, its
/// normal as the viewer sees it, and where on the picture.
#[derive(Clone, Copy)]
struct Corner {
    at: [f32; 2],
    far: f32,
    normal: [f32; 3],
    colour: [f32; 4],
    on_picture: [f32; 2],
}

/// The model's picture. `None` for a model with nothing to see.
pub fn draw(parts: &[Part]) -> Option<Shown> {
    let seen: Vec<Vec<Corner>> = placed(parts)?;
    let side = SIDE * FINE;
    let mut colours = vec![[0f32; 4]; side * side];
    let mut depths = vec![f32::INFINITY; side * side];
    // What is behind shows through some parts, so those come last.
    let mut order: Vec<usize> = (0..parts.len()).collect();
    order.sort_by_key(|&part| matches!(parts[part].look.cover, Cover::Through | Cover::Light));
    for part in order {
        let look = &parts[part].look;
        for triangle in &parts[part].triangles {
            let corners = triangle.map(|corner| seen[part][usize::from(corner)]);
            fill(corners, look, side, &mut colours, &mut depths);
        }
    }
    if colours.iter().all(|colour| colour[3] == 0.0) {
        return None;
    }
    let mut rgba = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let mut sum = [0f32; 4];
            for row in y * FINE..(y + 1) * FINE {
                for colour in &colours[row * side + x * FINE..][..FINE] {
                    (0..4).for_each(|channel| sum[channel] += colour[channel]);
                }
            }
            let cover = sum[3];
            let byte = |number: f32| (number * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
            // The colours are kept multiplied by their cover.
            let colour = |channel: usize| if cover > 0.0 { byte(sum[channel] / cover) } else { 0 };
            rgba.extend_from_slice(&[colour(0), colour(1), colour(2), byte(cover / (FINE * FINE) as f32)]);
        }
    }
    Some((rgba, SIDE, SIDE))
}

/// Every part's corners turned to the viewer and fitted to the square.
fn placed(parts: &[Part]) -> Option<Vec<Vec<Corner>>> {
    let (turn, tip) = (TURN.to_radians(), TIP.to_radians());
    let turned = |[x, y, z]: [f32; 3]| {
        let (across, near) = (x * turn.cos() + z * turn.sin(), z * turn.cos() - x * turn.sin());
        [across, y * tip.cos() - near * tip.sin(), near * tip.cos() + y * tip.sin()]
    };
    // Only corners a triangle uses count: a part may have others.
    let used = || parts.iter().flat_map(|part| part.triangles.iter().flatten().map(|&corner| turned(part.places[usize::from(corner)])));
    let bounds = |numbers: &mut dyn Iterator<Item = f32>| numbers.fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), number| (low.min(number), high.max(number)));
    let boxed = [0, 1, 2].map(|axis| bounds(&mut used().map(|place| place[axis])));
    let size = boxed.iter().map(|(low, high)| high - low).fold(0.0, f32::max);
    if !(size > 0.0 && size.is_finite()) {
        return None;
    }
    let middle = boxed.map(|(low, high)| (low + high) / 2.0);
    let seen = |place: [f32; 3]| {
        let [x, y, near] = [0, 1, 2].map(|axis| (place[axis] - middle[axis]) / size);
        let away = AWAY - near;
        [x * AWAY / away, y * AWAY / away, away]
    };
    let flat = [0, 1].map(|axis| bounds(&mut used().map(|place| seen(place)[axis])));
    let scale = (SIDE * FINE) as f32 * FILLED / flat.iter().map(|(low, high)| high - low).fold(0.0, f32::max);
    let centre = (SIDE * FINE) as f32 / 2.0;
    let on_square = |place: [f32; 3]| {
        let [x, y, away] = seen(place);
        ([centre + (x - (flat[0].0 + flat[0].1) / 2.0) * scale, centre - (y - (flat[1].0 + flat[1].1) / 2.0) * scale], away)
    };
    Some(
        parts
            .iter()
            .map(|part| {
                let made;
                let normals = if part.normals.len() == part.places.len() {
                    &part.normals
                } else {
                    made = smooth(part);
                    &made
                };
                let corner = |(at, (&place, &normal)): (usize, (&[f32; 3], &[f32; 3]))| {
                    let (on_square, far) = on_square(turned(place));
                    Corner { at: on_square, far, normal: turned(normal), colour: part.colours.get(at).copied().unwrap_or([1.0; 4]), on_picture: part.on_picture.get(at).copied().unwrap_or_default() }
                };
                part.places.iter().zip(normals).enumerate().map(corner).collect()
            })
            .collect(),
    )
}

/// Normals for a part without any: at each corner, those of the triangles
/// that meet there.
fn smooth(part: &Part) -> Vec<[f32; 3]> {
    let mut normals = vec![[0.0; 3]; part.places.len()];
    for triangle in &part.triangles {
        let [a, b, c] = triangle.map(|corner| part.places[usize::from(corner)]);
        let (one, other) = (minus(b, a), minus(c, a));
        let across = [one[1] * other[2] - one[2] * other[1], one[2] * other[0] - one[0] * other[2], one[0] * other[1] - one[1] * other[0]];
        for &corner in triangle {
            (0..3).for_each(|axis| normals[usize::from(corner)][axis] += across[axis]);
        }
    }
    normals
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `vector` one long, or as it is when it has no length.
fn unit(vector: [f32; 3]) -> [f32; 3] {
    let length = dot(vector, vector).sqrt();
    if length > 0.0 { vector.map(|number| number / length) } else { vector }
}

/// Draws a triangle where nothing nearer is.
fn fill(corners: [Corner; 3], look: &Look, side: usize, colours: &mut [[f32; 4]], depths: &mut [f32]) {
    let [a, b, c] = corners.map(|corner| corner.at);
    let twice = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let area = twice(a, b, c);
    if area.abs() < 1e-6 {
        return;
    }
    let span = |axis: usize| {
        let (low, high) = (a[axis].min(b[axis]).min(c[axis]), a[axis].max(b[axis]).max(c[axis]));
        (low - 0.5).ceil().max(0.0) as usize..((high + 0.5).floor().max(0.0) as usize).min(side)
    };
    for y in span(1) {
        for x in span(0) {
            let point = [x as f32 + 0.5, y as f32 + 0.5];
            let parts = [twice(b, c, point) / area, twice(c, a, point) / area, twice(a, b, point) / area];
            if parts.iter().any(|&part| part < 0.0) {
                continue;
            }
            let nearness = parts[0] / corners[0].far + parts[1] / corners[1].far + parts[2] / corners[2].far;
            let (far, at) = (1.0 / nearness, y * side + x);
            if far >= depths[at] {
                continue;
            }
            let shares = [0, 1, 2].map(|corner| parts[corner] / corners[corner].far * far);
            let mix = |number: &dyn Fn(&Corner) -> f32| (0..3).map(|corner| shares[corner] * number(&corners[corner])).sum::<f32>();
            let on_picture = [mix(&|corner| corner.on_picture[0]), mix(&|corner| corner.on_picture[1])];
            let mut colour = [0, 1, 2, 3].map(|channel| look.tint[channel] * mix(&|corner| corner.colour[channel]));
            if let Some(picture) = &look.picture {
                let sampled = sample(picture, on_picture[0], on_picture[1]);
                (0..4).for_each(|channel| colour[channel] *= sampled[channel]);
            }
            let cover = match look.cover {
                Cover::Solid => 1.0,
                Cover::Holes if colour[3] < HOLE => continue,
                Cover::Holes => 1.0,
                Cover::Through | Cover::Light => colour[3].min(1.0),
            };
            let normal = [0, 1, 2].map(|axis| mix(&|corner| corner.normal[axis]));
            let normal = unit(normal);
            if let Some(sheen) = &look.sheen {
                let own = sheen.at(1.0 - normal[2].abs());
                (0..3).for_each(|channel| colour[channel] *= 1.0 + (own[channel] - 1.0) * sheen.strength);
            }
            let polish = look.polish.as_ref().map_or(1.0, |polish| sample(polish, on_picture[0], on_picture[1])[1]);
            if let Some(around) = &look.surroundings {
                // The rows are kept bottom first, so up is further on.
                let mirrored = sample_within(&around.picture, normal[0] * 0.5 + 0.5, normal[1] * 0.5 + 0.5);
                for channel in 0..3 {
                    let shown = mirrored[channel] * around.strength * polish;
                    colour[channel] = (if around.colouring { colour[channel] * (1.0 + shown) } else { colour[channel] + shown }).min(1.0);
                }
            }
            let shine = look.shine.as_ref().map_or([0.0; 4], |shine| sample(shine, on_picture[0], on_picture[1]));
            let light = lit(normal, look.glow, look.gleam * polish);
            let under = colours[at];
            if look.cover == Cover::Light {
                let added = [0, 1, 2].map(|channel| colour[channel] * cover);
                let most = added.into_iter().fold(0.0, f32::max).min(1.0);
                colours[at] = [under[0] + added[0], under[1] + added[1], under[2] + added[2], most + under[3] * (1.0 - most)].map(|number| number.min(1.0));
                continue;
            }
            let rim = if is_glass(look) { RIM * (1.0 - normal[2].abs()).max(0.0).powi(RIM_FADES) * (cover / look.tint[3]).min(1.0) } else { 0.0 };
            let own = [0, 1, 2].map(|channel| {
                let own = (colour[channel].powf(LIFT) * (light.0 + shine[channel]) + light.1).min(1.0);
                own + (pale(look.tint)[channel] - own) * rim
            });
            let cover = cover + (1.0 - cover) * rim;
            for channel in 0..3 {
                colours[at][channel] = own[channel] * cover + under[channel] * (1.0 - cover);
            }
            colours[at][3] = cover + under[3] * (1.0 - cover);
            if look.cover != Cover::Through {
                depths[at] = far;
            }
        }
    }
}

/// Whether a part is glass: evenly see-through by its tint, not a picture
/// that fades out.
fn is_glass(look: &Look) -> bool {
    look.cover == Cover::Through && look.tint[3] > 0.0 && look.tint[3] < 1.0
}

/// A tint's hue, halfway to white.
fn pale([red, green, blue, _]: [f32; 4]) -> [f32; 3] {
    let most = red.max(green).max(blue);
    [red, green, blue].map(|channel| if most > 0.0 { 0.5 + channel / most * 0.5 } else { 1.0 })
}

/// How bright a place with this normal is, and the gleam on it.
fn lit(normal: [f32; 3], glow: f32, gleam: f32) -> (f32, f32) {
    // A part seen from behind is lit as if it faced the viewer.
    let normal = if normal[2] < 0.0 { normal.map(|number| -number) } else { normal };
    let light = unit(LIGHT);
    let facing = dot(normal, light).max(0.0);
    let bright = EVERYWHERE + ABOVE * normal[1] + FROM_LIGHT * facing;
    let between = unit([light[0], light[1], light[2] + 1.0]);
    let gleam = dot(normal, between).max(0.0).powi(24) * gleam;
    (bright + (1.0 - bright).max(0.0) * glow, gleam)
}

/// The same without repeating, for a picture that ends at its edges.
fn sample_within(picture: &Texture, across: f32, down: f32) -> [f32; 4] {
    let within = |place: f32, side: usize| place.clamp(0.5 / side as f32, 1.0 - 0.5 / side as f32);
    sample(picture, within(across, picture.width), within(down, picture.height))
}

/// The picture's colour at a place on it, which repeats past its edges,
/// between the four nearest pixels.
fn sample(picture: &Texture, across: f32, down: f32) -> [f32; 4] {
    let (x, y) = ((across - across.floor()) * picture.width as f32 - 0.5, (down - down.floor()) * picture.height as f32 - 0.5);
    let (left, top) = (x.floor(), y.floor());
    let mut colour = [0.0; 4];
    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        let share = |part: f32, more: i32| if more == 1 { part } else { 1.0 - part };
        let weight = share(x - left, dx) * share(y - top, dy);
        let column = (left as i32 + dx).rem_euclid(picture.width as i32) as usize;
        let row = (top as i32 + dy).rem_euclid(picture.height as i32) as usize;
        let pixel = &picture.rgba[(row * picture.width + column) * 4..][..4];
        (0..4).for_each(|channel| colour[channel] += weight * f32::from(pixel[channel]) / 255.0);
    }
    colour
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(tint: [f32; 4], cover: Cover) -> Look {
        Look { picture: None, tint, cover, glow: 0.0, gleam: 0.0, polish: None, shine: None, sheen: None, surroundings: None }
    }

    /// A square `half` to each side of the middle, facing `near`, as far
    /// that way as given.
    fn square(half: f32, near: f32, look: Look) -> Part {
        Part {
            places: vec![[-half, -half, near], [half, -half, near], [half, half, near], [-half, half, near]],
            normals: Vec::new(),
            colours: Vec::new(),
            on_picture: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            look,
        }
    }

    fn pixel((rgba, width, _): &Shown, x: usize, y: usize) -> [u8; 4] {
        rgba[(y * width + x) * 4..][..4].try_into().unwrap()
    }

    const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
    const MIDDLE: usize = SIDE / 2;

    #[test]
    fn a_model_fills_the_square_on_a_clear_ground() {
        let shown = draw(&[square(3.0, 7.0, look(RED, Cover::Solid))]).unwrap();
        assert_eq!((shown.1, shown.2), (SIDE, SIDE));
        assert_eq!(pixel(&shown, 0, 0), [0; 4]);
        assert!(matches!(pixel(&shown, MIDDLE, MIDDLE), [100..=255, 0, 0, 255]));
        let covered: Vec<(usize, usize)> = (0..SIDE * SIDE).filter(|at| shown.0[at * 4 + 3] > 0).map(|at| (at % SIDE, at / SIDE)).collect();
        for axis in [|at: &(usize, usize)| at.0, |at: &(usize, usize)| at.1] {
            let (low, high) = (covered.iter().map(axis).min().unwrap(), covered.iter().map(axis).max().unwrap());
            assert!((low + high).abs_diff(SIDE - 1) <= 2, "{low} to {high}");
            assert!(high - low <= (SIDE as f32 * FILLED) as usize + 1);
        }
    }

    #[test]
    fn what_is_nearer_hides_what_is_behind_unless_it_shows_through() {
        let behind = |cover| {
            let front = square(1.0, 1.0, look([0.0, 0.0, 1.0, 0.5], cover));
            pixel(&draw(&[front, square(1.0, 0.0, look(RED, Cover::Solid))]).unwrap(), MIDDLE, MIDDLE)
        };
        assert!(matches!(behind(Cover::Solid), [0, 0, 100..=255, 255]));
        // Its own pale edge adds a trace of green.
        assert!(matches!(behind(Cover::Through), [40..=255, 0..=20, 40..=255, 255]));
        // Light leaves what is behind as bright as it was.
        assert!(matches!(behind(Cover::Light), [100..=255, 0, 100..=255, 255]));
    }

    #[test]
    fn dark_glass_shows_by_its_edge() {
        // The same dark sheet, seen from the front and nearly from the side.
        let seen = |normal: [f32; 3], tint: [f32; 4]| {
            let sheet = Part { normals: vec![normal; 4], ..square(1.0, 0.0, look(tint, Cover::Through)) };
            pixel(&draw(&[sheet]).unwrap(), MIDDLE, MIDDLE)
        };
        let (tip, turn) = (TIP.to_radians(), TURN.to_radians());
        let front = [-turn.sin() * tip.cos(), tip.sin(), turn.cos() * tip.cos()];
        let side = [turn.cos(), 0.0, turn.sin()];
        let glass = [0.1, 0.2, 0.2, 0.4];
        let (middle, edge) = (seen(front, glass), seen(side, glass));
        assert!(middle[3].abs_diff(102) <= 1, "{middle:?}");
        assert!(edge[3] > middle[3] + 40 && edge[1] > middle[1] + 40, "{middle:?} {edge:?}");
        // A part whose picture fades out by itself is no glass.
        assert_eq!(seen(side, [0.1, 0.2, 0.2, 1.0])[3], 255);
        assert!(seen(side, [0.1, 0.2, 0.2, 1.0])[1] < 80);
    }

    #[test]
    fn a_picture_with_holes_is_clear_where_it_has_none() {
        // The left half of the picture covers nothing.
        let picture = Texture { rgba: [[0, 255, 0, 0], [0, 255, 0, 255]].concat(), width: 2, height: 1 };
        let holed = Look { picture: Some(Rc::new(picture)), ..look([1.0; 4], Cover::Holes) };
        let shown = draw(&[square(1.0, 0.0, holed)]).unwrap();
        assert_eq!(pixel(&shown, MIDDLE - 40, MIDDLE), [0; 4]);
        assert!(matches!(pixel(&shown, MIDDLE + 40, MIDDLE), [0, 100..=255, 0, 255]));
    }

    #[test]
    fn a_part_can_give_off_light_and_change_colour_as_it_turns() {
        let middle = |look| pixel(&draw(&[square(1.0, 0.0, look)]).unwrap(), MIDDLE, MIDDLE);
        let shining = |picture: Option<Texture>| middle(Look { shine: picture.map(Rc::new), ..look([0.2, 0.2, 0.0, 1.0], Cover::Solid) });
        let [red, green, ..] = shining(Some(Texture { rgba: vec![0, 255, 0, 255], width: 1, height: 1 }));
        assert_eq!((red, red < green), (shining(None)[0], true));
        let sheen = Sheen { colours: vec![(0.0, [0.0, 1.0, 0.0]), (0.5, [0.0, 0.0, 1.0])], strength: 1.0 };
        assert_eq!([sheen.at(0.0), sheen.at(0.25), sheen.at(0.9)], [[0.0, 1.0, 0.0], [0.0, 0.5, 0.5], [0.0, 0.0, 1.0]]);
        // The square is turned away by a fifth.
        let [red, green, blue, _] = middle(Look { sheen: Some(sheen), ..look([1.0; 4], Cover::Solid) });
        assert!(red == 0 && green > blue && blue > 0, "{green} {blue}");
    }

    #[test]
    fn a_model_with_nothing_to_see_has_no_picture() {
        assert!(draw(&[]).is_none());
        assert!(draw(&[square(0.0, 0.0, look(RED, Cover::Solid))]).is_none());
        assert!(draw(&[square(f32::MAX, 0.0, look(RED, Cover::Solid))]).is_none());
        assert!(draw(&[square(1.0, 0.0, look([1.0, 1.0, 1.0, 0.0], Cover::Holes))]).is_none());
    }
}
