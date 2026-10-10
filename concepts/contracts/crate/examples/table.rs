//! Prints the error table as Markdown rows (used to generate ERRORS-AND-CALLBACKS.md §3).
use opgrok_contracts::ErrorCode;
fn main() {
    for &c in ErrorCode::ALL {
        println!("| `{}` | {} | {} | {} | {} |", c.code(), c.http_status(),
            if c.retryable() { "yes" } else { "no" }, c.refund().as_str(), c.message());
    }
}
