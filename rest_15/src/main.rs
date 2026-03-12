//Today I am going to build a simple Career application app as in rest 3 only that this time we will be using enums
//structs and match

//This is how i did it and i was wrong

/*
use std::io::stdin;


enum Profession{
    Teacher,
    Lawyer,
    Pilot,
    Programmer,   
}

// enum method<

impl Profession{
    fn pick_profession(input:&str)-> Option<Self>{
        match input.trim(){
            "Teacher" =>Some(Self::Teacher{
                println!("Wow That is greate !!, by the way What do you teach : ?");
                
                let mut subject = String::new();

                stdin()
                .read_line (& mut _subject)
                .expect("Enter the correct subject");
                         
                match subject.trim(){
                    English=> { println!("What the heck ... so what is the meaning of the word 'AMBISIGESIOUS!!!'");}
                    Math=> {println!("Guy ... you mean to Know statistics and shit Bro...!!?");}
                    Physics=> { println!("okay man... You gat to know alot,Like really...Do you even have a Girlfriend Bro!!...go 
                    learn Forex or shit");}
                    Chemistry=>{println!("!!Bombastick !! Side Eye -- !! ,Nobody cares about H2O, we can just call it water and still 
                    be cool bro...Hahaaa!!!");}
                    _=> { println!("being a teacher is the ..i dont know??  >>Hahaa.....!!!!!!!!!!!!!1");}
                }
               })
            "Pilot" =>Some(Self::Pilot{
                   println!("Like the  aviator pilot?.... or the one...that drives plane,....aaah!!...Elaborate beter man(like 
                    are you a PlaneDriver or the OtherOne) :");
                   let mut _whichone = String :: new ();
   
                       stdin()
                        .read_line(& mut _whichone)
                        .expect("either way you are gay bro////..Like mbona tu usiendeshe nduthi?");
                    
                    match _whichone.trim(){
                        PlaneDriver=>{println!("Aren't you afraid of satan and hell....YOU CAN BE THAT PLANE GAY!!!...");}
                        OtherOne =>{ println!("Muhindi Ashindwe ....Asishindwe .....(Ashindweeeeeeeee!!!!!!!)")}                         
                        _=> {println!(".....A pilot is a Pilot...");}
                    }
               })
            "Lawyer" =>Some(Self::Lawyer{println!("You think you know alot haaa....yet all you do is  DEBATE PERSPECTIVES... You must be fucked...!!!!");})
            "Programmer" =>Some(Self::Programmer{ println!("__________-------NACHIZI KAKA BLAZA!  NACHIZ !!!!!!!!!!!-------______");})
            _=>{println!("Look for a career Bro, women cant be for all of us....!!!!");}

        }   
    }
}
  

fn main(){
    loop{
        println!("Enter your Professio:")

        let mut job =  String ::new();

        stdin()
         .read_line(&mut job)
         .expect("Please enter the right profession");
        
      break;

    }
}

*/


//This is how it is supposed to be done.

#![allow(warnings)]

use std::io::stdin;


//Here this enum will be used as a variant,They dont take {} or ()
enum Profession{
    Teacher,
    Pilot,
    Lawyer,
    Programmer
}

//enum method - This function does one job

impl Profession {
    fn check_profession(input: &str) ->Option<Self>{
        match input.trim(){
            "Teacher" =>Some(Self::Teacher),
            "Pilot" =>Some(Self::Pilot),
            "Lawyer" =>Some(Self::Lawyer),
            "Programmer" =>Some(Self::Programmer),
            &_ => todo!(),
        }
    }
}


fn handle_profession(profession: Profession){
   match profession {
     Profession::Teacher => handle_Teacher(),
     Profession::Pilot => handle_pilot(),
     Profession::Lawyer =>println!("You think you know alot haaa....yet all you do is  DEBATE PERSPECTIVES... You must be !!!>>???...!!!!"),
     Profession::Programmer =>println!("__________-------NACHIZI KAKA BLAZA!  NACHIZiiii !!!!!!!!!!!-------______"),
   }

}

fn handle_Teacher(){
    println!("Wow That is greate !!, by the way which subject do you teach : ?");

    let mut _subject = String::new();
     stdin()
     .read_line(& mut _subject)
     .expect("Enter the correct subject");

    match _subject.trim(){
      "English"=> { println!("What the heck ... so what is the meaning of the word 'AMBISIGESIOUS!!!'");}
       "Math" => {println!("Guy ... you mean to Know statistics and shit Bro...!!?");}
       "Physics"=> { println!("okay man... You gat to know alot,Like really...Do you even have a Girlfriend Bro!!...go 
       learn Forex or staff");}
       "Chemistry"=>{println!("!!Bombastick !! Side Eye -- !! ,Nobody cares about H2O, we can just call it water and still 
       be cool bro...Hahaaa!!!");}
       _=> { println!("being a teacher is the...I dont know??? >>Hahaa.....!!!!!!!!!!!!!1");}
    }
}


fn handle_pilot(){
    println!("Like the  aviator pilot?.... or the gay one...that drives plane,....aaah!!...Elaborate beter man(like 
        are you a Plane Driver or the aviator One?:");

        let mut _whichone = String :: new ();
        stdin()
        .read_line(& mut _whichone)
        .expect("either way you are gay bro////..Like mbona tu usiendeshe nduthi?");

    match  _whichone.trim(){
        "Plane"=>{println!("Aren't you afraid of satan and hell....YOU CAN BE THAT PLANE !!!...");}
        "Aviator" =>{ println!("Muhindi Ashindwe ....Asishindwe .....(Ashindweeeeeeeee!!!!!!!)")}                         
        _=> {println!(".....A Pilot is a Pilot bro...");}
    }

}

fn main(){
    loop{
        println!("Enter your Profession:");

        let mut input = String::new();
        stdin()
        .read_line(& mut input)
        .expect("Enter the correct subject");

      if input.trim().eq_ignore_ascii_case("exit"){
        break;
      }

      match Profession::check_profession(&input){
        Some(p) =>handle_profession(p),
        None=>println!("Unknown profession .")
      }

    }
}
