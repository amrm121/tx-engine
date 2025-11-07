
#### Error handling
    - I tried covering most errors that I could think of. Most errors are covered in the
    unit tests, but I might have skipped some edge cases.

#### Should I stop or continue processing when an error is returned?
    - Thinking as a bank or ATM process transactions, if an error happened during a transaction:
    Don't modify the bank state, return the error to the client and keep processing inputs.

#### Can available balance be negative?
    - If a chargeback happens after the user had withrawl funds, then yes. 

#### Should negative amounts in the transactions be invalid?
    - Yes, you can't deposit a negative amount in a ATM.


### AI Usage
 - Used to implement the input generator
 - Used to implement the `de_trim` and `de_trim_optional` functions
 - Used to generate some unit tests


