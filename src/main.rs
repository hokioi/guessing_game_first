use std::io;

fn main() {
    println!("What is your name?");
    let mut user_name = String::new();
    io::stdin().read_line(&mut user_name).expect("Error with input");
    let user_name = user_name.trim();

    loop{
    println!("Hello {user_name}, what number would you like to perform a calculation on?");
    let mut num1 = String::new();
    io::stdin().read_line(&mut num1).expect("Error with input");
//LEARN THIS:
    let num1: i32 = match num1.trim().parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Please enter a valid number.");
            return;
        }
    };

   println!("Would you like to:\n- divide (d)\n- multiply (m)\n- add (a)\n- subtract (s)");
   
   let mut operator_choice = String::new();
   io::stdin().read_line(&mut operator_choice).expect("Error reading input");
   let operator_choice = operator_choice.trim();

   
   if operator_choice == "d" {
        println!("What would you like to divide {num1} by?");
    
        let mut num2 = String::new();
        io::stdin().read_line(&mut num2).expect("Error with input");
        let num2: i32 = match num2.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Please enter a valid number");
                return;
            }
         };
    let answer = num1 / num2 ;
    println!("{num1} divided by {num2} is equal to {answer}");
   }
   
   else if operator_choice == "m" {
        println!("What would you like to multiply {num1} by?");
    
        let mut num2 = String::new();
        io::stdin().read_line(&mut num2).expect("Error with input");
        let num2: i32 = match num2.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Please enter a valid number");
                return;
            }
         };
    let answer = num1 * num2 ;
    println!("{num1} multiplied by {num2} is equal to {answer}");
   }

   else if operator_choice == "a" {
        println!("What would you like to add {num1} to?");
    
        let mut num2 = String::new();
        io::stdin().read_line(&mut num2).expect("Error with input");
        let num2: i32 = match num2.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Please enter a valid number");
                return;
            }
         };
    let answer = num1 + num2 ;
    println!("{num1} added to {num2} is equal to {answer}");
   }
   
   else if operator_choice == "s" {
        println!("What would you like to subtract {num1} by?");
    
        let mut num2 = String::new();
        io::stdin().read_line(&mut num2).expect("Error with input");
        let num2: i32 = match num2.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Please enter a valid number");
                return;
            }
         };
    let answer = num1 - num2 ;
    println!("{num1} subtracted by {num2} is equal to {answer}");
   }
   
   else {
    println!("Error, expected input of either d, m, a, or s");
   }
   println!("Would you like to perform another calculation? \n Enter y or n");
   let mut another = String::new();
   io::stdin().read_line(&mut another).expect("Error reading input");
   let another = another.trim();
   if another == "y" {
    println!("Next calculation");
   }
   else if another == "n" {
    println!("Thank you for using this calculator!");
    break;
   }
   else {
    println!("Are you trying to break the code??");
    break;
   }

   }

}
        
       
