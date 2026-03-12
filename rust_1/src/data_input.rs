/*The second gratest topic in codig is data input 
I would love to compare coding with modeling 
"Remember any programming language is like dry mad, but data is the water that with mud makes modeling become anything desirable"
*/

//trim()- remove white spaces
//parse()- convert into an integer
//expect - used to handle any error
//clear() - used to clear data before being used
//chars() -is used in characters instead of parse()
//next()- used to take the first character of the input string
use std::io::{stdin};

pub fn input_data() {

    let mut input = String :: new();

    // Input an Integer
     println!("_____________--------------Enter an Integer-----------___________");

     stdin()
      .read_line(&mut input)
      .expect("This should be an integer");

    let int_number :i32 =input.trim().parse().expect("Please enter a valid integer");

    //print output of the integer
    println!("The output of the integer is : {}",int_number);
    

    //Floating points input
    println!("___________-------Enter an Floating point-----__________");
    
    input.clear();
    stdin()
     .read_line(&mut input)
     .expect("This should be an Floating Point");

   let float_number :f64 =input.trim().parse().expect("Please enter a vali Floating point");

   //print output of the Float point
   println!("The output of the Floating point number  is : {}",float_number);
   

    // Boolean inputs 
    println!("___________-------Enter a Boolean Value(true or false)-----__________");
    
    input.clear();
    stdin()
     .read_line(&mut input)
     .expect("This should be an Boolean ");

   let bool_number :bool =input.trim().parse().expect("Please enter a vali Boolean ");

   //print output of the Boolean
   println!("The output of the Boolean   is : {}",bool_number);



   // Char inputs
    println!("___________-------Enter a Character-----__________ : ");
    
    input.clear();
    stdin()
     .read_line(&mut input)
     .expect("This should be a character ");

   let char_value :char =input.trim().chars().next().expect("Please enter a Character ");

   //print output of the character
   println!("The output of the Character   is : {}",char_value);
   
   
   // string inputs
   println!("___________-------Enter a String----__________ : ");
    
   input.clear();
   stdin()
    .read_line(&mut input)
    .expect("This should be a string ");

  let string_value =input.trim();

  //print output of the string
  println!("The output of the string  is : {}",string_value);


}