use std::result::Result;

struct Wallet {
    balance: f64,
    currency: String,
}

impl Wallet {
    fn new(amount: f64, curr: &str) -> Wallet {
        Wallet {
            balance: amount,
            currency: String::from(curr),
        }
    }

    fn add_funds(&mut self, amount: f64) {
	self.balance += amount;
    }

    fn spend(&mut self, amount: f64) -> Result<f64, String> {
	if amount <= self.balance {
		self.balance -= amount;
		Result::Ok(self.balance)
	}
	else {
		Result::Err(String::from("Error: Insufficient balance"))
	}
    }
}

fn main() {
    let mut my_wallet = Wallet::new(30.0, "Dollars");
    println!("Balance is {} {}", my_wallet.balance, my_wallet.currency);

    my_wallet.add_funds(20.5);
    println!("After adding 20.5, the balance is {} {}", my_wallet.balance, my_wallet.currency);

    let _ = my_wallet.spend(10.73);
    println!("After subtracting 10.73, the balance is {} {}", my_wallet.balance, my_wallet.currency);
}
