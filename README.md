# Rust Workshop

Learn Rust by testing a voltmeter calculation, analysing a batch of relay readings and turning coordinates into an SVG for a pen plotter.

**[Open the interactive course](https://gwb2025.github.io/rust-workshop/)** · [Read the 102-page workbook](https://gwb2025.github.io/rust-workshop/Rust-Workshop.pdf) · [Download the complete ZIP](https://github.com/GWB2025/rust-workshop/archive/refs/heads/main.zip)

## Watch the demonstrations

| Play in the browser | Duration | Code and captions |
| --- | --- | --- |
| [▶ Your first Rust test](https://gwb2025.github.io/rust-workshop/videos/Watch.html) | 1 min 29 s | [Transcript](videos/01-First-Test.txt) · [MP4](https://gwb2025.github.io/rust-workshop/videos/01-First-Test.mp4) |
| [▶ Ownership and borrowing](https://gwb2025.github.io/rust-workshop/videos/Watch.html#borrowing) | 1 min 27 s | [Transcript](videos/02-Borrowing.txt) · [MP4](https://gwb2025.github.io/rust-workshop/videos/02-Borrowing.mp4) |

Select a film, then press **Play**. Jump directly to a step or repeat it while you type. Both films have on-screen captions. Select **Read captions aloud** if your browser offers a local English voice.

## Work through the course

| Lessons | Topics |
| --- | --- |
| [01–05](https://gwb2025.github.io/rust-workshop/Workshop.html#01) | Values, functions, tests, branches and loops |
| [06–10](https://gwb2025.github.io/rust-workshop/Workshop.html#06) | Ownership, borrowing, slices, structs and enums |
| [11–15](https://gwb2025.github.io/rust-workshop/Workshop.html#11) | Error handling, collections, iterators and files |
| [16–20](https://gwb2025.github.io/rust-workshop/Workshop.html#16) | Modules, traits, lifetimes, smart pointers and threads |
| [21–22](https://gwb2025.github.io/rust-workshop/Workshop.html#21) | Futures and declarative macros |

Each lesson includes a runnable example, a quiz, an exercise with three tests, an extension and a worked solution. Try the [compiler clinic](clinic/README.md), [postcard project](projects/plotter/BUILD.md) and [relay analysis](examples/relays.rs) as you progress.

## First session on a Mac

Download and extract the ZIP or clone this repository. Open the folder containing `Cargo.toml`. The GitHub ZIP usually calls it `rust-workshop-main`. You can rename the folder to `Rust-Workshop` to match the instructions in the workbook. Open `Workshop.html` locally to keep studying offline.

In Visual Studio Code, open this extracted folder. Choose Terminal → New Terminal. Check that the terminal is in the folder you opened. With Rust installed, use the following commands. If the shell cannot find Cargo, try `. "$HOME/.cargo/env"` first.

```sh
rustc --version
cargo --version
cargo run --offline --example demo01
cargo test --offline --lib
```

The first example displays 2.38 V and logs 2.376 V. The warm-up has three passing tests. Each numbered exercise is deliberately unfinished. The commands below use lesson 01 as an example.

1. Open `exercises/e01/src/lib.rs`. Read the three tests.
2. Run `cargo test --offline -p e01 --lib`. Expect three failures.
3. Edit the exercise and save. Run that test command again. Try one change at a time.
4. Add a fourth case of your own. Explain which error it would detect.
5. Compare with `solutions/s01/src/lib.rs`. Run `cargo test --offline -p s01 --lib` to verify the reference answer.

Use the same two-digit lesson number for each demonstration, exercise and solution. An example such as `examples/demo01.rs` is a different file from your exercise. All 22 examples can be run without arguments.

## Route through the folder

| Location | When to use it |
| --- | --- |
| `videos/Watch.html` | Watch the two short captioned demonstrations. Read-aloud requires an available local English speech voice. Plain-text transcripts and silent MP4s are beside the player. |
| `src/lib.rs` | Controlled warm-up experiment on page 5. |
| `examples/` | 22 demonstrations plus the rosette generator and relay analysis. |
| `exercises/` and `solutions/` | 22 pairs of editable Cargo libraries, with matching tests. |
| `clinic/README.md` | Six short compiler errors and the corresponding fixes. Start after lesson 10. |
| `projects/plotter/BUILD.md` | A six-stage drawing program with separate starter and solution projects, three example inputs and reference SVGs. Also available under “Build the plotter tool” in the companion. |
| `data/` | Two simulated resistance logs for page 101. |

## Checks and housekeeping

The supplied Rust packages use edition 2024 and only the standard library. Tested with Rust and Cargo 1.99.0 on Apple silicon. The examples, tests and course pages work offline with the toolchain already installed. External reference links require the internet.

From the workshop root, `cargo test --offline --all-targets` checks the warm-up and examples. Use `cargo test --offline -p 's??' --lib` to test all the numbered solutions in a Mac shell. Running tests across the whole workspace also includes your unfinished exercises. The plotter packages are independent. Run `cargo test --offline --manifest-path projects/plotter/solution/Cargo.toml --all-targets` to check the completed plotter and its bonus generator.

Keep the ZIP as a clean copy. Store the working folder in a backed-up location such as Documents/Programming if included in your backup. Cargo's generated target directories can be recreated. The progress ticks are local to your browser and may be reset if you move the files. Your edited Rust code lives in the files themselves.

