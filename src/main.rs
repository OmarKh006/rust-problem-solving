fn main() {
    let n = 1;
    let bin = format!("{:b}", n);

    let mut chars: Vec<char> = bin.chars().collect();
    
    for i in 0..chars.len() {
        if chars[i] == '0' {chars[i] = '1';}
        else {chars[i] = '0';}
    }
    let modified: String = chars.into_iter().collect();
    let num = i32::from_str_radix(&modified, 2).expect("Not a valid binary number");
    println!("{}", num);
}
