//! Pictures with sprites side by side: 24 x 21 dots each, without gaps.

use cc_assets::sheet::{Sheet, Sprite};
use cc_vic::sprite::{self, HEIGHT, WIDTH};
use cc_vic::{COLODORE, Color};

use crate::Found;

/// Pictures with more dots are no sprites.
const MOST: usize = 4096;

/// Width, and the dots as colours. None: nothing is there.
pub fn pixels(data: &[u8]) -> Result<(usize, Vec<Option<Color>>), String> {
    let (w, h, dots) = colors(data)?;
    if w % WIDTH != 0 || h % HEIGHT != 0 {
        return Err(cc_lang::t!("sprites are side by side in a picture, {WIDTH} x {HEIGHT} dots each. This one has {w} x {h} dots"));
    }
    Ok((w, dots))
}

/// Width, height, and the dots as the nearest colours of the C64. None: nothing is there.
pub fn colors(data: &[u8]) -> Result<(usize, usize, Vec<Option<Color>>), String> {
    let no = |e: png::DecodingError| cc_lang::t!("this PNG picture can't be read: {e}");
    let mut d = png::Decoder::new(std::io::Cursor::new(data));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().map_err(no)?;
    let (w, h) = (r.info().width as usize, r.info().height as usize);
    if w > MOST || h > MOST || w == 0 || h == 0 {
        return Err(cc_lang::t!("this picture has {w} x {h} dots; up to {MOST} on each side are possible"));
    }
    let mut bytes = vec![0; r.output_buffer_size().ok_or_else(|| cc_lang::t!("this picture is too big"))?];
    let info = r.next_frame(&mut bytes).map_err(no)?;
    let size = info.color_type.samples();
    let mut known = std::collections::HashMap::new();
    let mut near = |c: [u8; 3]| *known.entry(c).or_insert_with(|| Color::nearest(c, &COLODORE));
    let dots = bytes[..info.buffer_size()].chunks(size).map(|p| match *p {
        [l, a] => (a >= 128).then(|| near([l, l, l])),
        [r, g, b, a] => (a >= 128).then(|| near([r, g, b])),
        _ => None,
    });
    Ok((w, h, dots.collect()))
}

pub fn read(data: &[u8], sheet: &Sheet) -> Result<Found, String> {
    let (w, dots) = pixels(data)?;
    let mut count = [0_usize; 16];
    dots.iter().flatten().for_each(|c| count[*c as usize] += 1);
    let mut colors: Vec<Color> = Color::ALL.into_iter().filter(|c| count[*c as usize] > 0).collect();
    colors.sort_by_key(|c| std::cmp::Reverse(count[*c as usize]));
    // What is the background? What isn't there; or the color of the corner.
    let clear = dots.iter().any(Option::is_none);
    let background = if clear { sheet.background } else { dots[0].unwrap_or_default() };
    if !clear {
        colors.retain(|c| *c != background);
    }
    let multi = colors.len() > 1;
    if colors.len() > 3 {
        return Err(cc_lang::t!("a sprite can have 3 colors besides its background, and here are {}: {}", colors.len(), names(&colors)));
    }
    let columns = sprite::columns(multi);
    let step = WIDTH / columns;
    if multi && dots.chunks(2).any(|p| p[0] != p[1]) {
        return Err(cc_lang::t!("with more than one color ({}) two dots side by side must be the same: multicolor dots are twice as wide", names(&colors)));
    }
    // The shared colors that are used already, then the sprite's own.
    let used = sheet.sprites.iter().any(|s| s.multicolor);
    let mut shared = [sheet.multicolor0, sheet.multicolor1];
    let mut own = colors.iter().copied().filter(|c| !multi || !shared.contains(c)).collect::<Vec<_>>();
    if multi && own.len() > 1 {
        if used {
            return Err(cc_lang::t!(
                "its colors are {}, and the shared ones of this file are {} and {}. Only one can be another: use a new file for them",
                names(&colors),
                shared[0].name(),
                shared[1].name()
            ));
        }
        own = vec![colors[0]];
        shared = [colors[1], colors.get(2).copied().unwrap_or(shared[1])];
    }
    let own = own.first().copied().unwrap_or(if multi { Color::White } else { colors.first().copied().unwrap_or(Color::White) });
    let dot = |c: Option<Color>| match c {
        None => 0,
        Some(c) if !clear && c == background => 0,
        Some(_) if !multi => 1,
        Some(c) if c == shared[0] => 1,
        Some(c) if c == shared[1] => 3,
        Some(_) => 2,
    };
    let mut shapes = vec![];
    for y in (0..dots.len() / w).step_by(HEIGHT) {
        for x in (0..w).step_by(WIDTH) {
            let d: Vec<u8> = (0..HEIGHT).flat_map(|r| (0..columns).map(move |c| (x + c * step, y + r))).map(|(x, y)| dot(dots[y * w + x])).collect();
            shapes.push(sprite::shape(&d, multi));
        }
    }
    // The last row of a sheet is often not full.
    while shapes.len() > 1 && shapes.last() == Some(&[0; 63]) {
        shapes.pop();
    }
    Ok(Found { sprites: vec![crate::sprite(own, multi, shapes)], shared: multi.then_some([background, shared[0], shared[1]]) })
}

fn names(colors: &[Color]) -> String {
    colors.iter().map(|c| c.name()).collect::<Vec<_>>().join(", ")
}

/// All frames in a row, and those of the overlay below. The background is transparent.
pub fn write(sheet: &Sheet, s: &Sprite) -> Result<Vec<u8>, String> {
    const CLEAR: u8 = 16;
    let w = s.frames.len() * WIDTH;
    let mut rows = vec![];
    let mut row = |shapes: Vec<&[u8; 63]>, multi: bool, inks: [u8; 4]| {
        let all: Vec<Vec<u8>> = shapes.iter().map(|x| sprite::dots(x, multi)).collect();
        let columns = sprite::columns(multi);
        for y in 0..HEIGHT {
            for d in &all {
                rows.extend((0..WIDTH).map(|x| inks[d[y * columns + x * columns / WIDTH] as usize]));
            }
        }
    };
    let color = s.color as u8;
    let inks = if s.multicolor { [CLEAR, sheet.multicolor0 as u8, color, sheet.multicolor1 as u8] } else { [CLEAR, color, color, color] };
    row(s.frames.iter().map(|f| &f.shape).collect(), s.multicolor, inks);
    if let Some(c) = s.overlay {
        row(s.frames.iter().map(|f| &f.overlay).collect(), false, [CLEAR, c as u8, c as u8, c as u8]);
    }
    let mut file = vec![];
    let no = |e: png::EncodingError| e.to_string();
    let mut e = png::Encoder::new(&mut file, w as u32, (rows.len() / w) as u32);
    e.set_color(png::ColorType::Indexed);
    e.set_depth(png::BitDepth::Eight);
    e.set_palette(COLODORE.iter().copied().chain([[0; 3]]).flatten().collect::<Vec<u8>>());
    e.set_trns([255; 16].into_iter().chain([0]).collect::<Vec<u8>>());
    let mut out = e.write_header().map_err(no)?;
    out.write_image_data(&rows).map_err(no)?;
    out.finish().map_err(no)?;
    Ok(file)
}
