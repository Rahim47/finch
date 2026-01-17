# Finch

A desktop application built with Rust and [Slint](https://slint.rs/) that calculates and divides your monthly income into various expense categories.

## About

Finch helps you manage your finances by automatically calculating how much of your monthly income should be allocated to different expense categories. Simply enter your monthly income, and the app will break it down into:

- **Rent**: 20%
- **Utilities**: 3.81%
- **Credit Card**: 27.27%
- **Savings**: 18.18%
- **Maintenance**: 4.12%
- **Remaining**: ~26.62%

The app provides a clean, user-friendly interface built with Slint and includes error handling for invalid input.

## Features

- Simple income input interface
- Automatic calculation of expense allocations
- Clear breakdown of all expense categories
- Error handling for invalid input
- Cross-platform desktop application

## Requirements

- Rust (latest stable version)
- Cargo (Rust's package manager)

## Installation

1. Install Rust by following the [official getting-started guide](https://www.rust-lang.org/learn/get-started).

2. Clone this repository:
   ```bash
   git clone https://github.com/YOUR_USERNAME/Finch.git
   cd Finch
   ```

3. Build the project:
   ```bash
   cargo build
   ```

4. Run the application:
   ```bash
   cargo run
   ```

## Building for Release

To create an optimized release build:

```bash
cargo build --release
```

The release binary will be located at `target/release/slint-rust-template` (or `target/release/slint-rust-template.exe` on Windows).

## Development

This project uses:
- **Rust** for the backend logic
- **Slint** for the user interface

For the best development experience, we recommend:
- Using an IDE with Rust support (like [Visual Studio Code](https://code.visualstudio.com) with the Rust extension)
- Installing the [Slint extension](https://marketplace.visualstudio.com/items?itemName=Slint.slint) for `.slint` file support

## License

See the [LICENSE](LICENSE) file for details.

## Author

Aissa Sekkouti
