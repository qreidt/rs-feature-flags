# Tasks: Test how the app behaves under stress

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/stress-tests`, cut from `main`. One commit per task, with its checkbox update in the
same commit. Commits use `stress-tests` as their scope.

- [ ] **1. Race drafts and publishing**
  - Add `concurrent()` to `src/testing.rs`, and tests 1 to 9 to `tests/concurrency.rs`.
  - Done when: the tests give the same answer 10 times in a row.
  - Commit: `test(stress-tests): race drafts and publishing`.
- [ ] **2. Race access and SDK reads**
  - Add tests 10 to 17.
  - Done when: the tests give the same answer 10 times in a row.
  - Commit: `test(stress-tests): race access and sdk reads`.
- [ ] **3. File the confirmed bugs**
  - One Linear issue with a section per bug, and its number in each `#[ignore]`.
  - Done when: `cargo test --test concurrency` passes, and `-- --ignored` fails only for the bugs
    in the issue.
  - Commit: `test(stress-tests): name the issue behind each ignored test`.
- [ ] **4. Build and start the app under fixed limits**
  - Add the container build, the `load` seeder and `run.mjs`.
  - Done when: the limits read back from inside each container match the flags.
  - Commit: `test(stress-tests): run a release build under fixed limits`.
- [ ] **5. Add the load scenarios and run them**
  - Done when: `node tests/load/run.mjs --smoke` runs every scenario, and the Large results are
    below.
  - Commit: `test(stress-tests): load the app at the large profile`.
- [ ] **6. Record it in the specs**
  - `AGENTS.md` gets the commands, `.specs/architecture.md` the gates and the known gaps.
  - Commit: `docs(stress-tests): record the stress tests`.
