fn main() {
    let n = 1;

    let mut value_to_find: i32;
    let mut check_perfect_sqr: bool;

    if is_perfect_square(n) == true {
        println!("yes");
        return;
    }

    for x in 0..=n / 2 as i32 {
        value_to_find = n - x.pow(2);

        if value_to_find < 0 {
            println!("no");
            return;
        }

        check_perfect_sqr = is_perfect_square(value_to_find);

        println!(
            "x : {}, value_to_find : {}, is_perfect_square : {}",
            x, value_to_find, check_perfect_sqr
        );

        if check_perfect_sqr != false {
            println!("in");
            if value_to_find + x.pow(2) == n {
                println!("yes");
                return;
            }
        }
    }
    println!("no");
}

fn is_perfect_square(n: i32) -> bool {
    let root = n.isqrt();
    root * root == n
}
