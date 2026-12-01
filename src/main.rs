fn main() {
    let n = 25;

    println!("n/2 : {}", n / 2);

    let first_half = n / 2;
    let rest = n - first_half;

    let mut test: i32;

    for t in 0..=(n / 2) as i32 {
        test = t.pow(2) * 2;
        if test == n {
            println!("yes");
            return;
        }
    }

    println!("first {}, rest {}", first_half, rest);

    let arr: Vec<i32> = (0..rest).map(|i| i + first_half + 1).collect();

    println!("{:?}", arr);

    let mut y = -1;
    let mut value_to_find: i32;

    // while y == -1 {
    //     if x > first_half {
    //         break;
    //     }
    //     value_to_find = n - x.pow(2);
    //     y = binary_search(value_to_find, &arr);
    //     x += 1;
    // }

    for x in 0..first_half {
        println!("loop : x {}", x);
        value_to_find = n - x.pow(2);
        println!("loop : x {} , value to find {}", x, value_to_find);
        y = binary_search(value_to_find, &arr);
        if y != -1 {
            if value_to_find.pow(2) + x.pow(2) == n {
                println!("yes");
                return;
            } else {
                continue;
            }
        }
    }

    if y == -1 {
        println!("no");
    }
}

fn binary_search(target: i32, arr: &[i32]) -> i32 {
    let (mut low, mut high) = (0usize, arr.len()); // search in [low, high)
    while low < high {
        let mid = low + (high - low) / 2;
        if arr[mid] == target {
            return mid as i32;
        } else if arr[mid] < target {
            low = mid + 1;
        } else {
            high = mid; // not mid - 1
        }
    }
    -1
}
