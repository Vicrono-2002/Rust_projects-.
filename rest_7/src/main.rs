//same problem with rest_6...best way to solve this is use match

//*still not completed Runs but does not return the right output 
use std::io;


fn main(){
    println!("_____________------Calculator App-----__________");

    //Store data
    let mut num1 = String :: new ();
    let mut operator = String :: new ();
    let mut num2 = String :: new ();

    //Input data
    println!("Enter the First number");

    io::stdin()
     .read_line(&mut num1)
     .expect("Enter a number ");

     println!("Enter an operator '+,-,/,*,^,%");

    io::stdin()
     .read_line(&mut num1)
     .expect("Enter an operator ");

     println!("Enter the second number");

    io::stdin()
     .read_line(&mut num1)
     .expect("Enter a number ");

    let val1 :i32 = num1.trim().parse().expect("Error!!!");
    let operator1:char = operator.trim().chars().next().expect("Error!!!");
    let val2  :i32 = num1.trim().parse().expect("Error!!!");


    //data manipulation and output

    if  operator =="+"{
        println!("Result :{}",val1+val2);
    }
    else if  operator =="-"{
        println!("Result :{}",val1-val2);
    }
    else if  operator =="/"{
        println!("Result :{}",val1/val2);
    }
    else if  operator =="*"{
        println!("Result :{}",val1*val2);
    }
    else if  operator =="^"{
        println!("Result :{}",val1^val2);
    }
    else if  operator =="%"{
        println!("Result :{}",val1%val2);
    }
    else{
     println!("You have entered the wrong operator");
    }

}