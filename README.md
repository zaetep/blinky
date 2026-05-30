# First Embedded Rust Program

## Overview

This is a basic proof-of-concept program that blinks an LED on the **NUCLEO-U545RE-Q** evaluation board.

## Flashing With probe-rs

This project is set up for `cargo embed` with probe-rs. The board uses the STM32U545RE chip on the NUCLEO-U545RE-Q, so the repo includes an `Embed.toml` with the correct chip selection.

To flash the firmware, connect the board over USB and run:

```bash
cargo embed
```

If you want to override the config explicitly, you can also pass the chip on the command line:

```bash
cargo embed --chip STM32U545RE
```