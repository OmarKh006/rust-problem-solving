fn main() {
    let n = 1162261467;
    let base: i32 = 3;
    let test = base.pow(19);

    if n == 1 {
        println!("true");
        return;
    }
    if n < 1 {
        println!("false");
        return;
    }
    if test % n == 0 {
        println!("true");
        return;
    } else {
        println!("false");
        return;
    }
}
