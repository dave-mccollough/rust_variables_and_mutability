
const TAX_RATE: f64 = 7.25;
type Meters = i32;

fn main() {
    let apples = 50;
    let oranges = 14 + 6;
    let fruits = apples + oranges;
    let _vegetables = 30;   

    // Using string interpolation to print the total number of fruits
    println!("I have {} fruits.", fruits);
    // Alternative mesthod of using string interpolation
    println!("I have {fruits} fruits.");
    print!("I have {0} apples, {1} oranges, and {2} fruits. I can't believe I have {0} apples!", apples, oranges, fruits);


    // Immutable variable example
    let immutable_variable = 10;
    // Trying to reassign a value to an immutable variable will result in a compile-time error
    // immutable_variable = 20; // This will cause a compilation error  
    // immutable_variable = 20;

    //  Variable shadowing example
    let shadowed_variable = 5;
    let shadowed_variable = shadowed_variable + 10; // Shadowing the previous variable
    println!("The value of the shadowed variable is: {}", shadowed_variable); // This will print 15

    println!("The tax rate is {TAX_RATE}.");

    let mile_race_length:Meters = 1600;
    println!("The mile race is {mile_race_length} meters long");

    // Complier directive
    # [allow(unused_variables)]
    let unused_variable = 10;
}
