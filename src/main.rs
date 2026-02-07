fn main() {
    println!("=== Rust Memory Safety Demonstration ===\n");

    // Test 1: Ownership prevents use-after-free
    test_ownership();

    // Test 2: Borrowing prevents data races
    test_borrowing();

    // Test 3: No null pointer dereferences
    test_no_null_pointers();

    // Test 4: Array bounds checking
    test_array_bounds();

    // Test 5: Automatic memory management
    test_automatic_cleanup();

    println!("\n=== All memory safety tests passed! ===");
}

// Test 1: Ownership System - Prevents use-after-free
fn test_ownership() {
    println!("Test 1: Ownership prevents use-after-free");

    let s1 = String::from("Hello, Memory Safe Rust!");
    let s2 = s1; // Ownership moved to s2

    // This would cause a compile error:
    // println!("{}", s1); // ERROR: value borrowed here after move

    println!("  ✓ Ownership transferred: {}", s2);
    // s2 is automatically dropped here - no manual free() needed!
}

// Test 2: Borrowing - Prevents data races
fn test_borrowing() {
    println!("\nTest 2: Borrowing prevents data races");

    let mut data = vec![1, 2, 3, 4, 5];

    // Multiple immutable borrows are allowed
    let borrow1 = &data;
    let borrow2 = &data;
    println!(
        "  ✓ Multiple immutable borrows: {:?}, {:?}",
        borrow1, borrow2
    );

    // But mutable and immutable borrows can't coexist
    // This would cause a compile error:
    // let mut_borrow = &mut data; // ERROR: cannot borrow as mutable

    // After immutable borrows are done, we can have a mutable borrow
    let mut_borrow = &mut data;
    mut_borrow.push(6);
    println!("  ✓ Mutable borrow after immutable: {:?}", mut_borrow);
}

// Test 3: No null pointer dereferences
fn test_no_null_pointers() {
    println!("\nTest 3: No null pointer dereferences");

    // Rust doesn't have null pointers! Instead, we use Option<T>
    let maybe_value: Option<i32> = Some(42);

    match maybe_value {
        Some(value) => println!("  ✓ Value exists: {}", value),
        None => println!("  ✓ No value (None)"),
    }

    // Safe unwrapping with default
    let value = maybe_value.unwrap_or(0);
    println!("  ✓ Safe unwrap: {}", value);

    // This prevents null pointer dereferences at compile time!
}

// Test 4: Array bounds checking
fn test_array_bounds() {
    println!("\nTest 4: Array bounds checking");

    let arr = [1, 2, 3, 4, 5];

    // Safe access with bounds checking
    match arr.get(10) { // Index out of bounds - returns None
        Some(value) => println!("  ✓ Safe access: {}", value),
        None => println!("  ✓ Index out of bounds handled safely"),
    }

    // This would panic at runtime (but safely, not undefined behavior):
    // let value = arr[10]; // Would panic with clear error message

    println!("  ✓ Bounds checking prevents buffer overflows");
}

// Test 5: Automatic memory management
fn test_automatic_cleanup() {
    println!("\nTest 5: Automatic memory cleanup (RAII)");

    {
        let _resource = String::from("This will be automatically freed");
        println!("  ✓ Resource created");
        // Resource is automatically dropped when it goes out of scope
    } // Resource freed here automatically - no manual free() needed!

    println!("  ✓ Memory automatically cleaned up");
}

// Uncomment these to see compile-time errors that prevent memory unsafety:

/*
// This won't compile - demonstrates ownership protection
fn demonstrate_compile_error_1() {
    let s = String::from("test");
    let s2 = s;
    println!("{}", s); // ERROR: value borrowed after move
}

// This won't compile - demonstrates borrowing rules
fn demonstrate_compile_error_2() {
    let mut v = vec![1, 2, 3];
    let r1 = &v;
    let r2 = &mut v; // ERROR: cannot borrow as mutable while immutable borrow exists
    println!("{:?}", r1);
}

// This won't compile - demonstrates lifetime safety
fn demonstrate_compile_error_3() {
    let r;
    {
        let x = 5;
        r = &x; // ERROR: `x` does not live long enough
    }
    println!("{}", r);
}
*/
