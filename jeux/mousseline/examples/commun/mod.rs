//! Écrit une image PNG, sans dépendance (pour regarder les dessins sans navigateur).
use mousseline::toile::Image;

pub fn png(chemin: &str, image: &Image, zoom: i32, fond: u32) {
    let (w, h) = (image.w * zoom, image.h * zoom);
    let mut brut = Vec::with_capacity(((w * 3 + 1) * h) as usize);
    for y in 0..h {
        brut.push(0);
        for x in 0..w {
            let c = image.lire(x / zoom, y / zoom);
            let c = if c >> 24 == 0 { fond } else { c };
            brut.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
    }
    let mut z = vec![0x78, 1];
    let blocs = brut.chunks(65535).count();
    for (i, b) in brut.chunks(65535).enumerate() {
        z.push((i + 1 == blocs) as u8);
        z.extend((b.len() as u16).to_le_bytes());
        z.extend((!(b.len() as u16)).to_le_bytes());
        z.extend(b);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for o in &brut {
        a = (a + *o as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend((b << 16 | a).to_be_bytes());
    let table: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 })).collect();
    let mut f = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut bloc = |t: &[u8], d: &[u8]| {
        f.extend((d.len() as u32).to_be_bytes());
        let corps: Vec<u8> = t.iter().chain(d).copied().collect();
        let crc = !corps.iter().fold(!0u32, |c, o| table[((c ^ *o as u32) & 255) as usize] ^ (c >> 8));
        f.extend(&corps);
        f.extend(crc.to_be_bytes());
    };
    let mut entete = Vec::new();
    entete.extend((w as u32).to_be_bytes());
    entete.extend((h as u32).to_be_bytes());
    entete.extend([8, 2, 0, 0, 0]);
    bloc(b"IHDR", &entete);
    bloc(b"IDAT", &z);
    bloc(b"IEND", &[]);
    std::fs::write(chemin, f).unwrap();
}
