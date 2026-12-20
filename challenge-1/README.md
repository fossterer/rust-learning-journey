# Challenge 1: The Digital Wallet (Basic)

**Goal:** Create a system to manage a simple wallet.

**Requirements:**
 1. Create a Wallet struct with a balance (f64) and currency (String).
 2. Implement a new associated function to initialize the wallet.
 3. Implement a method add_funds(&mut self, amount: f64) that increases the balance.
 4. Implement a method spend(&mut self, amount: f64) -> Result<(), String> that decreases the balance if funds are available, otherwise returns an Err with a message.

**What this tests:** Structs, &mut self, and Result (Implicit returns).
