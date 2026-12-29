#![allow(unused_variables)] // Directive applies to the whole file
type TAX = f64;
const TAX_RATE: TAX = 10.00;

fn main() {
    let apples: f64 = 50.00; // Since there is no auto promotion to bigger data types like in Java we have to use floats here
    let apple_cost: f64 = 1.00;

    let oranges: f64 = 30.00;
    let orange_cost: f64 = 2.00;

    let mut _total = apples + oranges; // Mutability
    _total += 10.00;

    // Scoping
    #[allow(unused_variables)] // directives
    {
        let guava: f64 = 30.00;
        let guava_cost: f64 = 3.00;
        println!("This is how many apples I have {apples}");
        println!("This is how many oranges I have {oranges}");
        println!("This is how many guava I have {guava}");
        let tax: f64 = ((apples * apple_cost) + (oranges * orange_cost) + (guava * guava_cost))
            * (TAX_RATE / 100.00);
        println!("This is the tax to be collected {tax}");
        let total_cost: f64 =
            (apples * apple_cost) + (oranges * orange_cost) + (guava * guava_cost) + tax;
        let unused_variable = 10;
        println!("This is this total cost {total_cost}");
    }

    println!("Hello I am learning rust in 2027");
}
