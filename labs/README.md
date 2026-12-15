# Planning and simple temporal networks

Run both dependency-free implementations from the root.

```sh
python3 examples/python/planning_and_time.py
python3 examples/python/planning_and_time.py --test
rustc --edition=2021 -D warnings examples/rust/planning_and_time.rs -o /tmp/planning-demo
/tmp/planning-demo
/tmp/planning-demo --test
rustc --edition=2021 -D warnings --test examples/rust/planning_and_time.rs -o /tmp/planning-test
/tmp/planning-test
```

The first experiment is a unit-cost delete-free domain, so each useful action adds a fact and never removes another. Both searches find four steps in the paper-kit example. The oracle enumerates all relevant action sequences rather than using the search code.

The second encodes a bound of the form `t[v] - t[u] <= w` as an edge. A negative cycle proves inconsistency for this simple temporal network. The oracle checks finite integer assignments for fixture-specific duration bounds; it is not a general resource scheduler.
