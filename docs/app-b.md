# Appendix B. Logic as a planning notation

## B.1 Keep symbols and meanings separate

Sentences constrain possible interpretations. Decide which predicates represent state and which rules represent invariant relationships.

## B.2 Use truth assignments for fixed facts

An implication such as ready implies labeled excludes the assignment where ready is true and labeled false. It does not establish either fact by itself.

## B.3 Quantify over objects

For every box there exists a label permits different labels by box; there exists a label for every box requires a single shared one. The order of quantifiers matters before search even begins.
