//! Draws the 65:24 badges out of the camera's own 5:4, 3:2 and 16:9 badges, and the menu lists
//! with the three extra rows, from the unpacked X100VI 1.31 image.
use std::collections::HashMap;

/// Icon table: 16-byte entries of width u16, height u16, count u32, address u64.
const ICONS: usize = 0x68cfb0;
pub const MENU_AT: usize = 0xdbe000;
pub const ICONS_AT: usize = 0xdc8000;
const BLOCK: &[u8] = &[0x9a, 2, 0, 0];

type Step = (u8, Vec<f64>);
type Path = Vec<Step>;
struct Block {
    at: usize,
    commands: Vec<u8>,
    values: Vec<f64>,
}
#[derive(Clone)]
struct Glyph {
    left: f64,
    right: f64,
    paths: Vec<Path>,
}

/// Badge numbers for one style: for L, M and S, the 3:2, 16:9 and 5:4 badges.
const STYLES: [[[usize; 3]; 3]; 3] = [
    [[0xc01, 0xc02, 0xc05], [0xbfc, 0xbfd, 0xc00], [0xc06, 0xc07, 0xc0a]], // menu
    [[0xa91, 0xa92, 0xa95], [0xa8c, 0xa8d, 0xa90], [0xa96, 0xa97, 0xa9a]], // quick menu
    [[0x9ac, 0x9ad, 0x9b0], [0x9a7, 0x9a8, 0x9ab], [0x9b1, 0x9b2, 0x9b5]], // direct
];
/// Icon numbers the firmware never shows on this camera, reused for the new badges.
const FREE: [u64; 9] = [0xe8e, 0xe8f, 0xe90, 0xcf0, 0xcf1, 0xcf2, 0xcf3, 0xcf4, 0xcf5];
/// Three more for the menu list, and the wide 16:9 picture each one stands in for.
const FREE_WIDE: [(u64, u64); 3] = [(0xc6c, 0x3df), (0xc6d, 0x3e2), (0xc6e, 0x3e5)];
/// Order of the entries the lookup code expects.
const ORDER: [u64; 12] = [
    0xcf0, 0xcf1, 0xcf2, 0xcf3, 0xcf4, 0xcf5, 0xe8e, 0xe8f, 0xe90, 0xc6c, 0xc6d, 0xc6e,
];
const COLOUR: u64 = 0xff00_0000;

fn u16_at(d: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(d[at..at + 2].try_into().unwrap())
}
fn u32_at(d: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(d[at..at + 4].try_into().unwrap())
}
fn u64_at(d: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(d[at..at + 8].try_into().unwrap())
}
fn find(d: &[u8], what: &[u8], from: usize) -> Option<usize> {
    d.get(from..)?.windows(what.len()).position(|w| w == what).map(|p| p + from)
}
/// Width, height and address of one icon.
fn entry(d: &[u8], icon: usize) -> (u16, u16, usize) {
    let at = ICONS + 16 * icon;
    (u16_at(d, at), u16_at(d, at + 2), u64_at(d, at + 8) as usize)
}
fn floats(command: u8) -> usize {
    match command {
        2 | 4 => 2,
        12 => 6,
        _ => 0,
    }
}
fn blocks(d: &[u8], address: usize) -> Vec<Block> {
    let end = find(d, b"GVFF", address + 4).unwrap_or(d.len());
    let d = &d[..end];
    let mut found = Vec::new();
    let mut from = address + 0x20;
    while let Some(at) = find(d, BLOCK, from) {
        let (count, size) = (u32_at(d, at + 24) as usize, u32_at(d, at + 28) as usize);
        let start = at + 32 + ((count + 4) & !3);
        found.push(Block {
            at,
            commands: d[at + 32..at + 32 + count].to_vec(),
            values: d[start..start + size / 4 * 4]
                .chunks_exact(4)
                .map(|b| f64::from(f32::from_le_bytes(b.try_into().unwrap())))
                .collect(),
        });
        from = start + size;
    }
    found
}
fn split(block: &Block) -> Vec<Path> {
    let mut paths: Vec<Path> = Vec::new();
    let mut used = 0;
    for &command in &block.commands {
        if command == 2 {
            paths.push(Vec::new());
        }
        let count = floats(command);
        paths
            .last_mut()
            .expect("a path starts with a move")
            .push((command, block.values[used..used + count].to_vec()));
        used += count;
    }
    paths
}
fn tenth(value: f64) -> f64 {
    format!("{value:.1}").parse().unwrap()
}
/// Left, right, top and bottom, rounded to a tenth.
fn bounds(path: &Path) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
    for (_, values) in path {
        for (k, &v) in values.iter().enumerate() {
            let o = k % 2 * 2;
            b[o] = b[o].min(v);
            b[o + 1] = b[o + 1].max(v);
        }
    }
    b.map(tenth)
}
fn map(paths: &[Path], fx: impl Fn(f64) -> f64, fy: impl Fn(f64) -> f64) -> Vec<Path> {
    paths
        .iter()
        .map(|p| {
            p.iter()
                .map(|(c, values)| {
                    let v = values.iter().enumerate();
                    (*c, v.map(|(k, &v)| if k % 2 == 1 { fy(v) } else { fx(v) }).collect())
                })
                .collect()
        })
        .collect()
}
/// An icon's outlines grouped into characters by overlapping width, left to right.
fn glyphs(d: &[u8], icon: usize) -> Vec<Glyph> {
    let mut paths: Vec<Path> = blocks(d, entry(d, icon).2).iter().skip(1).flat_map(split).collect();
    for path in &mut paths {
        path.retain(|(_, values)| !values.is_empty());
    }
    paths.sort_by(|a, b| bounds(a)[0].total_cmp(&bounds(b)[0]));
    let mut found: Vec<Glyph> = Vec::new();
    for path in paths {
        let [left, right, ..] = bounds(&path);
        match found.last_mut() {
            Some(last) if left < last.right - 0.3 => {
                last.right = last.right.max(right);
                last.paths.push(path);
            }
            _ => found.push(Glyph { left, right, paths: vec![path] }),
        }
    }
    found
}
/// `head` (an icon up to its last block's header) with new outlines after it.
fn write(head: &[u8], paths: &[Path], close: bool) -> Vec<u8> {
    let mut commands = Vec::new();
    let mut values = Vec::new();
    for path in paths {
        for (command, v) in path {
            commands.push(*command);
            values.extend(v.iter().flat_map(|&v| (v as f32).to_le_bytes()));
        }
        if close {
            commands.push(0);
        }
    }
    let mut out = head.to_vec();
    let at = out.len() - 8;
    out[at..at + 4].copy_from_slice(&(commands.len() as u32).to_le_bytes());
    out[at + 4..].copy_from_slice(&(values.len() as u32).to_le_bytes());
    let padding = 4 - commands.len() % 4;
    out.extend(commands);
    out.extend(vec![0; padding]);
    out.extend(values);
    out.resize(out.len().next_multiple_of(16), 0);
    out
}
type Badge = (Vec<u8>, u16, u16);
fn badge(d: &[u8], style: usize, size: usize) -> Result<Badge, String> {
    let [three_two, sixteen_nine, _] = STYLES[style][size];
    let (a, b) = (glyphs(d, three_two), glyphs(d, sixteen_nine));
    let mut c = glyphs(d, 0xc05);
    if a.len() != 4 || b.len() != 5 || c.len() != 4 {
        return Err("The camera's badges are not laid out as expected".into());
    }
    if style != 0 {
        // 5:4 is stored differently in the smaller styles, so scale the menu one.
        let height = |g: &Glyph| {
            let b: Vec<_> = g.paths.iter().map(bounds).collect();
            (
                b.iter().map(|b| b[2]).fold(f64::MAX, f64::min),
                b.iter().map(|b| b[3]).fold(f64::MIN, f64::max),
            )
        };
        let ((y0, y1), (z0, z1)) = (height(&c[3]), height(&b[2]));
        let k = (z1 - z0) / (y1 - y0);
        let fit = (b[2].right - b[2].left) / (c[1].right - c[1].left);
        for g in &mut c {
            g.left *= fit;
            g.right *= fit;
            g.paths = map(&g.paths, |x| x * fit, |y| (y - y0) * k + z0);
        }
    }
    let order = [&b[2], &c[1], &b[3], &a[3], &c[3]];
    let gap = (b[3].left - b[2].right).min(1.6);
    let target = STYLES[style][0][1];
    let (width, height, address) = entry(d, target);
    let (left, right) = (b[1].left, f64::from(width) - 1.5);
    let total = order.iter().map(|g| g.right - g.left).sum::<f64>() + gap * 4.0;
    let k = ((right - left) / total).min(1.0);
    let mut x = left;
    let mut out = b[0].paths.clone();
    for g in order {
        let w = g.right - g.left;
        let s = (x + w * k - x) / (g.right - g.left);
        out.extend(map(&g.paths, |v| (v - g.left) * s + x, |y| y));
        x += (w + gap) * k;
    }
    let source = blocks(d, address);
    let last = source.last().ok_or("Empty badge")?;
    let close = last.commands.contains(&0);
    Ok((write(&d[address..last.at + 32], &out, close), width, height))
}
/// The badge for the menu list, whose cell stretches the picture sideways.
fn wide(d: &[u8], size: usize) -> Result<Badge, String> {
    let (blob, width, height) = badge(d, 0, size)?;
    let mut padded = blob.clone();
    padded.extend([0; 64]);
    let source = blocks(&padded, 0);
    let last = source.last().ok_or("Empty badge")?.at;
    let mut out = Vec::new();
    for path in source.iter().skip(1).flat_map(split) {
        let (m, dx) = if bounds(&path)[0] < 49.0 { (0.41, -0.4) } else { (0.42, 12.0) };
        out.extend(map(&[path], |x| x * m + dx, |y| y));
    }
    Ok((write(&blob[..last + 32], &out, false), width, height))
}
/// The icon entries and artwork for `ICONS_AT`, and the menu lists for `MENU_AT`.
pub fn build(d: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
    let mut art = Vec::new();
    let mut entries: HashMap<u64, Vec<u8>> = HashMap::new();
    let mut swap: HashMap<u64, u64> = HashMap::new();
    let mut add = |icon: u64, (blob, width, height): Badge| {
        let mut e = Vec::new();
        e.extend(width.to_le_bytes());
        e.extend(height.to_le_bytes());
        e.extend(1u32.to_le_bytes());
        e.extend(((ICONS_AT + 16 * ORDER.len() + art.len()) as u64).to_le_bytes());
        entries.insert(icon, e);
        art.extend(blob);
    };
    for (i, icon) in FREE.into_iter().enumerate() {
        let (style, size) = (i / 3, i % 3);
        add(icon, badge(d, style, size)?);
        swap.insert(COLOUR | STYLES[style][size][1] as u64, COLOUR | icon);
    }
    let mut wides = HashMap::new();
    for (size, (icon, picture)) in FREE_WIDE.into_iter().enumerate() {
        add(icon, wide(d, size)?);
        wides.insert(picture, COLOUR | icon);
    }
    // The RAW conversion list names its sizes with texts (L, M and S 16:9) in the second column.
    let texts: HashMap<u64, u64> = [0x7f8, 0x978, 0x7fd]
        .into_iter()
        .zip(FREE)
        .map(|(text, icon)| (text, COLOUR | icon))
        .collect();
    let mut icons: Vec<u8> = ORDER.iter().flat_map(|k| entries[k].clone()).collect();
    icons.extend(art);

    // A list is 16-byte rows up to an end row, with a table of 96-byte labels after it. A 65:24
    // row goes after each 16:9 row, with a copy of its label that names the new badges.
    let mut menu = Vec::new();
    for (rows, labels) in [
        (0x18d5be8, 0x18d5d38),
        (0x18f73d0, 0x18f74d0),
        (0x190e4d8, 0x190e628),
        (0x1961898, 0x19619e8),
    ] {
        let n = (labels - rows) / 16 - 1;
        if u32_at(d, rows + 16 * n) != 0x7fff_fffe {
            return Err("The camera's menu lists are not laid out as expected".into());
        }
        let mut names = Vec::new();
        for i in 0..n {
            let row = &d[rows + 16 * i..][..16];
            let label = &d[labels + 96 * i..][..96];
            menu.extend_from_slice(row);
            names.extend_from_slice(label);
            let value = u32_at(row, 0);
            if matches!(value, 2 | 9 | 16) {
                menu.extend((value + 2).to_le_bytes());
                menu.extend([0; 12]);
                for (k, word) in label.chunks_exact(8).enumerate() {
                    let old = u64_at(word, 0);
                    let mut new = swap.get(&old).copied().unwrap_or(old);
                    if k == 1 {
                        new = texts.get(&new).copied().unwrap_or(new);
                    }
                    if k == 2 {
                        new = wides.get(&new).copied().unwrap_or(new);
                    }
                    names.extend(new.to_le_bytes());
                }
            }
        }
        menu.extend_from_slice(&d[rows + 16 * n..][..16]);
        menu.extend(names);
        menu.extend([0xff; 96]);
    }
    Ok((icons, menu))
}
