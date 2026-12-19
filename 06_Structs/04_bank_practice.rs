use std::io;

// Tuple struct for branch identifier: (city_code, branch_number)
#[derive(Debug)]
struct BranchCode(String, u16);

// Unit-like struct (zero fields)
#[derive(Debug)]
struct BankBanner;

#[derive(Debug)]
struct BankAccount {
    account_no: u64,
    holder_name: String,
    branch: BranchCode,
    balance: f64,
    active: bool,
}

#[derive(Debug)]
struct ClosureReceipt {
    account_no: u64,
    holder_name: String,
    final_payout: f64,
}

impl BankAccount {
    // Associated Function (Constructor, doesn't take self)
    fn open(
        account_no: u64,
        holder_name: String,
        branch: BranchCode,
        initial_deposit: f64,
    ) -> Self {
        Self {
            account_no,
            holder_name,
            branch,
            balance: initial_deposit,
            active: true,
        }
    }

    // Getter Method for Balance
    fn get_balance(&self) -> f64 {
        self.balance
    }

    // `&mut self` = mutable borrow to modify `balance`
    fn deposit(&mut self, amount: f64) {
        if amount <= 0.0 {
            println!("Invalid Deposit Amount");
            return;
        }

        if self.active && amount > 0.0 {
            self.balance += amount;
            println!("Amount deposited: ${amount:.2}");
        }
    }

    fn widthdrawl(&mut self, amount: f64) {
        if amount <= 0.0 {
            println!("Invalid withdrawal amount");
            return;
        }

        if amount > self.balance {
            println!("Insufficient balance");
            return;
        }

        if self.active {
            self.balance -= amount;
            println!("Amount withdrawn: ${amount:.2}");
        }
    }

    // Consumes the struct because we do not need it after closing the account
    fn close_account(mut self) -> ClosureReceipt {
        self.active = false;
        ClosureReceipt {
            account_no: self.account_no,
            holder_name: self.holder_name,
            final_payout: self.balance,
        }
    }
}

// For Printing purposes
impl BankAccount {
    fn print_statement(&self) {
        println!(
            "Account #{} | Holder: {} | Branch: {}-{} | Active: {} | Balance: ${:.2}",
            self.account_no,
            self.holder_name,
            self.branch.0,
            self.branch.1,
            self.active,
            self.get_balance()
        );
    }
}

// For Printing Banner
impl BankBanner {
    fn print() {
        println!("==========================================");
        println!("     W E L C O M E    TO    RUST  BANK    ");
        println!("==========================================");
    }
}

fn read_text(prompt: &str) -> String {
    println!("{prompt}");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    input.trim().to_string()
}

fn read_number(prompt: &str) -> f64 {
    loop {
        let text = read_text(prompt);
        if text.is_empty() {
            return 0.0;
        }
        match text.parse::<f64>() {
            Ok(num) => return num,
            Err(_) => println!("Please enter a valid number."),
        }
    }
}

fn main() {
    BankBanner::print();

    let account_no: u64 = read_text("Enter account number:")
        .parse()
        .unwrap_or(100001);
    let holder_name = read_text("Enter account holder name:");
    let city_code = read_text("Enter branch city code (e.g. DEL):").to_uppercase();
    let branch_no: u16 = read_text("Enter branch number (e.g. 101):")
        .parse()
        .unwrap_or(101);
    let initial_deposit = read_number("Enter initial deposit:");

    let mut account = BankAccount::open(
        account_no,
        holder_name,
        BranchCode(city_code, branch_no),
        initial_deposit,
    );

    println!("\nAccount opened successfully!");
    account.print_statement();

    loop {
        println!("\n--- Menu ---");
        println!("1. Check Balance");
        println!("2. Deposit");
        println!("3. Withdraw");
        println!("4. Print Statement");
        println!("5. Close Account & Exit");

        let choice = read_text("Enter your choice (1-5):");
        if choice.is_empty() {
            break;
        }

        match choice.as_str() {
            "1" => println!("Current Balance: ${:.2}", account.get_balance()),
            "2" => {
                let amount = read_number("Enter deposit amount:");
                account.deposit(amount);
            }
            "3" => {
                let amount = read_number("Enter withdrawal amount:");
                account.widthdrawl(amount);
            }
            "4" => account.print_statement(),
            "5" => {
                let receipt = account.close_account();
                println!(
                    "Closed Account #{} ({}) | Final payout: ${:.2}",
                    receipt.account_no, receipt.holder_name, receipt.final_payout
                );
                break;
            }
            _ => println!("Invalid choice. Please enter 1 to 5."),
        }
    }
}
