# Intent trace

Generated from this crate's registry by `cargo test --lib -- --ignored regen`, and
compared against the registry by check 26. Nothing on this page is hand-written.

A row carries what the registry holds, which is a claim's parts and never its
sentence. For a claim marked free the registry holds none of its parts, so a change
to a free claim's wording changes no row here; for a claim held to the controlled
language it changes the row that claim stands in.

Claims: 0 controlled, 1 free, 1 total.
Marks: 0 untraced, 0 untyped-error.

## xtask

Claims: 0 controlled, 1 free, 1 total.
Marks: 0 untraced, 0 untyped-error.

| Claim | Pattern | Language | Implemented by | Validated by |
| --- | --- | --- | --- | --- |
| `xtask::spec::EveryGateFixtureFailsItsGate` | Ubiquitous | free | xtask::selftest::expect_gate_failure (xtask/src/selftest.rs:176), xtask::selftest::run_all (xtask/src/selftest.rs:58), xtask::selftest::run_fixture (xtask/src/selftest.rs:73) | xtask::selftest::tests::a_passing_gate_fails_the_selftest (xtask/src/selftest.rs:253), xtask::selftest::tests::every_gate_fixture_fails_its_gate (xtask/src/selftest.rs:238), xtask::selftest::tests::surviving_mutants_fail_the_gate (xtask/src/selftest.rs:224), xtask::selftest::tests::unknown_fixture_names_are_rejected (xtask/src/selftest.rs:265) |
