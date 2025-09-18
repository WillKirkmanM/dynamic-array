fn main() {
    // 1. Creating a new, empty vector.
    // We must specify the type of the elements it will hold.
    let mut numbers: Vec<i32> = Vec::new();
    println!("Created an empty vector. Length: {}, Capacity: {}", numbers.len(), numbers.capacity());

    // 2. Adding elements using `push`.
    // The `push` method adds an element to the end of the vector.
    println!("\nPushing numbers 1, 2, and 3 onto the vector...");
    numbers.push(1);
    numbers.push(2);
    numbers.push(3);

    // As elements are added, the vector might reallocate memory if its capacity is exceeded.
    println!("Vector after pushes: {:?}", numbers);
    println!("Length: {}, Capacity: {}", numbers.len(), numbers.capacity());

    // We can also create a vector with initial elements using the `vec!` macro.
    let mut colors = vec!["red", "green", "blue"];
    println!("\nCreated a vector with the vec! macro: {:?}", colors);


    // 3. Accessing elements by index.
    // You can access elements like with a standard array.
    // Note: Accessing an out-of-bounds index will cause the program to panic!
    let first_number = numbers[0];
    println!("\nAccessed the first number: {}", first_number);

    // A safer way to access elements is using the `.get()` method,
    // which returns an Option<&T>.
    match numbers.get(1) {
        Some(second_number) => println!("Safely accessed the second number: {}", second_number),
        None => println!("There is no element at index 1."),
    }

    // Trying to access an index that doesn't exist.
    match numbers.get(99) {
        Some(non_existent) => println!("This won't print: {}", non_existent),
        None => println!("Safely handled out-of-bounds access at index 99."),
    }

    // 4. Iterating over the vector.
    println!("\nIterating over the 'numbers' vector:");
    for number in &numbers {
        println!(" - {}", number);
    }

    // 5. Modifying elements in place with a mutable iterator.
    println!("\nMultiplying each number by 2:");
    for number in numbers.iter_mut() {
        *number *= 2; // We use the dereference operator (*) to modify the value.
    }
    println!("Vector after modification: {:?}", numbers);

    // 6. Removing elements.
    // `.pop()` removes the last element and returns it inside an `Option`.
    println!("\nPopping the last element...");
    let popped_element = numbers.pop();
    println!("Popped value: {:?}, Vector is now: {:?}", popped_element, numbers);

    // `.remove()` removes an element at a specific index.
    println!("\nRemoving the element at index 0...");
    if !numbers.is_empty() {
        let removed_element = numbers.remove(0);
        println!("Removed value: {}, Vector is now: {:?}", removed_element, numbers);
    }
}
