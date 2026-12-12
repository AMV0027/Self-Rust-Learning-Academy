fn main() {
    let year: i16 = 2028;
    fn is_leap_year(year: i32) -> bool{
        (year / 4 == 0 && year / 100 != 0) || (year / 400 == 0)
    }
    println!("{year} : {}", is_leap_year(year.into()));
}
