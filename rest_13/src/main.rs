
//This is a simple application.Here I wanted to acheive the idea of checking if the data entererd is in the enum or not
//After all they say enums are safer than strings
#![allow(warnings)]
use std::io::stdin;
enum Fruits_of_the_Holyspirit{
    Love,
    Joy,
    Peace,
    Patience,
    Kindness,
    Goodness,
    Faithfulness,
    Humility,
    Selfcontrol,
}



impl  Fruits_of_the_Holyspirit{
    fn check_if_Fruits_of_the_Holyspirit(input:&str)->bool{
        matches!(
            input.trim(),
        "Love"|"Joy"|"Peace"|"Patience"|"Kindness"|"Goodness"|" Faithfulness"|"Humility"|"Selfcontrol"
        )   
    }
}

fn main(){
    loop{
        println!("Enter the fruit of the Holy Spirit(Start with a capital letter)");


        let mut input = String::new();
         
        stdin()
         .read_line(&mut input)
         .expect("Please enter the Right fruit of the Holy Spirit");

         if Fruits_of_the_Holyspirit::check_if_Fruits_of_the_Holyspirit(&input){
            println!("This is Greate you are Correct!!!!");
            break;
         }
         else{
            println!("Sorry You can try Again!!??");
         }

    }
}
