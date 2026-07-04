fn main() {
    let img = image::open("screenshots/10-xp-glyph.png").unwrap().to_rgba8();
    let (w, h) = (img.width(), img.height());
    eprintln!("image: {}x{}", w, h);

    // Print a 32x20 ASCII downscale: each cell = 10x10 px, '#' = pure black, '.' = other.
    let cell_w = 10u32;
    let cell_h = 10u32;
    for ty in 0..(h / cell_h) {
        let mut row = String::new();
        for tx in 0..(w / cell_w) {
            let mut black = 0u32;
            let mut total = 0u32;
            for y in ty * cell_h..((ty + 1) * cell_h).min(h) {
                for x in tx * cell_w..((tx + 1) * cell_w).min(w) {
                    total += 1;
                    if img.get_pixel(x, y).0 == [0, 0, 0, 255] {
                        black += 1;
                    }
                }
            }
            if black == 0 {
                row.push('.');
            } else if black == total {
                row.push('#');
            } else if black > total / 2 {
                row.push('@');
            } else {
                row.push('+');
            }
        }
        eprintln!("{:2}: {}", ty * cell_h as u32, row);
    }

    // Print specific pixel samples
    let samples = [(20, 60), (40, 80), (100, 100), (160, 100), (250, 100), (300, 100)];
    for (x, y) in samples {
        let p = img.get_pixel(x, y).0;
        eprintln!("px({x},{y}) = {:?}", p);
    }
}
