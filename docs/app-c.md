# Appendix C. Checking properties across executions

## C.1 Check a model instead of a handful of runs

A transition system can expose a failing path even if ordinary examples pass. The result is relative to the modeled initial states and moves.

## C.2 Separate safety and eventuality

A model may never exceed the two-slot capacity yet may never complete a request. The first claim forbids a bad state; the second may require assumptions about progress.

## C.3 State what must hold where

Specify whether the property must hold on every path or whether a witness path suffices. Reachability of a goal is not the same as inevitable arrival.

## C.4 Use graph search and fixed points

Reachability expands successors until no new states appear; recurring behavior may require analyzing cycles. Keep a predecessor trace so a discovered violation can be explained.

## C.5 Manipulate sets of states symbolically

Instead of enumerating each assignment, encode a whole set with a Boolean formula and compute successor sets from a transition relation. This helps when reachable states share representational structure.

## C.6 Use BDDs when their representation is small

An ordered BDD can share subgraphs for common Boolean tests. Variable order can drastically change size, so a symbolic algorithm is not an unconditional space saving.
