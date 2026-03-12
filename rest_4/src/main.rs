// A simple project to manipulate data into  the neaded data
//oKAY WITH THIS APPLICATION , we are going to  work with the data available on our side to output only the simple needed data 
// for example data in a tuple or an array

fn main() {
     print!("___-------- DATA MANIPULATION APP ---------______\n");

    // Create a simple array
     let mut  arr_1 :[i32 ; 14] = [1,2,3,4,5,6,7,8,9,10,11,12,13,14];

     //a simple print out
     println!("{:?} \n {:?}" ,arr_1, arr_1[3]);

     // Then we want to output data from number 8 to 13 using a variable
    let  out_1 = &arr_1[8..14];
    println!("The arrays include:{:?}" ,out_1);

    // print out from  4 to the last index
    println!("{:?}" ,&arr_1[4..]);

    //NB - Before slicing the array remember to always borrow from the parent varable!!!!

    // To change the input of  the array
    for x in arr_1.iter_mut(){
        if *x == 5{
         *x=55;
    }
}


    println!("{:?}",arr_1)
      

}
