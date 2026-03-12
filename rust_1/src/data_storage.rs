//Data storage is a crucial part in programming. Nothing can ever happen without data being stored first
/*
Data in programing is stored through various ways
The ways i know include:
 1.Variable           let x:i8 = 10
 2.arrays & vectores & tuple  [1,2,3] vec<T> (1,"Apple",12.788)
 3.struct         struct User{}
 4.enum
 5.hashmap       HashMap<K ,V>
 6.file          std::fs
 7.JSON         serde_json
 8.CSV            csv
 9. SQLite        rusqlite
 10.Env vars      std::env
 11.cache         Hashmap
 12.Thread safe   Arc<Mutex<T>>

*/
pub fn store_data(){


    // 1. Variables with all data types:
    /*
    1. Let = Is used tto declear local variables within a  function or block of  code - it is mutable  eg let mut win =5;
    2. const =  is used to define a value that never changes 
    3. static =used to define global variables that lasts for the entire duration  of the program  - it is mutable eg static  mut win = 5;
    NB: Both static and let are mutable with the use of the word mut, but mutablity in  let is safe while that of  static is unsafe
    */


    
      let a = 10;
      let b: i32 = 20;
      let c = 30i32;
      let d = 30_i32;
      let e = add(add(a, b), add(c, d));
      println!("( a + b ) + ( c + d ) = {}", e);
  
      
         fn add(i: i32, j: i32) -> i32 {
         i + j
         }


    let  int_1 :i8 = 12;
    let float_1 : f32 = 44.678;
    let  bool_1 : bool = true;
    let char_1 : char = 'a';
    let  string_1 : String = String :: from("Hello Vic Today we are learning  Starage in programing");

  println!(" Print out the following variables: int:{}  float:{}  bool:{}  char:{} string:{}",int_1,float_1,bool_1,char_1,string_1 );

 // with variables we can also use const and static eg 

 const _power : f64 = 45.5666;

 static _win: f32 = 78.99;

 println!("Variables using  Constant :{} & static :{}",_power,_win);


    //  Arrays
    // Arrays  are fixed sized  when one more values is added it will return an error.
    // store data using []
    
    let  numbers : [i32 ; 5] = [3,4,5,6,7];

    println!("The Values in this array are :{:?}",numbers);


    // Vectors
    //These are dynamic arrays..They are arrays that can store  data and they are not fixed

    let mut vec_prac : Vec< i32> = vec![12,56,54,67,33];
    vec_prac.push(84);

    //or
    let mut vec_prac1 : Vec<i32> = Vec::new();
    vec_prac1.push(60);
    vec_prac1.push(67);


    println!("vector value : {:?} \n  vector value with new aand push function: {:?}" ,vec_prac , vec_prac1);

    //Tuples
    //They can store any type of data and they are not fixed

    let  user :(i8 , &str , &str) =(16 , "Victor" , "Kiprotich");

    println!(" I am {2} {1} and I am {0} years old" ,user.0,user.1,user.2);

    //struct
    //Used for custom data storage

    struct User1 {
        id :  u32,
        name : String,
        active: bool,  
    }

    let user2 = User1 {
        id : 41237,
        name : String :: from ("Victor"),
        active : true ,   

    };
     println!("Print user : {} is {}", user2.name, user2.active );

      if user2.id >=500000 {
        println!("This is too huge");
      } else{
        println!("Nothing to worry about");
      }

    //enum
   // enum  Status{
   //   active,
   //   inactive,
  //};
   //let status = Status::active;
//
//
    // if status == Status::active {
    //  println!("This is too complicated");
    //} else{
    //  println!("Nothing is complicated");
    //}

 // Hashmap
 //Is a collection that stores data in key value-pairs
 use  std::collections::HashMap;

 let mut users5=HashMap::new();
 users5.insert(1,"Victor");
 users5.insert(2,"Alice");
 println!("{:?}",users5);

 //Reference and borrowing

 //Smart pointers -are data sturctures that act like a pointer (storing memory address),but have extra intelligence or meta data
 //1. Box(Heap Allocation) -this one allows you to store data on the heap instead of the stack
 let x =Box :: new(10);
 println!("{}",x);
 //2. Rc (shared  Ownership) - used  when you need multiple parts of your program to share data 

 use std:: rc::Rc;

 let data  = Rc::new("Shared data ");
 let a = Rc::clone(&data);
 let b = Rc:: clone(&data);
 println!("{}{}",a,b);

 //Persistent data storage

 //1. Writing to a textfile

 use std:: fs::File;
 use std::io::Write;

 let mut file = File::create("data.txt").unwrap();
 file.write_all(b"Hello World
 This is a Beatiful date.Please call alll").unwrap();

 //2. Reading from a file

 use std::fs;

 let content = fs::read_to_string("data.txt").unwrap();
 println!("{}",content);


 //3. Append to a file

 use std::fs::OpenOptions;
 //use std::io::Write;

 let mut filee =OpenOptions::new()
   .append(true)
   .open("data.txt")
   .unwrap();

filee.write_all(b"\n This is a new fuckin line").unwrap();

//Binary file storage

//use std::fs::File;
//use std::io::Write;

let mut fileee =File ::create("data.bin").unwrap();
let bytes_whicharearrays =[1,2,3,4,5,6,7,8];
fileee.write_all(&bytes_whicharearrays).unwrap();



// Serialization( saving structured data)

//1. JSON (using serde)

/*before working on this we first have to install dependencies  we go to the Cargo.toml
then we istall the dependenciese at the dependencies section as follows
[dependencies]
serde= {version ="1.0" ,features =["derive"]
serde_json="1.0"
*/
// Then save to json
use serde::{Serialize,Deserialize};
use std::fs::File;

#[derive(Serialize,Deserialize)]
struct User{
  id:32,
  name:String
}

let user = User{id:1 ,name :"Victor".into()};
let file =  File.create("user.Json").unwrap();
serde_json :: to_writer(file, &user).unwrap();


//Reading from Json
use std ::fs::File;
let fileeee = File::open("user.json").unwrap();
let user :User = serde_json::from_reader(fileeee).unwrap();


//csv storage
use std::Writer;

let mut wrt =Writer::from_path("user.csv)").unwrap();
wrt.write_record(&["id","name"]).unwrap();
wrt.write_record(&["1","Victor"]).unwrap();
wrt.flush().unwrap();



//Database storage
//1.SQLite embedded database
//Here too we first have to install dependancies
/*we go to the Cargo.toml
then we istall the dependenciese at the dependencies section as follows
[dependencies]
rsqlite = "0.30"
*/
use rusqlite::{Connction,Result}:
 
let conn = Connection::open("user.db")?;
conn.execute("CREATE A TABLE IF NOT EXIST users (id INTEGER, name TEXT)",[],)?;

  conn.execute("INSERT INTO users (id,name) VALUES (?1,?2)"(1,"Victor"),)?;
  Ok(())


  //2. MYSQL/PostgreSQL

  use tokio_postgres::NoTls;

  #[tokio::main]
  async fn main(){
    let (client,connection) =tokio_postgres::connect("host=localhost user=postgres",Notls).await.unwrap

    client.execute("INSERT INTO  users (name) VALUES ($1)",
  &[&"Victor"],
).await.unwrap();

//Thread-safe shared storage
use std:: sync:: {Arc, Mutex};

let data =Arc::new (Mutex :: new(0));
let data_clone = Arc:: clone(&data);

std::thread ::spawn (move||{
  let mut num = data_clone.lock().unwrap();
  *num +=1;

}).join().unwrap();

  }
