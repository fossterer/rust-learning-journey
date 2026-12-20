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
}

fn main() {
    let my_wallet = Wallet::new(30.0, "Dollars");
    println!("Balance is {} {}", my_wallet.balance, my_wallet.currency);
}
