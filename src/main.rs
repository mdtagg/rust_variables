fn main() {
    //let mut x = 5;
    //println!("The value of x is: {x}");
    //x = 6;
    //println!("The value of x is: {x}");

    // constants MUST have a type annotation
    // They are valid for the entire time a program runs in their scope
    //const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

    //let allows us to "shadow" => change variable without changing name
    //In the {} the scope is changed so the line will read 6 then 12
    let x = 5;
    let x = x + 1;
    {
        let x = x * 2;
        println!("The value of x is: {x}")
    }
    println!("The value of x is: {x}");

    //here guess must have a type annotation
    //rust is statically typed (compiler must know types at compile time)
    let guess: u32 = "42".parse().expect("Not a number");

    //let tup: (i32, f64, u8) = (500, 6.4, 1);
    //let (x, y, z) = tup;
    //println!("The value of y is: {y}");

    let x: (i32, f64, u8) = (500, 6.4, 1);

    let five_hundred = x.0;
    let six_point_four = x.1;
    let one = x.2;

    //arrays in rust have  fixed length, vectors dont
    //array data must have the same type
    let a: [i32; 5] = [1, 2, 3, 4, 5];

    //this array will be [3,3,3,3,3]
    let a_imp = [3; 5];

    //if a is indexed out of bounds ie a[6] rust will not compile
    //lower level languages will not catch this error and use unsafe memory
}
