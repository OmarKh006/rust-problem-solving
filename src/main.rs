fn main() {
    let number:i32 = 56;
    let mut m = number - 1;

    if number >= 0 && number <= 9 {
        println!("{}", number);
        return;
    }

    if number % 9 == 0 {
        println!("{}", number);
        return;
    }

    while m % 9 != 0 {
        m -= 1;
    }

    println!("{}", number - m);
    
}

