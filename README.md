# into-parts

A Rust crate for decomposing structs into their constituent parts.

[![Crates.io](https://img.shields.io/crates/v/into-parts.svg)](https://crates.io/crates/into-parts)
[![Documentation](https://docs.rs/into-parts/badge.svg)](https://docs.rs/into-parts)

## Overview

`into-parts` provides a trait `IntoParts` and a derive macro that allows you to easily decompose a struct into a tuple of its fields. This is particularly useful when you want to consume a struct and transform it into another type, such as a DTO, without having to manually destructure every field.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
into-parts = { version = "0.1.0", features = ["derive"] }
```

## Usage

```rust
use into_parts::IntoParts;

#[derive(IntoParts)]
struct User {
    name: String,
    age: u32,
    email: String,
}

struct UserDto {
    name: String,
    age: u32,
}

impl From<User> for UserDto {
    fn from(user: User) -> Self {
        // Decompose User into (String, u32, String)
        let (name, age, _email) = user.into_parts();
        
        Self { name, age }
    }
}

fn main() {
    let user = User {
        name: "Alice".into(),
        age: 30,
        email: "alice@example.com".into(),
    };
    
    let dto: UserDto = user.into();
    
    assert_eq!(dto.name, "Alice");
    assert_eq!(dto.age, 30);
}
```

## Features

- `derive` (enabled by default): Enables the `#[derive(IntoParts)]` macro.

## License

This project is licensed under either of

 * Apache License, Version 2.0
   ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license
   ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
