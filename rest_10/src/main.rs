/*This code helps us understand cpu endianness
 Let’s consider a 32-bit integer that represents a number made up of four bytes: AA,
BB, CC, and DD. Listing 5.6 (ch5/ch5-endianness.rs), with the help of our friend
sys::mem::transmute(), demonstrates that byte order matters. When compiled and
executed, the code from listing 5.6 prints one of two things, depending on the endianness of your machine. Most computers that people run for day-to-day work print the
following:1
-573785174 vs. -1430532899
But more exotic hardware swaps the two numbers around like this:
-1430532899 vs. -573785174*/


#![allow(warnings)]
use std::mem::transmute;
fn main() {
 let big_endian: [u8; 4] = [0xAA, 0xBB, 0xCC, 0xDD];
 let little_endian: [u8; 4] = [0xDD, 0xCC, 0xBB, 0xAA];
 let a: i32 = unsafe { transmute(big_endian) };
 let b: i32 = unsafe { transmute(little_endian) };
 println!("{} vs {}", a, b);
}
