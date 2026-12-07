fn main() {
    let n: i32 = -43232;

    let text: String = n.to_string();
    let reversed: String = text.chars().rev().collect();

    println!("{}", text);
    println!("{}", reversed);

    if text == reversed {
        println!("true");
        return;
    } else {
        println!("false");
        return;
    }
}
