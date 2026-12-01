fn main() {
    let n: i32 = 2147483645;
    let s = int_to_bin(n);
    println!("{}", s);
}
fn int_to_bin(mut n: i32) -> i32 {
    let mut s = 0;
    if n == 0 {
        return s;
    }
    while n > 0 {
        if n % 2 != 0 {
            s += 1;
        }
        n = n / 2;
    }

    return s;
}
