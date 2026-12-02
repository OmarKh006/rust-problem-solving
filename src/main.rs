fn main() {
    let n = 13;

    if n == 0 {
        println!("yes");
        return;
    }

    for t in 0..=n as i32 {
        if t.pow(2) + t.pow(2) == n {
            println!("yes");
            return;
        }
    }

    let arr: Vec<i32> = (0..=n).map(|i| i).collect();

    println!("{:?}", arr);

    let mut x: i32 = 0;
    let mut y: i32;
    let mut value_to_find: i32;

    loop {
        if x == n {
            break;
        }
        value_to_find = n - x.pow(2);
        y = binary_search(value_to_find, &arr);
        println!("x : {}, y : {}, value_to_find : {}", x, y, value_to_find);
        if y != -1 {
            println!("in : {} + {} = {}", x.pow(2), y.pow(2), n);
            if x.pow(2) + y.pow(2) == n {
                println!("yes");
                return;
            }
        }
        println!("no");
        x += 1;
    }

    println!("no");
}

fn binary_search(target: i32, arr: &[i32]) -> i32 {
    let mut low: i32 = 0;
    let mut high: i32 = arr.len() as i32 - 1;

    while low <= high {
        let mid = low + (high - low) / 2;

        if arr[mid as usize] == target {
            return mid;
        } else if arr[mid as usize] < target {
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }

    -1
}
