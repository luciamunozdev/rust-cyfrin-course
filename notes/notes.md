# Basic Rust Commands

## compile
```bash
cargo build
```
## format code:
```bash
cargo fmt
```

## execute code:
```bash
cargo run
```
* When you run `cargo run`, it is going to look for a `main.rs` file in the `src` directory and execute it. So if you want to run a different file, you need to specify it in the command:
```bash
cargo run --example <example_name>
```

## execute tests:
```bash
cargo test
```

# Attributes
## `#![allow(unused)]`
This attribute is used to suppress warnings about unused code. 


# Functions
- The main function is the entry point of a Rust program. It is where the execution starts.
- The ! macro is used to indicate that a function does not return a value. It is often used in the main function to indicate that the program will exit after executing the code.

To declare a function in Rust, you use the `fn` keyword followed by the function name and parentheses. If the function takes parameters, you can specify them inside the parentheses. The function body is enclosed in curly braces `{}`.

```rust
fn main() {
	println!("Hello, world!"); // This prints "Hello, world!" to the console
}
```
## Function parameters
- You can define a function with parameters by specifying the parameter names and types inside the parentheses.
```rust
fn add (x: i32, y: i32) -> i32 {
	x + y // This function returns the sum of x and y
}
```
* With multiple return values, you can use a tuple to return multiple values from a function.
```rust
fn calculate(x: i32, y: i32) -> (i32, i32) {
	(x + y, x - y) // This function returns a tuple with the sum and difference of x and y
}
```
* The return word is used to return a value from a function. If you want to make the same thing you can simple write the expression at the end of the function without using the return keyword by removing the semicolon.
	- Example without return keyword:
	```rust
	fn multiply(x: i32, y: i32) -> i32 {
		x * y // This function returns the product of x and y
	}
	```
	- Example with return keyword:
	```rust
	fn multiply(x: i32, y: i32) -> i32 {
		return x * y; // This function returns the product of x and y
	}
	```

* function that does not return a value:
```rust
fn print(s: String) {
    println!("{0}{0}{0}{0}{0}", s); // This function prints the string s five times
}
```


# Variables
- Variables in Rust are immutable by default, meaning their values cannot be changed after they are assigned.
- To make a variable mutable, you can use the `mut` keyword when declaring it.
```rust
let mut x = 5; // x is mutable
x = 10; // x can be changed
```

## Type interface
- Rust has a strong type system, which means that every variable has a specific type that is known at compile time.
- You can specify the type of a variable explicitly by using a colon followed by the type name.
```rust
let x: i32 = 5; // x is an integer of type i32
let x = 5; // x is inferred to be of type i32
```
## Shadowing
- Rust allows you to shadow a variable by declaring a new variable with the same name. This can be useful for changing the type of a variable or for reassigning a new value to it.
```rust
let x = 5; // x is an integer
let x = x + 1; // x is now 6, but it is still an integer
let x = "Hello"; // x is now a string, shadowing the previous integer value

* We can use _ as a type placeholder to indicate that we don't care about the type of a variable.
```rust
let x: _ = 5; // x is an integer, but we don't care about the type
```
## Constants
- Constants in Rust are declared using the `const` keyword and must have a type annotation.
- Constants are always immutable and cannot be changed after they are assigned.
```rust
const PI: f64 = 3.14159;
```
* It can be defined at the top level of a module or inside a function.
* Constants are evaluated at compile time, so they can be used in places where a value is required at compile time, such as in array sizes or as default values for function parameters.

## Print variables
- You can print variables to the console using the `println!` macro.
```rust
let x = 5;
println!("The value of x is: {}", x); // The value of x is: 5
```
- The `{}` is a placeholder for the value of the variable, and it will be replaced with the value of `x` when the code is executed.
- You can also use multiple placeholders in a single `println!` statement.
```rust
let x = 5;
let y = 10;
println!("The value of x is: {}, and the value of y is: {}", x, y); // The value of x is: 5, and the value of y is: 10
```
We can use inline formatting to print variables in a more readable way.
```rust
let x = 5;
println!("The value of x is: {x}"); // The value of x is: 5
```
Positional arguments can be used to print variables in a specific order.
```rust
let x = 5;
println!("The value of x is: {0}, and the value of y is: {1}", x, x+x); // The value of x is: 5, and the value of y is: 10
```
## Debugging
- You can use the `{:?}` placeholder to print a variable in debug format.
```rust
let x = (5, "Hello");
println!("The value of x is: {:?}", x); // The value of x is: (5, "Hello")
```

# Scalar types
- Rust has several scalar types, which represent a single value.
- The most common scalar types are integers, floating-point numbers, booleans, and characters.
- Integers can be signed (i32, i64) or unsigned (u32, u64), and they can have different sizes (8, 16, 32, 64 bits).
- Floating-point numbers can be either f32 or f64, which represent 32-bit and 64-bit floating-point numbers, respectively.
- Booleans can be either true or false, and they are represented by the `bool` type.
- Characters are represented by the `char` type, which can represent a single Unicode character.

- [Scalar types](./rust-crash-course/topics/scalar/solutions/examples/scalar.rs) examples

## To run the scalar example, execute the following command in your terminal:

To check overflowing, you can use the `--release` flag to compile the code in release mode, which will optimize the code for performance.This will compile and run the example code in release mode which means it will be optimized for performance.
```shell
cargo run --example scalar --release
```

# Overflow

This examples demostrates how to check for overflow in Rust scalar types, specifically `u32`. It shows how to handle overflow in different ways, such as panicking, silently overflowing, checking for overflow, and allowing overflow explicitly. The example also demonstrates how to use the `checked_add` and `wrapping_add` methods to handle overflow in a controlled manner.
```rust
// File: rust-crash-course/topics/scalar/solutions/examples/scalar.rs
    // Overflow doesn't panic when compiled with --release
    println!("u32 silent overflow: {}", u);

    // Return None on overflow, the :? operator is used to print the result in debug format
    println!("u32 check overflow: {:?}", u32::checked_add(u32::MAX, 1));

    // Explicitly allow overflow
    println!("u32 allow overflow: {}", u32::wrapping_add(u32::MAX, 1));
```
Note that the `u32::checked_add` method returns an `Option<u32>`, which is `None` if the addition overflows, and `Some(value)` if it succeeds. The `u32::wrapping_add` method allows overflow and wraps around the value. 

# Tuples

In Rust, a tuple is a compound data type that allows you to group together a collection of values. Tuples are a fundamental part of the language, offering a simple way to manage related data. They possess several key characteristics:

- Fixed Size: Once a tuple is declared, its number of elements cannot change. This size is fixed and must be known at compile time.
- Mixed Types: Unlike arrays, the elements within a tuple can be of different data types. For example, a single tuple can hold an integer, a boolean, and a character.
- Known at Compile Time: Both the number of elements (its size) and the specific data type of each element must be determined when your Rust program is compiled.

These characteristics make tuples suitable for scenarios where you need a small, fixed collection of potentially heterogeneous items.

## Creating and Declaring Tuples
Creating a tuple in Rust is straightforward. You group the values inside parentheses (), separating each value with a comma. When declaring a tuple, you can also provide type annotations to explicitly define the type of each element.

Consider the following example:

```rust
// Tuples - fixed size, mixed types, known at compile time
fn main() {
    let t: (bool, char, u32) = (true, 'a', 1);
    // ...
}
```
In this snippet:
- `let t: (bool, char, u32)` declares a variable t as a tuple. The type annotation (bool, char, u32) specifies that this tuple will contain three elements: a boolean, a character, and an unsigned 32-bit integer, in that order.
- `= (true, 'a', 1);` initializes the tuple t with the corresponding values: true for the boolean, 'a' for the character, and 1 for the u32 integer.

## Accessing Tuple Elements
To access individual elements within a tuple, Rust uses dot notation followed by the zero-based index of the element you wish to retrieve.

`tuple_name.0` accesses the first element.
`tuple_name.1` accesses the second element.

And so on, for each element in the tuple.

```rust
 // Nested tuple
    let nested = (('a', 1.23), ('b', true, 1), ());
    println!("nested: {}", (nested.0).1);
```

# Arrays
In Rust, an array is a collection of elements that are all of the same type. Arrays are a fundamental data structure in Rust, providing a way to store multiple values in a single variable.

How to declare an array:
```rust
let arr: [i32; 5] = [1, 2, 3, 4, 5];
```
In this example:
- `let arr:` declares a variable named `arr`.
- `[i32; 5]` specifies that `arr` is an array of integers (`i32`) with a fixed size of 5 elements.
- `= [1, 2, 3, 4, 5];` initializes the array with the values 1, 2, 3, 4, and 5.

If we add the word `mut` before the variable declaration, we can change the values of the array later:
```rust
let mut arr: [i32; 5] = [1, 2, 3, 4, 5];
arr[0] = 10; // Now the first element of the array is changed to 10
```
We can also create an array with the same value for all elements:
```rust
let arr: [i32; 5] = [0; 5]; // This creates an array with 5 elements, all initialized to 0
```

## Slice

A slice is a dynamically sized view into a contiguous sequence of elements, which can be part of an array or a vector. Slices are useful when you want to work with a portion of an array or vector without needing to copy the data.

To create a slice, you can use the `&` operator followed by the array or vector name and a range of indices. For example:
```rust
// Slice - size not known at compile time
let nums: [i32; 10] = [-1, 1, -2, 2, -3, 3, -4, 4, -5, 5];

// First 3
let s: &[i32] = &nums[0..3];
// Optional 0 index
let s = &nums[..3];
println!("{:?}", s);

// Middle 4
let s = &nums[3..7];
println!("{:?}", s);

// Last 3
let s = &nums[7..10];
// Optional last index
let s = &nums[7..];
println!("{:?}", s);
```

# String and String Slices
In Rust, strings are represented by two types: `String` and string slices (`&str`). The `String` type is a growable, heap-allocated data structure that represents a string, while string slices are references to a portion of a string.

Key Considerations and Best Practices
Choosing Between String and &str:

- Use `String` when you need ownership of the string data (e.g., returning a string from a function, storing it in a struct that outlives the current scope) or when you need to modify the string.

- Use `&str` for read-only views of string data. It's especially good for function parameters that don't need to take ownership or mutate the string, as this allows the function to accept both String references and string literals.

Leverage Deref Coercion: Remember that Rust's deref coercion (e.g., &String to &str) makes APIs more ergonomic. Design your functions to accept &str when read-only access is sufficient.

Understanding String Literals: String literals (e.g., "hello") are always of type &'static str. This means they are string slices that are guaranteed to live for the entire duration of your program, as they are typically embedded directly into the compiled binary.

```rust
    // String
    let msg: String = String::from("Hello Rust 🦀");
    println!("msg: {msg}");

    let len: usize = msg.len();
    println!("String length = {len}");

    // &str
    let msg: String = String::from("Hello Rust 🦀");
    let s: &str = &msg[..5];
    println!("slice = {s}");

    // String literals are &str
    let hello: &str = "Hello Rust";
    // Convert &str to string
    let hello = "Hello".to_string();

    // Rust automatically converts &String into a &str
    let msg: String = String::from("Hello Rust 🦀");
    print_slice(&msg);
```

# Enum
In Rust, an enum (short for "enumeration") is a powerful data type that allows you to define a type that can be one of several different variants. Each variant can have its own data and behavior, making enums a versatile tool for modeling complex data structures.

### Key Takeaways on Rust Enums
- **Definition**: Enums allow you to define a type by enumerating its set of possible variants.
- **Variant Types**: Variants can be simple (no data), tuple-like (unnamed associated data), or struct-like (named associated data).
- **Derivable Traits**:
 	- `#[derive(Debug)]`: Enables printing enum instances for debugging using the {:?} formatter.
 	- `#[derive(PartialEq)]`: Allows instances of the enum to be compared for equality (==) and inequality (!=).
- **Standard Library Enums**:
	- `Option<T>`: Represents an optional value, either Some(T) (value is present) or None (value is absent). Crucial for handling potentially missing data safely.
	- `Result<T, E>`: Represents the outcome of an operation that can fail, either Ok(T) (success with a value) or Err(E) (failure with an error). Fundamental for robust error handling.

Enums are a cornerstone of Rust's type system, contributing significantly to its safety, expressiveness, and ability to model complex data states and outcomes effectively.

```rust
#![allow(unused)]

#[derive(Debug, PartialEq)]
enum Command {
    Play,
    Stop,
    Skip(u32),
    Back(u32),
    Resize { width: u32, height: u32 },
}

fn main() {
    let cmd = Command::Play;
    let cmd = Command::Skip(60);
    let cmd = Command::Resize {
        width: 500,
        height: 300,
    };

    // Debug
    println!("command: {:?}", cmd);

    // PartialEq
    let cmd0 = Command::Play;
    let cmd1 = Command::Stop;
    println!("{:?} == {:?}  ? {}", cmd0, cmd1, cmd0 == cmd1);

    // Option<T> = Some(T) | None
    let x: Option<i32> = Some(-1);
    let x: Option<i32> = None;
    println!("{:?}", x);

    // Result<T, E> = Ok(T) | Error(E)
    let res: Result<i32, &str> = Ok(100);
    let res: Result<i32, &str> = Err("error 💀");
    println!("{:?}", res);
}
```

# Struct

Structs in Rust are custom data types that allow you to group related data together. They are similar to classes in other programming languages but do not have methods or inheritance. Structs are used to create complex data types that can hold multiple values of different types. If we set the pub keyword before the struct name or before the fields, we can make them public and accessible from other modules.

```rust
#![allow(unused)]

#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}

// Tuple
struct Point3d(i32, i32, i32);

// Empty
struct Empty;

// Nested
#[derive(Debug)]
struct Circle {
    center: Point,
    radius: u32,
}

fn main() {
    // Create
    let p = Point { x: 1.0, y: 1.0 };
    println!("p.x = {}", p.x);
    println!("p.y = {}", p.y);
    // Debug
    println!("{:?}", p);

    let p = Point3d(1, 2, 3);
    println!("{} {} {}", p.0, p.1, p.2);

    let empty = Empty;

    let circle = Circle {
        center: Point { x: 0.0, y: 0.0 },
        radius: 3,
    };
    println!("{:?}", circle);

    // Shortcut
    let x = 1.0;
    let y = 1.0;
    let p = Point { x, y };

    // Copy fields
    let p0 = Point { x: 1.0, y: 2.0 };
    let p1 = Point { x: 2.0, ..p0 };

    println!("{:?}", p1);

    // Update
    let mut p = Point { x: 0.0, y: 0.0 };
    p.x += 1.0;
    p.y += 1.0;
    println!("{:?}", p);
}
```

# Vectors
In Rust, a vector is a dynamic array that can grow or shrink in size. Vectors are part of the standard library and are defined using the `Vec<T>` type, where `T` is the type of elements stored in the vector. Vectors are useful when you need a collection of elements that can change in size at runtime.

```rust
#![allow(unused)]

fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(-1);
    v.push(-2);
    v.push(-3);
    println!("vec: {:?}", v);
    println!("len: {}", v.len());

    // vec! macro to create a vector with initial values
    let v: Vec<i32> = vec![-1, -2, -3];

    // Vec<u8>
    let v = vec![1u8, 2, 3, 4];

    // Initialize with all 5 elements equal to 1
    let v = vec![1u8; 5];
    println!("vec: {:?}", v);

    // Get
    let x = v[1];
    println!("v[1]: {}", x);

    let x: Option<&u8> = v.get(1);
    println!("get: {:?}", x);

    // Update
    let mut v = vec![1, 2, 3];
    v[1] = 10;

    // pop - remove last element
    let mut v = vec![1, 2];
    let x: Option<i32> = v.pop();
    println!("pop: {:?}", x);

    // Slice
    let v = vec![1, 2, 3, 4, 5];
    let s = &v[1..3];
    println!("slice: {:?}", s);
}
```

# HashMap
In Rust, a `HashMap` is a collection that stores key-value pairs. It is part of the standard library and is defined using the `HashMap<K, V>` type, where `K` is the type of keys and `V` is the type of values. `HashMap`s are useful when you need to associate values with unique keys and perform efficient lookups, insertions, and deletions.

```rust
#![allow(unused)]

use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<String, u32> = HashMap::new();

    scores.insert("red".to_string(), 100);
    scores.insert("blue".to_string(), 200);

    // Get
    let score: Option<&u32> = scores.get("red");
    println!("red: {:?}", score);

    let score = scores.get("green");
    println!("green: {:?}", score);

    // Insert
    scores.insert("green".to_string(), 300);

    // Upsert
    let score: &mut u32 = scores.entry("blue".to_string()).or_insert(0);
    *score += 200;

    let score = scores.get("blue");
    println!("blue: {:?}", score);

    println!("scores: {:#?}", scores);
}
```

# If-else
In Rust, the `if` statement is used to execute a block of code based on a condition. The condition must evaluate to a boolean value (`true` or `false`). If the condition is `true`, the code block inside the `if` statement is executed. If the condition is `false`, the code block inside the `else` statement (if provided) is executed.

```rust
#![allow(unused)]

fn main() {
    let x: i32 = 10;

    if x % 2 == 0 {
        println!("{x} is even");
    } else {
        println!("{x} is odd");
    }

    // Return from conditional statement
    let z: i32 = if x > 0 {
        1
    } else if x < 0 {
        -1
    } else {
        0
    };

    println!("{}", z);
}
```

# Loop

```rust
#![allow(unused)]

fn main() {
    // Loop
    let mut i: u32 = 0;
    loop {
        println!("loop {}", i);
        i += 1;

        if i > 5 {
            break;
        }
    }

    // While loop
    let mut i: u32 = 0;
    while i <= 5 {
        println!("while loop {}", i);
        i += 1;
    }

    // For loop
    for i in 0..5 {
        println!("for loop {}", i);
    }

    // Loop array
    let xs = [1, 2, 3];

    // usize
    let n: usize = xs.len();
    for i in 0..n {
        // This will not compile
        // i is usize
        // let k = i + 1u32;
        println!("{}", xs[i]);
    }

    // Loop using iterator
    let v = vec![1, 2, 3];

    // iter - can loop vector multiple times
    for x in v.iter() {
        println!("for loop iter {}", x);
    }

    for x in v.iter() {
        //
    }

    // into_iter - can only loop once
    for x in v {
        //
    }

    /*
    for x in v {
        //
    }
    */

    // Return value from loop
    let mut i: u32 = 0;
    let v = loop {
        i += 1;
        if i > 3 {
            break "i > 3";
        }
    };
    println!("return value from loop {}", v);
}
```
