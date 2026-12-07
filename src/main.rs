fn main() {
    let n = 100;
    if n <= 1 {
        println!("{}", 0);
        return;
    }
    if n % 2 == 0 {
        println!("{}", n / 2);
        return;
    }
    println!("{}", n);
}
