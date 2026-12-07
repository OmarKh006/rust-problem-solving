fn main() {
    let dividend: i32 = 2147483647;
    let divisor: i32 = -2147483648;

    let mut dividend = dividend as i64;
    let mut divisor = divisor as i64;

    let mut negative_flag = 0;

    if divisor == 0 {
        println!("error");
        return;
    }
    if dividend == 0 {
        println!("{}", 0);
        return;
    }

    if dividend < 0 && divisor > 0 {
        dividend = -dividend;
        negative_flag = 1;
    }
    if divisor < 0 && dividend > 0 {
        divisor = -divisor;
        negative_flag = 1;
    }

    if dividend < 0 && divisor < 0 {
        dividend = -dividend;
        divisor = -divisor;
        negative_flag = 0;
    }

    let division = (dividend as f64).ln() - (divisor as f64).ln();

    println!("{}", division);

    let mut result = (division + 1e-12).exp().floor();

    println!("{}", result);

    if negative_flag == 1 {
        result = -result;

        if result < -2_147_483_648.0 {
            result = -2_147_483_648.0;
        }
    } else {
        if result > 2_147_483_647.0 {
            result = 2_147_483_647.0
        }
    }

    println!("{}", result as i32);
}
