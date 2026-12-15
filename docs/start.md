# Start here

A planning problem asks which sequence or policy can bring a modeled system to a desired condition. Choose the model before you choose search. Use [classical state transitions](02.md) for known deterministic effects, [temporal relations](13.md) for deadlines and overlaps, and the later [uncertain outcome chapters](16.md) when one fixed action sequence is insufficient.

![Three questions for planning](../diagrams/plan-models.svg)

## Forward versus backward lab

Solve a paper-kit prerequisite puzzle by progression and regression. Compare minimum step counts against an independent action-sequence enumerator.

- [Python example](../examples/python/planning_and_time.py)
- [Rust example](../examples/rust/planning_and_time.rs)

## Temporal bounds lab

Model a fixed-duration craft schedule with difference constraints. A deadline of 5 is feasible and a deadline of 4 is not. The experiment compares negative-cycle detection against enumeration for a small integral fixture family.

[Run the labs](../labs/README.md) · [Review questions](review.md)
