// Simple test for the licensing system
mod licensing;
use licensing::LicenseManager;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 Testing ctrlz licensing system...\n");
    
    // Test 1: Check status without license
    println!("1. Testing status without license:");
    LicenseManager::show_status()?;
    println!();
    
    // Test 2: Try to activate invalid license
    println!("2. Testing invalid license activation:");
    match LicenseManager::activate("INVALID-LICENSE-KEY") {
        Ok(_) => println!("❌ Should have failed!"),
        Err(e) => println!("✅ Correctly rejected: {}", e),
    }
    println!();
    
    // Test 3: Try to activate valid format license
    println!("3. Testing valid format license activation:");
    match LicenseManager::activate("TEST-1234-ABCD-5678") {
        Ok(_) => println!("✅ License activated successfully!"),
        Err(e) => println!("❌ Failed: {}", e),
    }
    println!();
    
    // Test 4: Check status with license
    println!("4. Testing status with license:");
    LicenseManager::show_status()?;
    println!();
    
    // Test 5: Test premium validation
    println!("5. Testing premium validation:");
    match licensing::require_premium() {
        Ok(_) => println!("✅ Premium access granted!"),
        Err(e) => println!("❌ Premium access denied: {}", e),
    }
    println!();
    
    // Test 6: Deactivate license
    println!("6. Testing license deactivation:");
    LicenseManager::deactivate()?;
    println!();
    
    // Test 7: Check status after deactivation
    println!("7. Testing status after deactivation:");
    LicenseManager::show_status()?;
    println!();
    
    println!("🎉 All licensing tests completed!");
    Ok(())
}