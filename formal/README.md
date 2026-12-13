# Bounded registry properties

The parser requires strictly increasing names. For accepted rows, each key occurs exactly once. Standard binary search on a strictly increasing sequence returns the unique matching key or none: at each step, comparisons exclude only keys that cannot equal the query, and the interval shrinks. Rendering uses the status of that same entry; it never promotes a proposal. These arguments assume the parsed sequence is not modified and do not establish compiler behavior.

Independent finite reference experiment on 2026-12-13: all nonempty subsets of five ordered keys, each assigned independently one of three statuses (4^5 - 1 = 1,023 worlds). Compare binary lookup to linear search for present and absent keys; reject duplicates and adjacent order inversions. Also inspect exact embedded registry blob 5fb7d0cb1193551a0a6c6e301c7e5f9182df22b6 for all 20 entries, uppercase and suffixed near misses. 19,765 assertions passed in an independent JS model. This is bounded model evidence, not execution of the Rust parser or a solver certificate.

The Rust regression below reproduces the finite domain against the actual library. Run cargo test --locked and cargo test --locked --release. Native test results pending.

## Canonical snapshot equality

The snapshot check accepts iff both inputs parse and their complete UTF-8 bytes are equal. Under the stated parser invariant (strict order, unique names, exact status token, ASCII usage), equality implies identical ordered command records, identical lookup outcomes for every string, and identical rendering. Conversely any insertion, deletion, status substitution, usage substitution, line-ending change or byte change violates equality; this does not prove the canonical snapshot itself is correct or complete. A caller must independently authenticate the spec revision and blob before supplying it. The gate is not an installation or permission decision.

New bounded independent model: exact spec and embedded blob `ade150f6e2cdd6f3374961a01fc8d085cdc002eb`, 21 records, 1,023 finite worlds and 13,179 assertions including 63 valid single-row mutations (deletion/status/usage) and malformed/bounds controls. The model uses independent JavaScript binary lookup compared to linear search and exact snapshot comparison. This is not a native test or solver proof. The corresponding Rust tests are in `tests/registry_sync.rs`; the explicit cross-repo test requires an authenticated local spec checkout and cannot silently pass when it is missing.
