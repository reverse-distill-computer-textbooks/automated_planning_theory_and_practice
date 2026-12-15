# Cross-chapter self-check

## What information belongs in a state?

Keep what changes the applicable actions, resulting states, costs or goal truth. A cart’s location is not sufficient if it can carry at most one item. But the path it took need not be in the state unless later constraints depend on it.

## How does search direction matter?

Progression applies a legal action to a full state. Regression asks how a candidate last action changes a desired set of conditions. A lifted operator's variable bindings and consistency still matter. Replay a regressed plan forward to verify legality and goal satisfaction.

## What does a relaxed heuristic forget?

A delete relaxation does not delete facts. If a single hand can move either of two blocks, ignoring deletes can make it appear to hold both. That false promise may still provide a useful lower bound when actions have nonnegative cost and the relaxed problem is solved optimally. A fast extraction algorithm for the relaxed problem need not return that optimal relaxed cost.

## Do independently feasible schedules compose?

No. Each may assume exclusive use of the same shared tool at the same time. A simple temporal network represents difference bounds, not arbitrary resource alternatives. Represent the capacity restriction explicitly before declaring a schedule feasible.

## When is a plan a graph rather than a list?

When runtime observations or outcomes select the next action. Compare the required guarantee: reaching the goal for some outcome sequence, reaching it on all possible paths, or reaching it under a stated fairness assumption. They are not interchangeable.

## What should the execution monitor know?

It needs explicit conditions for continuing, stopping, or reconsidering the plan. A proof in a model says only what follows from that model. If a prerequisite fails or an observation cannot distinguish modeled states, do not treat the paper plan as verified execution.
