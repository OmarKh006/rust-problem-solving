fn main() {
    let n: i32 = 2;
    let mut x: i32 = 0;
    let mut y: i32 = 1;
    let mut z: i32 = 1;
    let mut c: i32 = 2;
    let mut temp: i32;
    let mut temp2: i32;
    if n == 0 {
        println!("{}", 0);
        return;
    }
    if n == 1 || n == 2 {
        println!("{}", 1);
        return;
    }
    for _x in 3..=n {
        c = x + y + z;
        temp = z;
        z = c;
        temp2 = y;
        y = temp;
        x = temp2;
    }
    println!("{}", c);
}
