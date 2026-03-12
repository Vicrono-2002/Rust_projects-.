// Simple calculation app using structs traits and impl methods

//Not complete just got tired

#![allow(warnings)]
#[derive(Debug)]
enum Choose_Operator{
    Add,
    Subtract,
    Multiply,
    Divide,
}

struct Data_inputs{
    num1 : f32,
    num2 : f32,
    operation: Choose_Operator,
}

#[derive(Debug)]
enum Return_error{
    Divisible_by_zero,
}

trait Calculate{
    fn calculate(&self)->Result<f64,Return_error>;
}

impl Calculate for Data_inputs{
    fn calculate(&self)->Result<f64,Return_error>{
        match self.operation{
            Choose_Operator::Add=>Ok((self.num1+self.num2).into()),
            Choose_Operator::Subtract=>Ok((self.num1-self.num2).into()),
            Choose_Operator::Multiply=>Ok((self.num1*self.num2).into()),
            Choose_Operator::Divide=> {
                if self.num1 == 0.0{
                    Err(Return_error::Divisible_by_zero)
                }
                else{
                    Ok((self.num1/self.num2).into())
                }
        }
    }
}
}

fn main(){
    let calc_data= Data_inputs{
        num1:50.98,
        num2:45.77,
        operation:Choose_Operator::Divide,
    };

    match calc_data.calculate(){
        Ok(result) =>println!("Result :{}",result),
        Err(err)=>println!("Cuculation Error :{:?}",err)

    }
}


