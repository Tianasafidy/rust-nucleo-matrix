//! Main source code of the project
//!  
use clap::Parser;

/// Iterative implementation of fibonacci series
fn fibo(n: u32) -> Option<u32> {
    if n <= 1 {
        Some(n)
    } else {
        let mut previous_value: u32 = 1;
        let mut previous_previous_value: u32 = 0;

        for _ in 1..n {
            //use checked_add method to avoid overflow
            if let Some(fibo_value) = previous_previous_value.checked_add(previous_value) {
                previous_previous_value = previous_value;
                previous_value = fibo_value
            } else {
                return None;
            }
        }
        // return previous_value because it's hold the last value of fibo_value
        Some(previous_value)
    }
}

#[derive(Parser, Debug)]
#[command(about, long_about = None)]
struct Args {
    /// The maximal number to print the fibo value of
    value: u32,

    /// Print intermediate values
    #[arg(short, long)]
    verbose: bool,

    /// The minimum number to compute
    #[arg(short, long, default_value_t = 0)]
    min: u32,
}

/// Main process of the executable
fn main() {
    println!("===== iterative fibo =====");
    let args = Args::parse();
    // Call of iterative fibonacci

    for i in args.min..=args.value {
        match fibo(i) {
            Some(y) => {
                //only print the last value if verbose is not set
                if args.verbose || i == args.value {
                    println!("fibo({i}) = {y}");
                }
            }
            None => {
                println!("Loop interupted due to overflow");
                break;
            }
        }
    }
}
