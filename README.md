# Rust Nucleo LED Matrix

This repository contains several Rust projects around embedded programming and low-level execution:

- `tp-led-matrix`: an embedded Rust firmware for an STM32L475-based board driving an 8x8 RGB LED matrix.
- `vm`: a small bytecode virtual machine/interpreter written in Rust.
- `fibo`: a simple Rust command-line program computing Fibonacci numbers.

The main project is `tp-led-matrix`, which demonstrates bare-metal embedded Rust development using Embassy, GPIO control, UART communication, DMA, timing management and RGB LED matrix refresh.

## Project Overview

The embedded application runs without a standard library (`no_std`) and without a classical `main` entry point (`no_main`). It uses the Embassy async runtime to manage concurrent tasks on an STM32 microcontroller.

The firmware controls an 8x8 RGB LED matrix and can receive image frames through UART. Each received frame is displayed on the matrix using a row-by-row refresh mechanism.

## Main Features

- Embedded Rust firmware for an STM32L475 target.
- RGB LED matrix control using GPIO bit-banging.
- 8x8 image representation with RGB color support.
- Gamma correction applied before sending pixel data.
- UART image reception using DMA.
- Asynchronous task scheduling with Embassy.
- Triple buffering using a `heapless` memory pool.
- LED matrix refresh using a periodic ticker.
- Simple status LED blinking task.
- Additional Rust projects for a bytecode VM and Fibonacci CLI example.

## Repository Structure

```text
.
├── README.md
├── fibo
│   ├── Cargo.toml
│   ├── Makefile
│   └── src
│       └── main.rs
├── tp-led-matrix
│   ├── Cargo.toml
│   ├── Makefile
│   ├── memory.x
│   ├── Jlink.sh
│   ├── serial_connect.sh
│   ├── one_frame.bin
│   ├── many_ff.bin
│   ├── final.bin
│   └── src
│       ├── lib.rs
│       ├── main.rs
│       ├── image
│       │   ├── mod.rs
│       │   └── gamma.rs
│       └── matrix
│           └── mod.rs
└── vm
    ├── Cargo.toml
    ├── Makefile
    ├── examples
    ├── src
    │   ├── lib.rs
    │   ├── machine.rs
    │   └── main.rs
    └── tests
```

## Embedded LED Matrix Firmware

The `tp-led-matrix` project is the embedded part of the repository.

It is built around three main modules:

| Module | Role |
|---|---|
| `main.rs` | Initializes the microcontroller, starts Embassy tasks, configures UART and launches the display logic. |
| `matrix/mod.rs` | Handles low-level GPIO control of the LED matrix. |
| `image/mod.rs` | Defines the `Color` and `Image` structures used to represent RGB images. |
| `image/gamma.rs` | Provides the gamma correction table used before displaying pixels. |

## How the LED Matrix Works

The matrix is refreshed row by row.

For each row:

1. The firmware selects the row to display.
2. RGB pixel data is sent serially using GPIO pins.
3. Gamma correction is applied to each color component.
4. A latch pulse validates the transmitted data.
5. The next row is selected on the next timer tick.

The refresh ticker is configured at 640 Hz, which corresponds to:

```text
8 rows × 80 Hz refresh rate
```

This gives a stable display while keeping the refresh logic simple.

## Image Format

An image is represented as an 8x8 matrix of RGB pixels.

Each pixel contains three 8-bit color components:

```rust
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub bleu: u8,
}
```

An image contains 64 pixels:

```text
8 × 8 = 64 pixels
```

Since each pixel uses 3 bytes, one full image frame contains:

```text
64 × 3 = 192 bytes
```

The firmware receives image data over UART and updates the displayed image when a new frame is available.

## UART Image Reception

The UART receiver task waits for a frame start byte:

```text
0xFF
```

Then it reads the image data and stores it in an `Image` buffer.

The UART configuration is:

```text
Baudrate: 38400
RX pin: PB7
TX pin: PB6
```

DMA channels are used for UART transfers:

```text
DMA RX: DMA1_CH5
DMA TX: DMA1_CH4
```

Example binary frames are provided in the project:

```text
one_frame.bin
many_ff.bin
final.bin
```

A frame can be sent to the board using:

```bash
cat many_ff.bin > /dev/ttyACM0
```

## Hardware Pin Configuration

The LED matrix is controlled through GPIO pins.

### Matrix control pins

| Signal | Pin |
|---|---|
| SB | PC5 |
| LAT | PC4 |
| RST | PC3 |
| SCK | PB1 |
| SDA | PA4 |

### Matrix row pins

| Row | Pin |
|---|---|
| Row 1 | PB2 |
| Row 2 | PA15 |
| Row 3 | PA2 |
| Row 4 | PA7 |
| Row 5 | PA6 |
| Row 6 | PA5 |
| Row 7 | PB0 |
| Row 8 | PA3 |

### Other pins

| Function | Pin |
|---|---|
| Status LED | PB14 |
| UART RX | PB7 |
| UART TX | PB6 |

## Clock Configuration

The firmware configures the STM32 clock to run at 80 MHz using the internal HSI oscillator and PLL.

```text
HSI = 16 MHz
PLL multiplier = 10
PLL divider = 2
System clock = 80 MHz
```

## Build and Run the Embedded Firmware

Go into the embedded project:

```bash
cd tp-led-matrix
```

Build the project:

```bash
cargo build --release
```

Or use the Makefile:

```bash
make build
```

Run and flash using `probe-rs`:

```bash
cargo run --release
```

Or:

```bash
make run
```

The project is configured for the following target:

```text
thumbv7em-none-eabihf
```

If the target is not installed, add it with:

```bash
rustup target add thumbv7em-none-eabihf
```

The configured probe-rs chip is:

```text
stm32l475vgtx
```

## Serial Configuration

The repository includes a script to configure the serial port:

```bash
./serial_connect.sh
```

It configures `/dev/ttyACM0` with:

```text
38400 baud
raw mode
no echo
```

To send an example image frame:

```bash
make send_bin
```

This command sends `many_ff.bin` to the board through `/dev/ttyACM0`.

## J-Link Debugging

A helper script is provided to launch a J-Link GDB server and RTT client:

```bash
make jlink
```

This runs:

```bash
JLinkGDBServer -device STM32L475VG
JLinkRTTClient
```

## Virtual Machine Project

The `vm` folder contains a small bytecode interpreter written in Rust.

It implements a simple virtual machine with:

- 4096 bytes of memory.
- 16 general-purpose registers.
- Register `r0` used as the instruction pointer.
- Basic instructions for memory access, arithmetic, conditional move and output.

### Supported instructions

| Opcode | Instruction | Description |
|---|---|---|
| `1` | `move_if` | Move a register value if a condition register is non-zero. |
| `2` | `store` | Store a 32-bit register value into memory. |
| `3` | `load` | Load a 32-bit value from memory into a register. |
| `4` | `load_imm` | Load an immediate value into a register. |
| `5` | `sub` | Subtract two registers. |
| `6` | `out` | Output a character. |
| `7` | `exit` | Stop program execution. |
| `8` | `out_num` | Output a register value as a number. |

### Run the VM

Go into the VM project:

```bash
cd vm
```

Run tests:

```bash
cargo test
```

Run an example binary:

```bash
cargo run -- examples/hello_world.bin
```

Other example programs are available in:

```text
vm/examples
```

Examples include:

```text
hello_world.bin
count.bin
factorial.bin
fibonacci.bin
99bottles.bin
```

## Fibonacci CLI Project

The `fibo` folder contains a small Rust command-line program that computes Fibonacci numbers.

It uses the `clap` crate for command-line argument parsing.

### Run the Fibonacci example

Go into the project:

```bash
cd fibo
```

Run the program:

```bash
cargo run -- 10
```

Print intermediate values:

```bash
cargo run -- 10 --verbose
```

Set a minimum value:

```bash
cargo run -- 10 --min 5
```

Example output:

```text
===== iterative fibo =====
fibo(10) = 55
```

## Development Tools

The project uses:

- Rust
- Cargo
- Embassy
- STM32 embedded Rust ecosystem
- `probe-rs`
- J-Link tools
- `defmt`
- `defmt-rtt`
- `panic-probe`
- `heapless`
- `micromath`
- `clap` for the Fibonacci CLI
- Rust unit tests for the VM

## Notes

- The embedded firmware is designed for an STM32L475-based target.
- The LED matrix is controlled manually through GPIO pins.
- The display is refreshed asynchronously using Embassy tasks.
- UART is used to receive image frames at runtime.
- The VM and Fibonacci projects are separate Rust exercises included in the same repository.
- The current README documents the structure and behavior of the existing codebase.
