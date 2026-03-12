//We are going to improve on what we built in rest_13
/*This time round we use struct and we store data if we find out that the entered word is a fruit of the holy spirit .
if  the user is wrong we give him or her another chance*/

/*Here i am Going to learn the difference of Self and self.Aha they are not the same
---------------Self-----(with capital S)
This one means the TYPE ITSELF---or the type being implemented
where used 
  1.in methods impl blocks
  2. in return types 
  3.in constructors
eg 
 impl person {
    fn new(name:String)->person{
        person{name}
    }
 }
 here insted of repeating  person we then use Self for example
  impl person {
    fn new(name:String)->Self{
        Self{name}
    }
 }
 ------------self---------(with small letter s)
 This means the current value or Instance.It acts like this in other languages
 variance of self
     1.&self -borrow imutablt(most common)
     2.&mut self -borrow mutably
     3.self - take ownership
 eg

 struct Person{
    name: String,
 }
  
 impl Person{
    fn say_hi(&self){
        println!{"My name is {}",self.name}
    }
 }
 fn main(){
    let person = Person{name : Victor.into() };
    person.say_hi();

 }


*/

/*Also I am going to learn about derive and what it means.This is what i am really talking about(#[derive(....)])
-so what it really means is that it tells  rust 
"please automatically generate code for this type  that  implements certain traits"

here are the commonly used Derive traits(Very important)
  Trait                        what it Enable
  1.Debug         -            print with {:?} - as shown below in the app
  2.Clone         -            make a copy using .clone()
  3.Copy          -            cheap implicit copying
  4.ParialEq      -            Compare Using ==
  5.Eq            -            Full equality
  6.PartialOrd    -            <,> comparisons
  7.Ord           -            Full ordering
  8.Default       -            Type::default()
  9.Hash          -            use as HashMap key

  One key Observation - Is mostly written above struct and enums.

  eg. simple examples below

  #[derive(Debug)]
  struct User{
    id :i32,
  }
  
println!("user :{:?}"user);

#[derive(Clone)]
struct Token{
 value :String
}

let t1 = Token{value : "This is me".into()};
let t2 = t1.clone();



//NOT COMPLETE:EXAMPLES ONLY




*/

#![allow(warnings)]
use std::io::{self,stdin};

#[derive(Debug)]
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

//Enum Method
impl Fruits_of_the_Holyspirit{
    fn check_if_Fruits_of_the_Holyspirit(input:&str)-> Option<Self>{
        match input.trim(){
            "Love" =>Some(Self::Love),
            "Joy" =>Some(Self::Joy),
            "Peace" =>Some(Self::Peace),
            "Patience" =>Some(Self::Patience),
            "Kindness" =>Some(Self::Kindness),
            "Goodness" =>Some(Self::Goodness),
            "Faithfulnes" =>Some(Self::Faithfulness),
            "Humility" =>Some(Self::Humility),
            "Selfcontrol" =>Some(Self::Selfcontrol),
            _ => None,


        }
    }
}

struct Store_Fruits_of_the_Holyspirit{
   fruit : Fruits_of_the_Holyspirit,
}

// Stuct Method

impl Store_Fruits_of_the_Holyspirit{
    fn  Stored_Fruits_of_the_Holyspirit(fruit : Fruits_of_the_Holyspirit) -> Self{
      Self {fruit}
    }

    fn printout(&self){
        println!("Great You have entered {:?} wich is  The Right Fruit Yeeii!!! ", self.fruit)
    }
}



fn main() {
    
    loop {
        println!("Enter a Fruit of the Holy Spirit ::NOTE(Start with a caoital letter )");

        let mut entered_data = String ::new();

        stdin()
         .read_line(&mut entered_data )
         .expect("Please enter the correct Fruit");

        match Fruits_of_the_Holyspirit::check_if_Fruits_of_the_Holyspirit(&entered_data){
            Some(fruit_is_valid) =>{
                let stored = Store_Fruits_of_the_Holyspirit::Stored_Fruits_of_the_Holyspirit(fruit_is_valid);
                stored.printout();
                break;
            }
            None =>{
                println!("Sorry You entered the wrong fruit,can you please try again!!!.\n");
            }

        }
    }
}
