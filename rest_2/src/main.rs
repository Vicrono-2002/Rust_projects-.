// Simple project to allow user input inform of strings
//Job Verification checking app

// Problem: Dont Know how to generate a new line,Thought we still use n/l ;Dont know how to make  a string before entry
//NB always println! starts with a small letter remeber that vic(I think this solves problem 2)
// Fuck this code is running  but not running as i wanted.... WHAT THE FUCK!!!!!!
use std::io::{stdin};

fn main(){
    println!("_ _ _ _ _ _  Job Verfication app _ _ _ _ __ _ _ _ " );
                         
    let mut _job = String :: new();

    //println!(" Please Enter Your Job Here : {}" , _job); -- this is my problem 2

    stdin()
     .read_line(& mut _job)
     .expect("There could be an error");
    
    println!("My Job is : {}",_job);

    if _job == "Teacher" {
      println!("Wow That is greate !!, by the way What do you teach : ?");
       
      let mut _subject = String :: new();
      
      stdin()
       .read_line (& mut _subject)
       .expect("Enter the correct subject");
     
       if _subject == "English" {
         println!("What the heck ... so what is the meaning of the word 'AMBISIGESIOUS!!!'");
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
        println!("being a teacher is the worst >>Hahaa.....!!!!!!!!!!!!!1");
    
       }
    }
    else if _job == "Pilot" {
        println!("Like the  aviator pilot?.... or the  one...that drives plane,....aaah!!...Elaborate beter man(like are you a PlaneDriver or the OtherOne) :");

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
            println!(".....A pilot is a pilot bro...");
        }
    }
    else if _job =="Lawyer" {
        println!("You think you know alot haaa....yet all you do is  DEBATE PERSPECTIVES... You must be fucked...!!!!");
    }
    else  if _job == "Programmer" {
        println!("__________-------NACHIZI KAKA BLAZA!  NACHIZ !!!!!!!!!!!-------______");
    }
    else{
        println!("Look for a career Bro, women cant be for all of us....!!!!");
    }
}

