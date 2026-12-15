# Appendix A. Search and complexity foundations

## A.1 Reason about a guessed solution

Nondeterministic acceptance means at least one computation branch accepts. It describes a decision model, not a machine that physically tries every branch simultaneously.

## A.2 Search possible states

Define successor generation, repeated-state handling, and the objective separately. A breadth-first traversal minimizes edge count in a finite unit-cost graph, not in a graph with unequal costs.

## A.3 Represent decompositions as alternatives and obligations

An OR choice needs one successful alternative; an AND refinement needs all required descendants. An AND/OR solution cannot generally be represented by a single root-to-leaf path.

## A.4 Measure an algorithm's cost

State how input size is encoded and count the chosen operation on that input. An array search linear in entries may be exponential in a compressed description of the same array.

## A.5 Classify the problem rather than one implementation

An upper bound holds if a suitable algorithm exists. A hardness proof uses a reduction and an inefficient program alone does not establish it.

## A.6 Treat plan existence as sequence recognition

View action names as symbols. Beginning at a fixed initial state, accept sequences whose actions are legal and whose final states satisfy the goal. Distinguish checking a supplied word from asking whether the language is empty.

## A.7 Connect the models

One useful habit is to ask separately what is easy to encode, what is easy to verify, and what is easy to find. These answers can differ even for a tiny domain.
