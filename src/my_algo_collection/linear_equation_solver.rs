//! Linear equation solver with configurable number of coordinates (N).
//!
//! One condition is, that all N coordinates never mix and share the same
//! coefficients, so one matrix with N right-hand-side columns solves all
//! coordinates at once.
//! The system is solved with an integer-only Gauss-Jordan elimination, so no
//! floating point, no fractions and no external crates are needed.

use super::utilities::gcd_i128;
use std::{collections::HashMap, fmt};

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub enum Error {
    /// The requested parameter does not occur in any rule.
    UnknownParameter(String),
    /// The rules do not pin the requested parameter down to a single point.
    NotUnique,
    /// The rules contradict each other (e.g. `B is at 1,1` and `B is at 1,2`).
    Inconsistent,
    /// The solution exists but is not an integer coordinate.
    NotIntegral,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

// ---------------------------------------------------------------------------
// String interning: parameter name -> column index
// ---------------------------------------------------------------------------

/// Hands out consecutive numbers (0, 1, 2, ...) for parameter names, in order of
/// first appearance. The number of a parameter is its column in the matrix.
/// A parameter that only ever appears as a dependency gets a number as soon as
/// it occurs in any rule.
#[derive(Default)]
pub struct Interner {
    map: HashMap<String, usize>,
}

impl Interner {
    /// Returns the id of `name`, assigning the next free id on first sight.
    pub fn id(&mut self, name: impl ToString) -> usize {
        let next = self.map.len();
        *self.map.entry(name.to_string()).or_insert(next)
    }

    /// Looks up an id without creating one.
    pub fn get(&self, name: impl ToString) -> Option<usize> {
        let name = name.to_string();
        self.map.get(&name).copied()
    }

    /// Number of distinct parameters seen so far (= number of unknowns).
    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Equations
// ---------------------------------------------------------------------------

/// One equation, stored sparsely:  sum(coef * v[loc]) = (rx, ry)
///
/// `v[loc]` is the (unknown) coordinate of a parameter. The left side is the
/// same for all coordinates; only the right-hand side differs
pub struct Equation<const N: usize> {
    /// (parameter id, coefficient) pairs on the left-hand side.
    pub terms: Vec<(usize, i128)>,
    /// Right-hand side for all coordinates.
    pub coord: [i128; N],
}

pub trait ToEquation<const N: usize> {
    fn to_equation(&self, ids: &mut Interner) -> Equation<N>;
}

/// Turns the given rules into equations. Several rules for the same parameters
/// are fine: each rule simply becomes its own equation.
pub fn build<const N: usize, R: ToEquation<N>>(rules: &[R]) -> (Interner, Vec<Equation<N>>) {
    let mut ids = Interner::default();
    let mut eqs = Vec::with_capacity(rules.len());

    for rule in rules {
        let eq = rule.to_equation(&mut ids);
        eqs.push(eq);
    }
    (ids, eqs)
}

// ---------------------------------------------------------------------------
// Solver
// ---------------------------------------------------------------------------

/// Builds the dense augmented matrix. Layout of each line (row):
///
/// ```text
/// columns 0..n_p   coefficients, one column per parameter
/// column  n_p      right-hand side for first coordinate
/// column  n_p + 1  right-hand side for second coordinate
/// column  n_p + N - 1  right-hand side for nth coordinate
/// ```
fn to_matrix<const N: usize>(eqs: &[Equation<N>], n_p: usize) -> Vec<Vec<i128>> {
    eqs.iter()
        .map(|e| {
            let mut line = vec![0; n_p + N];
            for &(i, coef) in &e.terms {
                // `+=` because a parameter may appear twice in one rule.
                line[i] += coef;
            }
            for (i, c) in e.coord.iter().enumerate() {
                line[n_p + i] = *c;
            }
            line
        })
        .collect()
}

/// Solves the system for ONE parameter, given by its name.
///
/// Other parameters may stay undetermined; only the target has to be pinned
/// down. Uses integer Gauss-Jordan elimination: rows are combined with integer
/// factors (and shortened by their gcd to keep the numbers small).
///
/// `eqs` and `ids` must come from the same call to [`build`]. A target that
/// occurs in no rule yields `Error::UnknownParameter`.
pub fn solve_for<const N: usize>(
    eqs: &[Equation<N>],
    ids: &Interner,
    target: &str,
) -> Result<[i128; N], Error> {
    // Number of unknowns = number of matrix columns for parameters.
    let n_p = ids.len();
    // Resolve the name to a column index (this shadows the `&str` parameter;
    // the error closure still sees the original name).
    let target = ids
        .get(target)
        .ok_or_else(|| Error::UnknownParameter(target.to_string()))?;

    let mut m = to_matrix(eqs, n_p);

    // `rank` = number of pivot rows handed out so far; it is also the index of
    // the next row that may become a pivot row.
    let mut rank = 0;
    // For every parameter: the row that ended up as its pivot row (if any).
    let mut pivot_row: Vec<Option<usize>> = vec![None; n_p];

    for (col, pivot_row_item) in pivot_row.iter_mut().enumerate().take(n_p) {
        // 1. Find a row (at or below `rank`) that still contains this parameter.
        //    If there is none, the parameter is "free": nothing determines it.
        let Some(p) = (rank..m.len()).find(|&r| m[r][col] != 0) else {
            continue;
        };
        // 2. Move it into the pivot position.
        m.swap(rank, p);

        // 3. Eliminate this parameter from every other row:
        //    row_r = row_r * (a/g) - pivot_row * (b/g)  makes entry `col` zero.
        for r in 0..m.len() {
            if r == rank || m[r][col] == 0 {
                continue;
            }
            let (a, b) = (m[rank][col], m[r][col]);
            let g = gcd_i128(a, b);
            let (fa, fb) = (a / g, b / g);
            for c in 0..n_p + N {
                m[r][c] = m[r][c] * fa - m[rank][c] * fb;
            }
            // Keep the numbers small: divide the whole line by its gcd.
            let g = m[r].iter().fold(0, |acc, &v| gcd_i128(acc, v));
            if g > 1 {
                m[r].iter_mut().for_each(|v| *v /= g);
            }
        }

        *pivot_row_item = Some(rank);
        rank += 1;
    }

    // Lines from `rank` on have only zeros on the left: every parameter column
    // is either a pivot column (eliminated from all other rows) or a free
    // column (no such line contained it). So only the right side is left.
    debug_assert!(
        m[rank..]
            .iter()
            .all(|line| line[..n_p].iter().all(|&v| v == 0))
    );

    // `0 = 0` is a harmless duplicate, `0 = k` (k != 0) is a contradiction.
    if m[rank..]
        .iter()
        .any(|line| line[n_p..].iter().any(|c| *c != 0))
    {
        return Err(Error::Inconsistent);
    }

    // The target needs its own pivot row ...
    let r = pivot_row[target].ok_or(Error::NotUnique)?;
    // ... and that row must not depend on any free parameter.
    if (0..n_p).any(|c| c != target && m[r][c] != 0) {
        return Err(Error::NotUnique);
    }

    // The row now reads `d * target = rhs`.
    let d = m[r][target];
    if m[r][n_p..].iter().any(|c| c % d != 0) {
        return Err(Error::NotIntegral);
    }
    let mut out = [0; N];
    for (i, c) in m[r][n_p..].iter().enumerate() {
        out[i] = c / d;
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    // Test input is take from Advent of Code 2026, day 7 ("Lava Flows"), see https://adventofcode.com/2026/day/7
    // Every input line of the riddle is a *linear equation* over the unknown coordinates:
    //
    // A is at 10,20          ->   A = (10, 20)
    // B is +3,-4 from A      ->   B - A = (3, -4)
    // M is between A and C   ->   2M - A - C = 0      (exactly halfway)
    //
    // This simple example is used as basis for testing. Same parsing helpers
    // have been created to transforms input to Rule and than to Equation,
    // showing an example of how to use trait ToEquation.
    //

    use super::*;

    // ---------------------------------------------------------------------------
    // Parsing
    // ---------------------------------------------------------------------------

    /// The three kinds of input lines.
    #[derive(Debug, PartialEq)]
    pub enum Rule {
        /// `A is at 10,20`
        At { loc: String, x: i64, y: i64 },
        /// `B is +3,-4 from A`
        Rel {
            loc: String,
            dx: i64,
            dy: i64,
            base: String,
        },
        /// `M is between A and C`
        Between { loc: String, a: String, b: String },
    }

    /// Parses `"12,-5"` (also `"+12,-5"`) into a pair of integers.
    fn parse_pair(s: &str) -> (i64, i64) {
        let (a, b) = s.split_once(',').expect("unsupported format");
        // `i64::from_str` accepts a leading '+', so "+17" works as well.
        (
            a.parse().expect("parse error"),
            b.parse().expect("parse error"),
        )
    }

    /// Parses one input line by splitting on whitespace and matching the shape.
    pub fn parse_line(line: &str) -> Rule {
        let t: Vec<&str> = line.split_whitespace().collect();
        match t.as_slice() {
            [loc, "is", "at", xy] => {
                let (x, y) = parse_pair(xy);
                Rule::At {
                    loc: loc.to_string(),
                    x,
                    y,
                }
            }
            [loc, "is", rel, "from", base] => {
                let (dx, dy) = parse_pair(rel);
                Rule::Rel {
                    loc: loc.to_string(),
                    dx,
                    dy,
                    base: base.to_string(),
                }
            }
            [loc, "is", "between", a, "and", b] => Rule::Between {
                loc: loc.to_string(),
                a: a.to_string(),
                b: b.to_string(),
            },
            _ => panic!("unexpected format"),
        }
    }

    impl ToEquation<2> for Rule {
        fn to_equation(&self, ids: &mut Interner) -> Equation<2> {
            match self {
                // loc = (x, y)
                Rule::At { loc, x, y } => Equation {
                    terms: vec![(ids.id(loc), 1)],
                    coord: [i128::from(*x), i128::from(*y)],
                },
                // loc - base = (dx, dy)
                Rule::Rel { loc, dx, dy, base } => Equation {
                    terms: vec![(ids.id(loc), 1), (ids.id(base), -1)],
                    coord: [i128::from(*dx), i128::from(*dy)],
                },
                // 2*loc - a - b = 0   (loc is exactly halfway between a and b)
                Rule::Between { loc, a, b } => Equation {
                    terms: vec![(ids.id(loc), 2), (ids.id(a), -1), (ids.id(b), -1)],
                    coord: [0, 0],
                },
            }
        }
    }

    // Convenience wrapper: parse the example puzzle input and locate `target`
    pub fn solve_parameter(input: &str, target: &str) -> Result<[i128; 2], Error> {
        let rules = input
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(parse_line)
            .collect::<Vec<_>>();

        let (ids, eqs) = build(&rules);
        solve_for(&eqs, &ids, target)
    }

    #[test]
    fn parses_all_three_formats() {
        assert_eq!(
            parse_line("A is at 10606,13707"),
            Rule::At {
                loc: "A".into(),
                x: 10606,
                y: 13707
            }
        );
        assert_eq!(
            parse_line("B is +17,-161 from A"),
            Rule::Rel {
                loc: "B".into(),
                dx: 17,
                dy: -161,
                base: "A".into()
            }
        );
        assert_eq!(
            parse_line("SHOVEL is between F and C"),
            Rule::Between {
                loc: "SHOVEL".into(),
                a: "F".into(),
                b: "C".into()
            }
        );
    }

    #[test]
    fn relative_rule() {
        let input = "A is at 10,20\nB is +3,-4 from A";
        assert_eq!(solve_parameter(input, "B").unwrap(), [13, 16]);
    }

    /// P and Q depend on each other (a cycle) - plain recursion would loop.
    #[test]
    fn cyclic_dependencies() {
        let input = "A is at 0,0\nB is at 12,6\nP is between A and Q\nQ is between P and B";
        assert_eq!(solve_parameter(input, "P").unwrap(), [4, 2]);
        assert_eq!(solve_parameter(input, "Q").unwrap(), [8, 4]);
    }

    #[test]
    fn duplicate_rules_are_fine() {
        let input =
            "A is at 0,0\nB is at 12,6\nB is at 12,6\nP is between A and Q\nQ is between P and B";
        assert_eq!(solve_parameter(input, "P").unwrap(), [4, 2]);
    }

    #[test]
    fn contradiction_is_detected() {
        // The contradiction only shows up in y.
        let input = "B is at 12,6\nB is at 12,9";
        assert!(matches!(
            solve_parameter(input, "B"),
            Err(Error::Inconsistent)
        ));
    }

    #[test]
    fn underdetermined_target() {
        let input = "A is at 0,0\nP is between A and Q";
        assert!(matches!(solve_parameter(input, "P"), Err(Error::NotUnique)));
        assert!(matches!(solve_parameter(input, "Q"), Err(Error::NotUnique)));
    }

    #[test]
    fn only_the_target_has_to_be_determined() {
        // Y and Z are undetermined, but M is pinned down.
        let input = "A is at 0,0\nB is at 10,10\nM is between A and B\nZ is +1,1 from Y";
        assert_eq!(solve_parameter(input, "M").unwrap(), [5, 5]);
        assert!(matches!(solve_parameter(input, "Z"), Err(Error::NotUnique)));
    }

    #[test]
    fn target_without_own_rule() {
        // X never has a rule of its own, it only appears as a dependency.
        let input = "A is at 0,0\nM is between A and X\nM is at 3,3";
        assert_eq!(solve_parameter(input, "X").unwrap(), [6, 6]);
        assert!(matches!(
            solve_parameter(input, "NOPE"),
            Err(Error::UnknownParameter(_))
        ));
    }
}
