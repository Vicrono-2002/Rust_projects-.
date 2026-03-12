/*an example that uses the same bit pattern to represent two different numbers. The type system—not the 
CPU—is what makes this distinction. The following shows the listing’s output:*/


    #![allow(warnings)]

    fn main() {
      //program 1
      let a: u16 = 50115;
      let b: i16 = -15421;
     
      println!("a: {:016b} {}", a, a);
      println!("b: {:016b} {}", b, b);

      //program 2
      /*What happens if we ask Rust to treat a bit
      pattern produced by one type as another?*/

       //changing from one partern to another

      let a: f32 = 42.42;
      let frankentype: u32 = unsafe {
      std::mem::transmute(a)  //No semicolon here. We want the result of this expression to feed into the outer scope.
      };
   
      println!("{}", frankentype); //Views the bits of a 42.42_f32  value as a decimal integer
      println!("{:032b}", frankentype);//{:032b} means to format as a binary via the std::fmt::Binary trait with 32 zeroes padded on the left.
   
        let b: f32 = unsafe {
        std::mem::transmute(frankentype)
        };
        println!("{}", b);
        assert_eq!(a, b); //Confirms that the operation is symmetrical
        }
        