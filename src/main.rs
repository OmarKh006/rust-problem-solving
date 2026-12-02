fn main() {
    let n = 7;

    if n == 0 {
        println!("yes");
        return;
    }

    for x in 0..=n as i32 {
        for y in 0..=n as i32 {
            if x.pow(2) + y.pow(2) == n {
                println!("yes");
                return;
            }
        }
    }
    println!("no");
}
