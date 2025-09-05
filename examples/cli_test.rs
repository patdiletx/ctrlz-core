// Simple test to verify CLI structure compiles
use clap::Parser;

#[derive(Parser)]
#[command(name = "cli_test")]
#[command(about = "Testing clap CLI structure")]
struct CliTest {
    /// Test argument
    test_arg: Option<String>,
}

fn main() {
    let cli = CliTest::parse();
    println!("CLI test successful!");
    if let Some(arg) = cli.test_arg {
        println!("Test argument: {}", arg);
    }
}