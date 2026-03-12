//Simple project for age checking to ensre if one is eligible to vote.
//One problem encounterd currently not knowing how to input numbers,But know how to input strings// solution found


use std::io::{stdin};

fn main(){
    println!("_ _ _ _ _ _Age Checker_ _ _ _ _ _ ");

    println!("Enter your age");


    let mut age  = String:: new();

    stdin()
     .read_line(& mut age)
     .expect("Please Enter the Correct Age");


     let _age :i32= age.trim().parse().expect("Enter the right Age :");

     if _age >=18 {
        println!("You are mature Enough to vote")
     }
     else if _age >=150{
        println!("You are too old to vote :You should be dead!!!!")
     }
     else{
        println!("sorry! ... You are too young to vote")
     }

}
