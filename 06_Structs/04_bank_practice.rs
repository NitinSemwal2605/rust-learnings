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
    balance_paise: u64,
    active: bool,
}

#[derive(Debug)]
struct ClosureReceipt {
    account_no: u64,
    holder_name: String,
    final_payout_paise: u64,
}

impl BankAccount {
    // Associated Function (Constructor, doesn't take self)
    fn open(
        account_no: u64,
        holder_name: String,
        branch: BranchCode,
        initial_deposit_paise: u64,
    ) -> Self {
        Self {
            account_no,
            holder_name,
            branch,
            balance_paise: initial_deposit_paise,
            active: true,
        }
    }

    // Getter Method for Balance (in paise)
    fn get_balance_paise(&self) -> u64 {
        self.balance_paise
    }

    // `&mut self` = mutable borrow to modify `balance_paise`
    fn deposit(&mut self, amount_paise: u64) -> Result<(), String> {
        if !self.active {
            return Err(String::from("Account is inactive"));
        }

        if amount_paise == 0 {
            return Err(String::from("Invalid deposit amount"));
        }

        self.balance_paise = self
            .balance_paise
            .checked_add(amount_paise)
            .ok_or_else(|| String::from("Balance overflow"))?;

        Ok(())
    }

    fn withdraw(&mut self, amount_paise: u64) -> Result<(), String> {
        if !self.active {
            return Err(String::from("Account is inactive"));
        }

        if amount_paise == 0 {
            return Err(String::from("Invalid withdrawal amount"));
        }

        if amount_paise > self.balance_paise {
            return Err(String::from("Insufficient balance"));
        }

        self.balance_paise -= amount_paise;
        Ok(())
    }

    // Consumes the struct because we do not need it after closing the account
    fn close_account(mut self) -> ClosureReceipt {
        self.active = false;
        ClosureReceipt {
            account_no: self.account_no,
            holder_name: self.holder_name,
            final_payout_paise: self.balance_paise,
        }
    }
}

// For Printing purposes
impl BankAccount {
    fn print_statement(&self) {
        println!(
            "Account #{} | Holder: {} | Branch: {}-{} | Active: {} | Balance: {}",
            self.account_no,
            self.holder_name,
            self.branch.0,
            self.branch.1,
            self.active,
            format_inr(self.get_balance_paise())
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

fn format_inr(paise: u64) -> String {
    format!("₹{}.{:02}", paise / 100, paise % 100)
}

fn main() {
    BankBanner::print();

    let mut account1 = BankAccount::open(
        123456,
        String::from("Nitin"),
        BranchCode(String::from("DEL"), 101),
        100_000, // ₹1000.00
    );

    let mut account2 = BankAccount::open(
        123457,
        String::from("Deepak"),
        BranchCode(String::from("DEL"), 101),
        50_000, // ₹500.00
    );

    println!("\n--- Initial Statements ---");
    account1.print_statement();
    account2.print_statement();

    println!("\n--- Transactions ---");
    match account1.deposit(50_000) {
        Ok(()) => println!(
            "Deposit successful. New balance: {}",
            format_inr(account1.get_balance_paise())
        ),
        Err(error) => println!("Error: {error}"),
    }

    match account1.deposit(0) {
        Ok(()) => println!("Deposit successful."),
        Err(error) => println!("Error: {error}"),
    }

    match account2.withdraw(10_000) {
        Ok(()) => println!(
            "Withdrawal successful. New balance: {}",
            format_inr(account2.get_balance_paise())
        ),
        Err(error) => println!("Error: {error}"),
    }

    match account2.withdraw(90_000) {
        Ok(()) => println!("Withdrawal successful."),
        Err(error) => println!("Error: {error}"),
    }

    println!("\n--- Updated Statements ---");
    account1.print_statement();
    account2.print_statement();

    println!("\n--- Closing Account ---");
    let receipt = account2.close_account();
    println!(
        "Closed Account #{} ({}) | Final payout: {}",
        receipt.account_no,
        receipt.holder_name,
        format_inr(receipt.final_payout_paise)
    );
}
