fn main() {
    let mut n = 7;
    let mut matches = 0;

    loop {
        if n == 1 {
            break;
        }
        if n % 2 == 0 {
            matches += n/2;
            n /= 2;
        } else {
            matches += (n-1)/2;
            n = (n + 1)/2;
        }
    }

    println!("{}", matches);
}
