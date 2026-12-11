# Tube Challenge

A small Rust solver for the "water sort" / "ball sort" tube puzzle. It finds the **shortest** sequence of pours that sorts every tube into a single color.

![Puzzle example](images/example.png)

## The puzzle

- There are 6 tubes on two shelves (3 on top, 3 on the bottom).
- Each tube holds up to 4 layers of color.
- You may pour from one tube into another only if the destination is empty or its top layer is the same color, and it has free space.
- A pour moves the whole run of matching top layers, as much as fits.
- The puzzle is solved when every tube is either empty or full with a single color.

## How it works

The solver runs a breadth-first search (BFS) over puzzle states:

- Each state is the contents of all tubes, stored bottom to top.
- Already-visited states are skipped.
- Pouring a single-color tube into an empty tube is skipped because it achieves nothing.
- Because the search is breadth-first, the first solution it finds uses the fewest moves.

## Usage

Requires [Rust](https://www.rust-lang.org/tools/install) (edition 2024).

```sh
cargo run --release
```

The starting position in [`src/main.rs`](src/main.rs) matches the image above:

| Tube | Position      | Layers (bottom → top)          |
|------|---------------|--------------------------------|
| 1    | Top Left      | Green, Green, Red, Yellow      |
| 2    | Top Middle    | Brown, Blue, Red, Yellow       |
| 3    | Top Right     | Red, Brown, Blue, Brown        |
| 4    | Bottom Left   | Yellow, Red, Yellow, Green     |
| 5    | Bottom Middle | Blue, Green, Blue, Brown       |
| 6    | Bottom Right  | *(empty)*                      |

To solve another puzzle, change the `initial` state in `main()`. If the number of tubes or the tube size is different, also change the `NUM_TUBES` and `CAPACITY` constants.

## Example output

```text
Found solution in 16 moves:

1. Tube 3 (Top Right) -> Tube 6 (Bottom Right) (1 x Brown)
2. Tube 5 (Bottom Middle) -> Tube 6 (Bottom Right) (1 x Brown)
3. Tube 3 (Top Right) -> Tube 5 (Bottom Middle) (1 x Blue)
4. Tube 6 (Bottom Right) -> Tube 3 (Top Right) (2 x Brown)
5. Tube 1 (Top Left) -> Tube 6 (Bottom Right) (1 x Yellow)
6. Tube 2 (Top Middle) -> Tube 6 (Bottom Right) (1 x Yellow)
7. Tube 1 (Top Left) -> Tube 2 (Top Middle) (1 x Red)
8. Tube 4 (Bottom Left) -> Tube 1 (Top Left) (1 x Green)
9. Tube 4 (Bottom Left) -> Tube 6 (Bottom Right) (1 x Yellow)
10. Tube 2 (Top Middle) -> Tube 4 (Bottom Left) (2 x Red)
11. Tube 5 (Bottom Middle) -> Tube 2 (Top Middle) (2 x Blue)
12. Tube 5 (Bottom Middle) -> Tube 1 (Top Left) (1 x Green)
13. Tube 2 (Top Middle) -> Tube 5 (Bottom Middle) (3 x Blue)
14. Tube 3 (Top Right) -> Tube 2 (Top Middle) (3 x Brown)
15. Tube 4 (Bottom Left) -> Tube 3 (Top Right) (3 x Red)
16. Tube 4 (Bottom Left) -> Tube 6 (Bottom Right) (1 x Yellow)
```

## License

Licensed under the [Apache License 2.0](LICENSE).
