# Compiler clinic

Run each pair from this folder. Read the error headline, locate the labelled
source line and predict a fix before opening the after file. Change the code
number in all commands for the next pair. These files are separate from Cargo.

```sh
rustc --edition=2024 E0382_before.rs -o check
rustc --explain E0382
rustc --edition=2024 E0382_after.rs -o check
./check
```

Press q to exit a pager. Run ./check only after a successful compile.

## E0308

The annotation requires a floating-point value. Use a decimal literal or convert an existing integer with a suitable conversion such as f64::from.

## E0384

The letters mut inside a name have no special meaning. Put the separate keyword mut after let when the binding must change.

## E0382

Assigning a String transfers ownership. Borrow it if the second name only needs to see the original.

## E0502

A vector may reallocate on push. Copy the small integer before changing the vector, or finish using the shared reference before the push.

## E0597

A slice would outlive its owner here. Move the owned String out of the block so that the printed value is still alive.

## E0004

Rust checks all possible variants of Option even when this particular input is Some. Decide exactly what a missing observation should mean.
