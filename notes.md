# Notes

## Variables

- Declare variables using `let` keyword
- Use `snake_case` formating
- If you intentionally want a variable to be unsued, prefix it with a underscore.
  - `_fruits = 10;`
- Variables are immutable by default
  - use mutable keyword if you intend for a variable to change
    - `let mut pullups = 10`
    - `pull_ups = 20`
- Variables are limited to a function scope

- [Rust Error Codes Index](https://doc.rust-lang.org/error_codes/error-index.html)
  - Also available in the terminal
- Variable Shadowing
  - Redeclaring a variable. The orginal variable is replaced by the new one

## Scopes

- You can create nested scopes in Rust
  - Outer and inner scope
  - You can access values in the outer scope from the inner scope
  - This does not work in reverse. Values in the inner scope can not be accessed from the outer scope

## Constants

- Defined with the `const`keyword
- Constants cannot ever change even with the `mut` keyword
- Constants can be declared at any scope and at the file level
  - Have access to a constant within any function in that file
- Constant value must be known at build time
- Must be formated in all uppercase with underscores for spaces
  - `TAX_RATE`
- You have to explicity define the type. The Rust compiler will not infer it.
  - `const TAX_RATE: f64 = 7.25;`

## Type Alias

- Alternate name we can assign to an existing type
- Use the `type` keyword
  - `type Meters = i32;`
  - `type mile_race_length: Meters = 1600;`

# Compiler Directive

- Annotation that tells the compiler how to parse the source code.
- For example if you want to allow an unused variable not to throw a compiler warning
  - `#[allow(unused_variables)]`
  - `let unused_variable = 10;`
- You can add this to functions or the entire file to allow unused variables in a function
- If you want to apply to an entire file you need to add a `!`
  - `#![allow(unused_variables)]`
