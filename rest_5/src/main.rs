//Simple replacer app
// - so what it does it replaces an entered word into another word.Here we use if statement and the loop  loop?
/* step one: Enter data
   step two: Check if the data entered is the same as the data that is in a tuple,if not replace the word with onother
   step three: output the word
*/

//*Not completed
use std::io ;

fn main(){

    println!("_____--------Simple replacer App-------______");

  //Input data
    let mut word = String::new();
    println!("Enter a word: ");

    io::stdin()
    .read_line(&mut word)
    .expect("Please enter the write word");

    let word = word.trim().to_lowercase();

    //store data

    let store  = ["apple","Banana","Mango","Orange","Pineapple" ];

 //check  data
  
 let mut replaced_word = word.clone();

 for item in store.iter(){
    if word==*item{
        replaced_word = "fruit_found".to_string();
        break;
    
    }

    println!("this should be : {}",replaced_word);
 }

}