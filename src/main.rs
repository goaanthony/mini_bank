use std::io;

fn main() {
    let mut money = 0;
    loop {
        println!("===  Tabouret Bank ===");
        println!("Your current money : {}", money);
        println!("1) Deposit money");
        println!("2) Withdraw money");
        println!("3) Exit");

        let mut user_choice = String::new();

        io::stdin()
            .read_line(&mut user_choice)
            .expect("Please enter a valid number");

        let user_choice: u32 = match user_choice.trim().parse() {
            Ok(nombre) => nombre,
            Err(_) => continue,
        };

        match user_choice {
            1 => {
                println!("Insert the amount you want to deposit : ");
                let mut user_deposit_money = String::new();

                io::stdin()
                    .read_line(&mut user_deposit_money)
                    .expect("Please enter a valid number");

                let user_deposit_money: u32 = match user_deposit_money.trim().parse() {
                    Ok(nombre) => nombre,
                    Err(_) => continue,
                };

                money = money + user_deposit_money;
            }
            2 => {
                println!("Insert the amount you want to whitdraw : ");
                let mut user_whitdraw_money = String::new();

                io::stdin()
                    .read_line(&mut user_whitdraw_money)
                    .expect("Please enter a valid number");

                let user_whitdraw_money: u32 = match user_whitdraw_money.trim().parse() {
                    Ok(nombre) => nombre,
                    Err(_) => continue,
                };

                money = money - user_whitdraw_money;
                
            }
            3 => break,
            _ => continue,
        }
    }
}
