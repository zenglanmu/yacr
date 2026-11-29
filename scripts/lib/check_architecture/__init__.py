"""Cargo patch policy for `scripts/check-architecture.py`.

Split out of the entry script so each code file stays under the 500-line bound;
the entry script keeps the workspace DAG, the layer rules and `main()`.
"""
