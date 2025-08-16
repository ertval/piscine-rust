use scalar::*;
use std::panic;

// Helper macro to safely call functions and catch panics
macro_rules! safe_call {
    ($label:expr, $call:expr) => {
        match panic::catch_unwind(|| $call) {
            Ok(result) => println!("{}: {}", $label, result),
            Err(panic_info) => {
                let msg = if let Some(s) = panic_info.downcast_ref::<&str>() {
                    s
                } else if let Some(s) = panic_info.downcast_ref::<String>() {
                    s
                } else {
                    "Unknown error"
                };
                println!("{}: {}", $label, msg);
            }
        }
    };
}

fn main() {
    // Set a custom panic hook to suppress the default panic output
    panic::set_hook(Box::new(|_| {
        // Do nothing - this suppresses the default panic message
    }));
    // sum
    safe_call!("sum", sum(234, 2)); // 'sum: 236'
    safe_call!("sum", sum(1, 255)); // 'ERROR: attempt to add with overflow'

    // diff
    safe_call!("diff", diff(234, 2)); // 'diff: 232'
    safe_call!("diff", diff(-32768, 32766)); // 'ERROR: attempt to subtract with overflow'

    // product
    safe_call!("pro", pro(23, 2)); // 'pro: 46'
    safe_call!("pro", pro(-128, 2)); // 'ERROR: attempt to multiply with overflow'

    // quotient
    safe_call!("quo", quo(22.0, 2.0)); // 'quo: 11'
    safe_call!("quo", quo(-128.23, 2.0)); // 'quo: -64.115'

    // remainder
    safe_call!("rem", rem(22.0, 2.0)); // 'rem: 0'
    safe_call!("rem", rem(-128.23, 2.0)); // 'rem: -0.22999573'
}
