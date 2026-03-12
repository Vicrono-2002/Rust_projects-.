// Let me try  solving this main.rs problem on   rest_2 using arrays
//Maybe arrays can build something good
/// I am tired bro....this is worse cant even work with tuples


//*Not Completed
use std::io::{stdin};

fn main(){
    println!("_ _ _ _ _ _  Job Verfication app _ _ _ _ __ _ _ _ " );
                         
    let mut _job = String :: new();

   
    //println!(" Please Enter Your Job Here : {}" , _job); -- this is my problem 2

    stdin().read_line(& mut _job)
     .expect("There could be an error");

     let  mut _job1 = _job.trim();

    
    println!("My Job is : {}",_job1);

    if _job1 == "Teacher" {
      println!("Wow That is greate !!, by the way What do you teach : ?");
       
      let mut _subject = String :: new();

      
      stdin()
       .read_line (& mut _subject)
       .expect("Enter the correct subject");
     
       if _subject == "English" {
         println!("What the heck!!... so what is the meaning of the word 'AMBISIGESIOUS!!!'");
       }
       else if _subject == "Math"{
        println!("Guy ... you mean to Know statistics and shit Bro...!!?");
       }
       else if _subject== "Physics"{
        println!("okay man... You gat to know alot,Like really...Do you even have a Girlfriend Bro!!...go learn Forex or staff");
       }
       else if  _subject == "Chemistry"{
        println!("!!Bombastick !! Side Eye -- !! ,Nobody cares about H2O, we can just call it water and still be cool bro...Hahaaa!!!");
       } 
       else{
        println!("being a teacher is....  the I dont know?  >>Hahaa.....!!!!!!!!!!!!!1");
    
       }
    }
    else if _job == "Pilot" {
        println!("Like the  aviator pilot?.... or the other one...that drives plane,....aaah!!...Elaborate beter man(like are you a PlaneDriver or the OtherOne) :");

        let mut _whichone = String :: new ();


        stdin()
         .read_line(& mut _whichone)
         .expect("either way you are  bro////..Like mbona tu usiendeshe nduthi?");

        if _whichone == "PlaneDriver" {
            println!("Aren't you afraid of satan and hell....YOU CAN BE THAT PLANE !!!...");
        }
        else if _whichone == "OtherOne" {
            println!("Muhindi Ashindwe ....Asishindwe .....(Ashindweeeeeeeee!!!!!!!)");
        }
        else{
            println!(".....A Pilot is a pilot bro...");
        }
    }
    else if _job =="Lawyer" {
        println!("You think you know alot haaa....yet all you do is  DEBATE PERSPECTIVES... You must be .....!!!!");
    }
    else  if _job == "Programmer" {
        println!("__________-------NACHIZI KAKA BLAZA!  NACHIZ !!!!!!!!!!!-------______");
    }
    else{
        println!("Look for a career Bro, women cant be for all of us....!!!!");
    }

    // how to make the system panic
    let  _num :i8 = 56;

    if _num>=46{
        panic!("I amin the wrong place");

    }
}
