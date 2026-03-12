//The best  way to solve this code is to use match

use std::io;

fn main(){

    println!("_____------Voter Registration App____------");

    //store data =
    let  mut nationality = String::new();
    let  mut age = String::new();
    let  employee = String::new();

    //input data
    println!("Enter your Nationality :");

    io::stdin()
     .read_line(&mut nationality)
     .expect("Please enter the right Nationality");

     nationality.clear();

     println!("Enter your Age :");

    io::stdin()
     .read_line(&mut age)
     .expect("Please enter the right age");

     age.clear();

     println!("Are You an employee of IEBC: enter 'true or false' :");

    io::stdin()
     .read_line(&mut nationality)
     .expect("Please enter the right  boolean");

    
    let _nationality = nationality.trim();
    let _age  : i32 = age.trim().parse().expect("Enter an integer");
    let _employee: bool = employee.trim().parse().expect("Enter true or false");


    //data manipulation and output

    if _nationality == "kenyan" && _age >= 18 || _nationality == "Kenyan" && _employee==true  {
        println!("Congratulatios !! You are Eligible to vote");
    }
    else{
        println!("Sorry !! You are not Eligible to Vote")
    }
    }