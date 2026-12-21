# Capstone • From pencil sketch to postcard

Make a small command-line program called `plot-mm`. Give it the corners of a triangle, ask it for the amount of inked travel and open the resulting SVG in a browser. Then add a second stroke. Will the machine draw a line between them?

Allow two or three sessions. You will practise defining a data format, making invalid data hard to represent, borrowing slices and separating geometry from file handling. The program generates a drawing for inspection. It never sends commands to a machine.

![Example triangle and underline on a postcard](pair.svg)

## Start at the bench

Use a recent stable Rust toolchain with the 2024 edition. Both packages use only the standard library. Open a terminal in the **plotter** folder containing this guide. Use `starter` for your work and keep `solution` for comparison. There is no need to create another package.

If you would like to see the intended result first, run these commands once.

```sh
cd solution
cargo test --offline
cargo run --offline -- ../triangle.txt my-triangle.svg
cd ..
```

Expect 10 passing library tests and 4 passing command-line tests. Open `solution/my-triangle.svg` in a browser. The page has a small triangle near the top left. The rest is deliberately blank.

Now begin your version. Run the remaining commands from **starter**, unless a step explicitly changes directory.

```sh
cd starter
cargo check --offline
cargo test --offline --no-fail-fast
```

The starter compiles. Thirteen tests fail and one passes. The supplied command-line argument check already works. The six `todo!` expressions compile because they can never return a value. Running one stops the test with a message. Treat each message as a request for a specific implementation.

| Where to look | What to do |
| --- | --- |
| `src/lib.rs` | Complete exercises 1–5. Keep the given signatures, removing leading underscores from parameters as you use them. |
| `src/tests.rs` | Read the unit tests for each behaviour before writing the code. Add your own cases here. |
| `src/main.rs` | Finish exercise 6. The argument handling and exit codes are supplied. |
| `tests/cli.rs` | Observe how Cargo can run the actual executable on temporary files. |
| `../solution/src/` | Compare one function at a time after attempting it. |

Work in short cycles. Run the relevant failing test, write a small change, then run it again. Once it passes, look for a clearer name or a simpler expression. Re-run the tests after every refactor.

## Define the contract

An A6 landscape page is 148 mm wide by 105 mm high. For this project the origin is top left. Positive x runs to the right and positive y runs down. Both axes use millimetres.

```text
# Triangle, then underline
20,20 60,20 20,50 20,20
20,65 60,65
```

- Each non-blank, non-comment line describes a separate pen-down stroke. A line whose first non-space character is `#` is a comment. There are no trailing comments.
- A stroke contains two or more `x,y` pairs separated by whitespace. Use a decimal point and no spaces within a pair. Rust's `f64` parser also accepts scientific notation.
- Coordinates must be finite and within the rectangle, including its edges. Consecutive equal points in the same stroke are errors. Repeating the first point at the end of a triangle closes it. An open stroke stays open.
- Travel starts at the first point and ends at the last. Pen-up travel counts only straight moves between strokes, excluding homing, vertical pen motion and acceleration. The result describes the supplied order. A plotter application might reorder paths.

**Predict the answer.** On graph paper label the triangle points A, B, C, A. AB is 40 mm and CA is 30 mm. Pythagoras gives BC as 50 mm. The closed triangle therefore takes 120 mm of inked travel. Moving from A to the start of the underline takes 45 mm with the pen raised. The underline adds 40 mm of inked travel.

## 1 • Measure one segment

```sh
cargo test --offline --lib distance_
```

Read `distance_handles_diagonals_and_order`. It intentionally subtracts in both directions. In `Point::distance`, rename `_other` to `other`, subtract corresponding coordinates and return the Euclidean length. Try it without writing any mutable variables.

**Hint.** If `dx` and `dy` are both `f64`, then `dx.hypot(dy)` computes their hypotenuse. Omit the semicolon on your final expression so that the function returns the result.

Why can the test use `a` after `a.distance(b)`? Each point holds two numbers and derives `Copy`. Passing by value copies those numbers. A drawing owns growable vectors, so we will pass drawings by reference when we only need to examine them.

**Checkpoint.** One test passes. Before continuing, add a case inside the existing test for a horizontal segment of length 2.5 mm.

## 2 • Turn a pair of numbers into a point

```sh
cargo test --offline --lib point_
```

Give `parse_point` a single token such as `"2.5,4"`. The result should be `Ok(Point { x: 2.5, y: 4.0 })`. If a pair is malformed, return an explanatory `Err(String)` that contains the offending token. Work through these questions in order.

1. Is there a comma? Use `token.split_once(',')`. It returns `Option<(&str, &str)>`. Both pieces borrow the original text.
2. Can you parse both pieces as `f64`? An extra comma makes the second piece invalid. Include which coordinate failed.
3. Are both values finite? Strings such as `NaN` can parse successfully as floating-point values. Reject them with `is_finite()`.
4. Does each value lie within the inclusive bounds? Try `(0.0..=WIDTH).contains(&x)` and the equivalent for height.

Here is the first conversion as a worked example.

```rust
let (a, b) = token
    .split_once(',')
    .ok_or_else(|| format!("expected x,y in '{token}'"))?;
```

`ok_or_else` turns a missing value into a specific error. The closure runs only if needed. The question mark returns early on failure, otherwise the pair is unpacked. In the next conversion, `a.parse::<f64>()` already returns a `Result`. Use `map_err` to convert its error into your own message before applying `?`.

**Checkpoint.** Three point tests pass. Explain why checking only `x < 0.0 || x > WIDTH` would allow a NaN through.

## 3 • Build a valid drawing

```sh
cargo test --offline --lib parse_
```

A `Vec<Vec<Point>>` keeps stroke boundaries. The outer vector holds strokes, the inner vectors hold ordered points. Keep the field private so callers outside the library must go through your parser.

Start with this loop and add the missing operations in your function.

```rust
let mut strokes = Vec::new();
for (index, raw) in text.lines().enumerate() {
    let line = raw.trim();
    if line.is_empty() || line.starts_with('#') {
        continue;
    }
    let number = index + 1;
    // Parse the line into a fresh vector and push it after validation.
}
```

Count lines **before** skipping comments and spaces. The test expects an error on line 4 to begin with `line 4:` even when two previous lines carry no data. Use `line.split_whitespace()` to get tokens. Apply `parse_point(token).map_err(|e| format!("line {number}: {e}"))?` to include the line number.

Before pushing a point, compare `stroke.last()` with `Some(&point)`. The empty case yields `None`, which is exactly what you need for the first point. Reject a line with fewer than two points and reject an empty drawing. Finish with `Ok(Drawing { strokes })`.

**Checkpoint.** Three parser tests pass. The command `cargo test --offline --lib` should now report seven passes and three failures if you retained the original test count.

## 4 • Separate two kinds of travel

```sh
cargo test --offline --lib travel_
```

Draw a table before coding. For the supplied pair, fill in the previous end, start, finish, down and up for each stroke. Then compare your values here.

| Stroke | Previous end | Start | Finish | Down added | Up added |
| --- | --- | --- | --- | ---: | ---: |
| Triangle | None | (20, 20) | (20, 20) | 120 mm | 0 mm |
| Underline | (20, 20) | (20, 65) | (60, 65) | 40 mm | 45 mm |

Start with `let mut total = Travel::default();` and `let mut last_end: Option<Point> = None;`. Inside `for stroke in &self.strokes`, perform three operations.

1. If a previous end exists, add its distance to `stroke[0]` to `total.up`. The parser guarantees at least two points.
2. Visit `stroke.windows(2)` and add the distance between `pair[0]` and `pair[1]` to `total.down`. For A, B, C, A the windows are AB, BC, CA. No wraparound rule is needed.
3. Set `last_end = stroke.last().copied();`. The call to `copied` converts `Option<&Point>` into `Option<Point>` by copying just the last point if present.

Return `total`. Borrowing `&self.strokes` lets you generate the SVG later using the same drawing. Flattening all the points here would charge the 45 mm repositioning move to the inked distance.

**Checkpoint.** Two travel tests pass. The second uses three open strokes with a shared endpoint. Verify the totals 8 mm down and 5 mm up on paper.

## 5 • Export the SVG

```sh
cargo test --offline --lib svg_
```

Open `../pair.svg` in a text editor to see the target structure. The three matching dimensions below give one drawing unit per millimetre when rendered at the declared physical size.

```xml
<svg xmlns="http://www.w3.org/2000/svg" width="148mm" height="105mm" viewBox="0 0 148 105">
  <g fill="none" stroke="#133d5a" stroke-width="0.36" stroke-linejoin="round">
    <polyline points="20,20 60,20 20,50 20,20" />
    <polyline points="20,65 60,65" />
  </g>
</svg>
```

Use `format!` with `WIDTH` and `HEIGHT` to begin your `String`. Use `push_str` to append the opening group, one polyline per stroke and the closing tags. A raw Rust string can contain double quotes. For an attribute that includes a quote followed by a hash, use two hashes around the raw string, as in `r##"stroke="#133d5a""##`.

Try this expression inside your loop to format a single stroke.

```rust
let pairs: Vec<String> = stroke.iter()
    .map(|p| format!("{},{}", p.x, p.y))
    .collect();
let coordinates = pairs.join(" ");
```

Keep the original coordinate precision. Round the final reported distances only. Building attributes from validated numbers also prevents arbitrary text in the source file from becoming SVG markup.

**Checkpoint.** All ten library tests pass. Remove the temporary `#![allow(dead_code)]` and its accompanying comment from your starter. A width of 0.36 mm describes the preview stroke. A real nib determines the mark on paper. Edge points can clip half a stroke, so leave a margin for a physical plot.

## 6 • Wire the library to the command line

```sh
cargo test --offline --test cli
```

Read `run` in `src/main.rs`. Matching a slice against `[input, output]` accepts exactly two arguments. The binary passes borrowed paths to `process`. Cargo exposes the library of package `plot-mm` as `plot_mm` in Rust source.

1. Import `std::fs::{self, File}` and `std::io::Write`. Read the source with `fs::read_to_string(input)`. Convert errors with `map_err` and include `input.display()`.
2. Call `plot_mm::parse(&source)`, then `drawing.svg()` and `drawing.travel()`. Do all validation before attempting to create a file.
3. Call `File::create_new(output)` and add `output.display()` to any error. This operation refuses an existing path even if another process created it moments earlier. A separate existence check followed by `File::create` could overwrite that file.
4. Bind the new file with `let mut file`. Call `file.write_all(image.as_bytes())` and propagate any error. A failed write may leave a partial new file. Report this clearly and use a fresh name on retry.
5. Print the expected summary and return `Ok(())`. The provided `main` reports failures on standard error and returns a failing exit code.

```rust
println!(
    "Paths: {} | Pen down: {:.2} mm | Pen up: {:.2} mm",
    drawing.count(), total.down, total.up
);
```

A command-line test executes the compiled program in a temporary directory. It can check the exit status, the printed text and whether a file was created or preserved. These are behaviours that a geometry test cannot observe.

## Commission your program

```sh
cargo test --offline
cargo run --offline -- ../triangle.txt my-triangle.svg
cargo run --offline -- ../pair.txt my-pair.svg
```

Expected summaries, excluding Cargo's build messages, are

```text
Paths: 1 | Pen down: 120.00 mm | Pen up: 0.00 mm
Paths: 2 | Pen down: 160.00 mm | Pen up: 45.00 mm
```

Open the new SVGs. Check that the triangle is closed and the underline is separate. Run the second command for the pair again, keeping the same filename. You should see a refusal mentioning `my-pair.svg` and retain your original drawing. To produce another version choose a new filename. The first `--` after `--offline` tells Cargo to forward the remaining words to your program.

**Self-assessment.** Explain why a failed parse cannot create a destination, why a point can be copied while the drawing is borrowed, and why an open stroke has one fewer segment than points. If unsure, follow one input token from `parse_point` through `travel` and `svg` to the file.

## Independent extension • Add the incircle

Add a third input file for the triangle and its inscribed circle. The perpendicular sides meet at (20, 20). The inradius is (30 + 40 − 50) / 2 = 10 mm, so the centre is (30, 30). Check that its distance to the hypotenuse `3x + 4y = 260` is also 10 mm.

Start with a test of a new function that generates a regular 64-sided polygon centred at (30, 30). Choose the first point as (40, 30). For indices 0 through 63, use angles `std::f64::consts::TAU * i as f64 / 64.0` and coordinates (30 + 10 cos θ, 30 + 10 sin θ). Append a copy of the first point to close the polygon exactly. Print the coordinates as the second stroke after the triangle, without the underline.

**Check your model.** The polygon has 65 points and 64 edges. The first pen-up gap is √500 mm. Its perimeter is 1280 sin(π/64) mm, slightly shorter than the true circumference. Expect about 182.81 mm of inked travel and 22.36 mm raised. Double the segment count and explain which error decreases. The polygon approximates the incircle. Tangency of the exact circle does not imply all three tangencies survive the approximation.

### Check the extension

See the finished `../incircle.svg` or pass `../incircle.txt` to your own completed program. A worked generator is provided in `../solution/examples/incircle.rs`. Its two extra tests are separate from the 14 core tests. From **starter**, run the following to try the worked extension.

```sh
cd ../solution
cargo test --offline --example incircle
cargo run --offline --example incircle
cargo run --offline -- my-incircle.txt my-incircle.svg
```

The example creates `my-incircle.txt` once and declines to replace it. The second run command turns that file into a drawing. For every test in the solution at once, use `cargo test --offline --all-targets`.

![Triangle with a 64-sided approximation to the incircle](incircle.svg)
