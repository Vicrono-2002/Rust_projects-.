//This is a contnution of  rest_15 where i improve my knowledge to learn about traits in rust. 
//I kinda have learnt alot about methods and even the use of loops in rust .Great going on..


//Below is how we can do with traits

//First define your trait

use std::io::stdin;

trait Profession{
    fn introduce(&self);
    fn interact(&self);
}

struct Teacher;
struct Pilot;
struct Lawyer;
struct Programmer;

//Implementing traits for each profession

impl Profession for Teacher{ //so this is how you can access struct...Haa!!Just like this
    fn introduce(&self){
        println!("Great being a Teacher,Gona Ask You a few questions!!?");

    }

    fn interact(&self){
        println!("What subjects do you teach?");

        let mut _subject = String::new();

        stdin()
         .read_line(&mut _subject)
         .expect("Yeah enter the subject you teach");

        match _subject.trim(){
            "English"=> { println!("What the heck ... so what is the meaning of the word 'AMBISIGESIOUS!!!'");}
            "Math" => {println!("Guy ... you mean to Know statistics and shit Bro...!!?");}
            "Physics"=> { println!("okay man... You gat to know alot,Like really...Do you even have a Girlfriend Bro!!...got learn Forex or shit");}
            "Chemistry"=>{println!("!!Bombastick !! Side Eye -- !! ,Nobody cares about H2O, we can just call it water and still be cool bro...Hahaaa!!!");}
            _=> { println!("being a teacher is the... I dont know>??!! >>Hahaa.....!!!!!!!!!!!!!1");}
        }
    }
}


impl Profession for Pilot{
      fn introduce(&self){
        println!("Greate being a pilot,though your are usually two,right?!!");


      }

      fn interact(&self){
        println!("Then which one are you,??:");

        let mut _whichone = String::new();

        stdin()
         .read_line(&mut _whichone)
         .expect("You gat to be one");

        match _whichone.trim(){
            "Plane"=>{println!("Aren't you afraid of satan and hell....YOU CAN BE THAT PLANE !!!...");}
            "Aviator" =>{ println!("Muhindi Ashindwe ....Asishindwe .....(Ashindweeeeeeeee!!!!!!!)")}                         
            _=> {println!(".....A Pilot is a Gay Pilot...");}

         }


      }

}

impl Profession for Lawyer{
    fn introduce(&self){
        println!("Like That is cool Bro....Like it");
    }
    fn interact(&self){
        println!("That is me Bro,I can spell the LAW!!!!!");
    }
}

impl Profession  for Programmer{
    fn introduce(&self){
    println!("Men Ninakujua tu,hata siezi sema kitu");
    }
    fn interact(&self){
        println!("__________-------NACHIZI KAKA BLAZA!  NACHIZ !!!!!!!!!!!-------______");
    }
}

//now we got dynamic dispatch---I will have to learn what dynamic is ..dyn
//Box here is a smart pointer
//  <Box<dyn  means heap allocated ,dynamic behavior at runtime,any type that implements Professional
fn get_profession(input: &str)-> Option<Box<dyn Profession>>{
    match input.trim(){
        "Teacher" => Some(Box::new(Teacher)),
        "Pilot" => Some(Box::new(Pilot)),
        "Lawyer" => Some(Box::new(Lawyer)),
        "Programmer" => Some(Box::new(Programmer)),
        _ =>None,
        
    }

}

fn main(){
    loop{
        println!("Enter your profession or Enter exit to exit");

        let mut input = String::new();

        stdin()
         .read_line(&mut input)
         .expect("Unless you dont have a career??!");
         
        if input.trim().eq_ignore_ascii_case("exit"){ //This is another one..eq_ignore_ascii_case("exit"),if you enter exit,the application exits
            break;
        }
        match get_profession(&input){
            Some(job)=>{
                job.introduce();
                job.interact();
            }
            None =>println!("Unkown Profession"),
        }
        break;
    }

}