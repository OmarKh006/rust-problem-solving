fn main() {
    let x: i32 = 808201;

    let x = x as i64;

    let mut y: i64 = 0;

    let c: i32;

    while y * y <= x {
        y += 1;
    }
    c = y as i32 - 1;
    println!("{}", c);
}
