#![allow(unused_variables)]
fn main(){
    let pi: f64 = 3.1412384899505;
    println!("The current value of pi is {pi}");
    println!("The current value is trunctated pi is {pi:.2}");
    println!("The floor value is {}", pi.floor());
    println!("The ceil value is {}", pi.ceil());
    println!("The round value is {}", pi.round());

    // converting from one data type to another
    let miles_away = -257; // if I use a number more than 257 then it rounds back to a number.
    let miles_away_i8 = miles_away as i8;
    let miles_away_u8 = miles_away as u8;

    println!("The converted number is {miles_away_i8}");
    println!("The unsigned number now is {miles_away_u8}");

    // floor divison and decimal divison
    let floor_divison = 5 / 3;
    let decimal_divison = 5.0 / 3.0;
    println!("The floor division is {floor_divison}");
    println!("The decimal divison is {decimal_divison}");

    // Learning about booleans
    let flag = true;
    println!("{}", !true);

    // Equality and inequality
    println!("{}", "Coke" == "Pepsi");
    println!("{}", "Coke" == "coke");
    println!("{}", "Coke" == "Coke ");
    println!("{}", "Coke" == "Coke");

    println!("{}", 1 == 1);

    println!("{}", 1.0 == 1 as f64);

    println!("{}", true == true);
    println!("{}", true != false);

    // char
    let curr_char = 'B';
    let emoji = '😂';

    println!("Curr char is alphabetic - {}", curr_char.is_alphabetic());
    println!("Emoji is alphabetic - {}", emoji.is_alphabetic());

    println!("Curr char is upper case - {}", curr_char.is_uppercase());
    println!("Curr char is lower case - {}", curr_char.is_lowercase());
    println!("Emoji is upper case - {}", emoji.is_uppercase());
    println!("Emoji is lower case - {}", emoji.is_lowercase());

    // Array
    let mut numbers: [i8; 6] = [1,2,3,4,5,6]; // mutable array
    let seasons: [&str; 4] = ["Spring","Summer", "Fall", "Winter"];

    // Traits
    println!("{numbers:?}");
    println!("{:#?}", seasons);// Debug trait pretty print

    // Debug Macro
    dbg!(seasons);

    //Tuples
    let employee = ("Molly", 32, "Marketing", true, 3.14);
    let name = employee.0;
    let age = employee.1;
    let role = employee.2;

    println!("The name is {name} and the age is {age} and the role is {role}");

    let (name_1, age_1, role_1, bool_1, float_1) = employee;
    println!("The name is {name_1} and the age is {age_1} and the role is {role_1}");

    println!("{employee:#?}");

    dbg!(employee);

    // Ranges


}
