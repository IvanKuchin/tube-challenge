use std::collections::{HashSet, VecDeque};

const CAPACITY: usize = 4;
const NUM_TUBES: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Color {
    Yellow,
    Red,
    Green,
    Blue,
    Brown,
}

impl Color {
    fn name(self) -> &'static str {
        match self {
            Color::Yellow => "Yellow",
            Color::Red => "Red",
            Color::Green => "Green",
            Color::Blue => "Blue",
            Color::Brown => "Brown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct State {
    // Each tube stores layers from bottom (index 0) to top (last element).
    tubes: [Vec<Color>; NUM_TUBES],
}

impl State {
    fn is_solved(&self) -> bool {
        self.tubes.iter().all(|tube| {
            tube.is_empty() || (tube.len() == CAPACITY && tube.iter().all(|&c| c == tube[0]))
        })
    }

    fn top_run_len(tube: &[Color]) -> usize {
        let Some(&top) = tube.last() else {
            return 0;
        };
        tube.iter().rev().take_while(|&&c| c == top).count()
    }

    fn can_pour(&self, from: usize, to: usize) -> bool {
        if from == to {
            return false;
        }
        let src = &self.tubes[from];
        let dst = &self.tubes[to];

        let Some(&src_top) = src.last() else {
            return false;
        };
        if dst.len() >= CAPACITY {
            return false;
        }

        // Avoid pointless pours of an already-monochrome tube into an empty tube.
        let is_mono_src = src.iter().all(|&c| c == src_top);
        if dst.is_empty() && is_mono_src {
            return false;
        }

        match dst.last() {
            None => true,
            Some(&dst_top) => dst_top == src_top,
        }
    }

    fn pour(&self, from: usize, to: usize) -> Option<(State, Color, usize)> {
        if !self.can_pour(from, to) {
            return None;
        }

        let mut next = self.clone();
        let color = *next.tubes[from].last()?;
        let run_len = Self::top_run_len(&next.tubes[from]);
        let available_space = CAPACITY - next.tubes[to].len();
        let moved = run_len.min(available_space);

        for _ in 0..moved {
            let c = next.tubes[from].pop()?;
            next.tubes[to].push(c);
        }

        Some((next, color, moved))
    }
}

fn tube_label(idx: usize) -> String {
    let shelf = if idx < 3 { "Top" } else { "Bottom" };
    let pos = match idx % 3 {
        0 => "Left",
        1 => "Middle",
        _ => "Right",
    };
    format!("Tube {} ({} {})", idx + 1, shelf, pos)
}

fn solve(initial: State) -> Option<Vec<(usize, usize, Color, usize)>> {
    if initial.is_solved() {
        return Some(Vec::new());
    }

    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    // parent_idx, move_from_parent
    let mut parents: Vec<Option<(usize, (usize, usize, Color, usize))>> = Vec::new();

    visited.insert(initial.clone());
    queue.push_back((initial, 0usize));
    parents.push(None);

    while let Some((state, node_idx)) = queue.pop_front() {
        for from in 0..NUM_TUBES {
            for to in 0..NUM_TUBES {
                if let Some((next_state, color, moved)) = state.pour(from, to) {
                    if visited.contains(&next_state) {
                        continue;
                    }

                    let child_idx = parents.len();
                    parents.push(Some((node_idx, (from, to, color, moved))));

                    if next_state.is_solved() {
                        let mut path = Vec::new();
                        let mut cur = Some(child_idx);
                        while let Some(idx) = cur {
                            if let Some((p_idx, mv)) = parents[idx] {
                                path.push(mv);
                                cur = Some(p_idx);
                            } else {
                                cur = None;
                            }
                        }
                        path.reverse();
                        return Some(path);
                    }

                    visited.insert(next_state.clone());
                    queue.push_back((next_state, child_idx));
                }
            }
        }
    }

    None
}

fn main() {
    use Color::*;

    // Bottom-to-top for each tube matching the screenshot:
    // Top row: Tube 1 [Green, Green, Red, Yellow], Tube 2 [Brown, Blue, Red, Yellow], Tube 3 [Red, Brown, Blue, Brown]
    // Bottom row: Tube 4 [Yellow, Red, Yellow, Green], Tube 5 [Blue, Green, Blue, Brown], Tube 6 []
    let initial = State {
        tubes: [
            vec![Green, Green, Red, Yellow],
            vec![Brown, Blue, Red, Yellow],
            vec![Red, Brown, Blue, Brown],
            vec![Yellow, Red, Yellow, Green],
            vec![Blue, Green, Blue, Brown],
            vec![],
        ],
    };

    match solve(initial) {
        Some(moves) => {
            println!("Found solution in {} moves:\n", moves.len());
            for (i, (from, to, color, count)) in moves.iter().enumerate() {
                println!(
                    "{}. {} -> {} ({} x {})",
                    i + 1,
                    tube_label(*from),
                    tube_label(*to),
                    count,
                    color.name()
                );
            }
        }
        None => println!("No solution found."),
    }
}
