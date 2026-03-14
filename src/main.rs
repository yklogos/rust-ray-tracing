fn main() {
    let image_width = 256;
    let image_height = 256;

    println!("P3\n{image_width} {image_height}\n255");

    for j in 0..image_height {
        for i in 0..image_width {
            let r = i as f64 / (image_width - 1) as f64;
            let g = j as f64 / (image_height - 1) as f64;
            let b = 0;

            let ir = 255.99 * r;
            let ig = 255.99 * g;
            let ib = 255.99 * (b as f64);

            println!("{ir} {ig} {ib}");
        }
    }
}
