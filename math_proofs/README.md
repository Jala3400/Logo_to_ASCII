# Math proofs

Proofs in [Lean](https://lean-lang.org/) that the optimizations of Logo to ASCII don't change the result.

- `MathProofs/Limit.lean`: the score of a character is always between a minimum and a maximum, and its absolute and squared differences are never under a minimum. They only need the mean and the standard deviation.
- `MathProofs/Skip.lean`: skipping the characters with a maximum under the best score finds the same character as comparing all of them, including the ties.
- `MathProofs/Search.lean`: joins both for `dot_prod`, `cos`, `min_diff` and `min_diff_sq`.

> **Not reviewed by a human yet.** They were written by an AI. Lean checks that the proofs are valid, but not that the definitions and the theorems match the Rust code.

They use exact numbers, so they don't cover the rounding of `f32`, and they prove the algorithm, not the Rust code.

To check them (the first command is only needed once):

```bash
lake exe cache get
lake build
```
