
/* NB -  Always in order to output in rust ,The curly baraces should always be included for example

   let num: i32 = 50;
    to print out 
    1. wrong  = println!(num);
    2. right  = println!("{}" num)

     - This curly brace {:?} - is used to output when ther will be variety of data types to be output
    */

// Things I will learn Today 
 /* 1. println!()
    2. print!()
    3. format!()
    */
//use std::fmt::format;

pub fn output_data(){
    // In order to output data in rust we use println!()- This is a macro
    // With println!() it will print a line while  appending a new line at the end of the string
    // examples as shown below
    

    // simple output of data
    println!("Hello World");

    //Simple outpute of  a variable
    //Integer
    let  mut _num : i32 = 1000;

    println!("Print Value: {}", _num);

    //String
    let mut _word  = String :: from(" Hello World");
    println!("{}",_word);

    //print out arrays and tuples
     let _arrayz:[i32 ; 10] = [ 1,3,2,5,6,3,7,8,5,4];
    let p = _arrayz[5];
    println!("World : {:?}",p);

    //print out a tuple
    let mut _tupll : (String ,&str , i8 ,bool) = ("Halland".to_string(),"petrovich",47 , true) ;
    println!("The goal Kepper here is :{:?} ",_tupll);




    let name  = "Vallerie";
    let age : i32 = 45;

    println!(" My name is {} and I am aged {}", name,age);
    println!("My age is {1} and I am named {0}",name , age);//using index based formatting
    println!("My age is {age}, and I am {name}");//inserting inside the brackets
    println!("My name is {abc} and I am aged {efg}", abc =  name , efg = age);// By giving names



    // The use of the print!() macro(without new line)
    //With this it does not apped a new line at the end of the string

    print!("to check if print!() caan print");
    print!("Yeah it prints but it does not go  to the next line!\n");
    

    //the use of eprintln!() macros
    // These are used to provide output for stderr
    //examples
    eprintln!("Error: Something went Wrong!");


    //Format! macro( used for storing  formated strings)

    let formated_string = format!("Hello !! {}  !! welcome to our rust program", name);
    println!("{}",formated_string);
}


