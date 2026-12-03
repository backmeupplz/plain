---
layout: docs
og_image: /og-ci.png
og_image_alt: "Speed up Foundry tests in CI: Uniswap v4-core on 2 CPUs, 1m43s cold with plain vs 8m57s with forge, 4.9 s cached."
title: "Speed up Foundry tests in CI: 1m43s vs 8m57s with plain"
description: "How to speed up Foundry tests in GitHub Actions: swap forge test for plain test and cache ~/.plain (1m43s vs 8m57s cold on v4-core, 4.9 s cached)."
jsonld: |
  {"@context": "https://schema.org", "@graph": [{"@type": "TechArticle", "headline": "How to speed up Foundry tests in CI with plain", "description": "How to speed up Foundry tests in GitHub Actions: swap forge test for plain test and cache ~/.plain (1m43s vs 8m57s cold on v4-core, 4.9 s cached).", "datePublished": "2026-10-29", "dateModified": "2026-12-03", "author": {"@type": "Person", "name": "Nikita Kolmogorov", "url": "https://borodutch.com"}, "publisher": {"@type": "Organization", "name": "plain", "url": "https://getplain.org"}, "mainEntityOfPage": "https://getplain.org/docs/ci/", "image": "https://getplain.org/og-ci.png"}, {"@type": "FAQPage", "mainEntity": [{"@type": "Question", "name": "How do I speed up Foundry tests in CI without rewriting my tests?", "acceptedAnswer": {"@type": "Answer", "text": "Replace forge test with plain test in your CI workflow and cache ~/.plain/cache, ~/.plain/solc and ~/.plain/salt. plain reads your existing foundry.toml and Solidity tests as-is. Pinned to 2 CPUs on Uniswap v4-core (via-IR), plain 0.5.0 cut a cold run from 8m57s to 1m43s (5.2x faster), an unchanged rerun from 29.6 s to 4.1 s (7.2x faster), and a fresh clone with a restored cache to 4.9 seconds."}}, {"@type": "Question", "name": "Do I need Foundry installed in CI to run plain?", "acceptedAnswer": {"@type": "Answer", "text": "No. plain is a single 11 MB binary that downloads the solc versions required by your pragmas and ships forge-std built in."}}, {"@type": "Question", "name": "Does plain read my existing foundry.toml and CI profile?", "acceptedAnswer": {"@type": "Answer", "text": "Yes. plain reads your solc version, optimizer, via-IR, remappings, fuzz and invariant settings from foundry.toml, and FOUNDRY_PROFILE=ci activates your [profile.ci] block just like forge."}}, {"@type": "Question", "name": "Why do I have to cache ~/.plain/salt along with cache and solc?", "acceptedAnswer": {"@type": "Answer", "text": "plain mixes a per-machine salt from ~/.plain/salt into its build cache keys. Restoring only ~/.plain/cache and ~/.plain/solc misses the build cache and forces a full recompile; caching all three directories keeps fresh CI clones fast."}}, {"@type": "Question", "name": "Do fuzz tests run with new inputs on every CI run?", "acceptedAnswer": {"@type": "Answer", "text": "By default plain uses a fixed fuzz seed so unchanged suites stay cached. To draw fresh fuzz inputs on every CI run, pass a numeric seed such as --seed ${{ github.run_number }} on plain 0.5.0 (newer releases also accept --seed random)."}}]}]}
---

# How to speed up Foundry tests in CI
{: .no_toc}

<p class="lead">To speed up Foundry tests in CI without changing your Solidity suite or <code>foundry.toml</code>, install <code>plain</code> in one line, swap <code>plain test</code> in for <code>forge test</code>, and cache three paths under <code>~/.plain</code>. Pinned to 2 CPUs on Uniswap v4-core (39 via-IR suites), <code>plain</code> 0.5.0 cut a cold run from <strong>8m57s to 1m43s (5.2&times; faster)</strong>, an unchanged rerun from <strong>29.6 s to 4.1 s (7.2&times; faster)</strong>, and a single-test edit from <strong>27.2 s to 1.0 s (27&times; faster)</strong>, while a fresh clone with a restored cache finished in <strong>4.9 seconds</strong>.</p>

Tested on 29 October 2026 on Linux x86_64 with plain 0.5.0 and forge 1.8.6 against [Uniswap v4-core](https://github.com/Uniswap/v4-core) at commit `bea7f6d` (39 test suites, via-IR, solc 0.8.26), and re-checked on 3 December 2026 on Linux x86_64 with plain 0.5.0 (`install`, `init`, `test`, `fmt --check`, `--seed`, and clean-`HOME` cache restores). I ran every command below myself. The GitHub Actions YAML was not run on a hosted GitHub runner because I don't have one; instead I pinned everything to 2 CPUs with `taskset -c 0,1` on a single box to approximate a 2-core CI runner.

* TOC
{:toc}

## Measured Foundry CI speed-up

I ran each command once on the same machine, pinned to 2 CPUs, running `plain` 0.5.0 and `forge` 1.8.6 back-to-back on the same Uniswap v4-core checkout. These are single runs rather than averages, so your repo and runner will differ.

<style>
table.cards { display: table; width: 100%; border-collapse: collapse; }
table.cards th.us, table.cards td.us { background: rgba(31, 122, 77, 0.10); font-weight: 650; }
@media (prefers-color-scheme: dark) { table.cards th.us, table.cards td.us { background: rgba(76, 195, 138, 0.14); } }
@media (max-width: 719px) {
  table.cards { display: block; overflow-x: visible; }
  table.cards thead { position: absolute; left: -9999px; }
  table.cards tbody, table.cards tr, table.cards td { display: block; width: 100%; }
  table.cards tr { border: 1px solid var(--line); border-radius: 10px; margin: 0 0 12px; padding: 6px 12px; background: var(--card); }
  table.cards td { border: 0; padding: 5px 0; display: flex; justify-content: space-between; gap: 12px; text-align: right; }
  table.cards td.us { background: transparent; color: var(--accent); }
  table.cards td::before { content: attr(data-label); font-weight: 650; text-align: left; color: var(--fg); }
}
</style>

<table class="cards">
<thead><tr><th>CI step (Uniswap v4-core, 2 CPUs)</th><th class="us">plain 0.5.0</th><th>forge 1.8.6</th><th>Speed-up</th></tr></thead>
<tbody>
<tr><td data-label="Step">Cold run, nothing cached</td><td class="us" data-label="plain 0.5.0">1m43s</td><td data-label="forge 1.8.6">8m57s</td><td data-label="Speed-up">5.2&times;</td></tr>
<tr><td data-label="Step">Rerun, nothing changed</td><td class="us" data-label="plain 0.5.0">4.1 s</td><td data-label="forge 1.8.6">29.6 s</td><td data-label="Speed-up">7.2&times;</td></tr>
<tr><td data-label="Step">Add one test, run its suite</td><td class="us" data-label="plain 0.5.0">1.0 s</td><td data-label="forge 1.8.6">27.2 s</td><td data-label="Speed-up">27&times;</td></tr>
<tr><td data-label="Step">Fresh clone, restored cache</td><td class="us" data-label="plain 0.5.0">4.9 s</td><td data-label="forge 1.8.6">n/a</td><td data-label="Speed-up">&mdash;</td></tr>
</tbody>
</table>

The cold run includes downloading `solc` and compiling from scratch: forcing a build with `plain build --force` took 79.9 s and the tests took 19.4 s, while `forge`'s tests took 30.0 s, meaning almost all of `forge`'s 8m57s went to via-IR compilation. On the unchanged rerun, `plain` pulled 565 test results straight from cache and only ran the rest, whereas `forge` re-ran the whole suite.

For the single-test edit, I appended a one-line test to `test/types/Slot0.t.sol` and ran just that suite (`--mc TestSlot0`); running all 39 suites after the same edit took `plain` 3.8 s. The fresh-clone run was a brand-new `git clone --recurse-submodules` with `~/.plain/cache`, `solc` and `salt` copied into a clean home directory. On plain 0.5.0 that time holds only at the same checkout path (see [What the cache holds](#what-the-cache-holds)); newer releases drop the path from the key, though I haven't re-timed v4-core in a second directory, and I didn't time `forge` on this step.

## Why Foundry CI is slow and what plain changes

Most slow Foundry CI runs spend their time in `solc` rather than in test execution, especially when `via_ir = true` is on. Whenever a test contract executes `new Vault(...)`, `solc` compiles and optimizes `Vault` all over again inside each test file that deploys it, and on every pull request `forge` re-runs unchanged test suites even when neither the contracts under test nor the test code changed.

`plain` speeds up both compilation and test execution without changing deployed bytecode (what `solc` produces for your contracts stays byte-for-byte identical):

- **Tests deploy compiled artifacts instead of re-embedding `src/`.** `plain` rewrites `new X(...)` in test files to deploy `X`'s already-compiled artifact while keeping constructor type checks intact, cutting via-IR compile work across large test suites.
- **Test files split into parallel units and cache by content hash.** Editing one test recompiles only the touched unit, and editing a function body inside `src/` doesn't recompile test files whose imported interfaces didn't change.
- **Unchanged suites reuse cached results across clones.** Both compiled artifacts and passing test results live in `~/.plain/cache`, shared across worktrees and fresh CI checkouts. Cold builds also peak around 0.7 GB of RAM under `plain` on v4-core, compared to 3.2 to 4.6 GB for Foundry and Hardhat.

## The GitHub Actions workflow

{% raw %}
```yaml
name: tests
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          submodules: recursive
      - uses: actions/cache@v4
        with:
          path: |
            ~/.plain/cache
            ~/.plain/solc
            ~/.plain/salt
          key: plain-${{ runner.os }}-${{ github.sha }}
          restore-keys: plain-${{ runner.os }}-
      - run: curl -fsSL https://getplain.org/install | sh
      - run: ~/.plain/bin/plain test
```
{% endraw %}

Pass `submodules: recursive` to checkout because `plain` reads `lib/` straight from disk like `forge` does; only `forge-std` ships built in. The installer finishes in about 3 seconds: it grabs the release binary for your OS, verifies it against `SHA256SUMS`, and drops an 11 MB binary into `~/.plain/bin`. `plain test` exits non-zero on any failure so CI goes red just like `forge`, and any `[profile.ci]` block in `foundry.toml` kicks in with `FOUNDRY_PROFILE=ci`.

## What the cache holds

`plain` stores three things outside the repo that you want restored between runs:

- `~/.plain/solc` holds downloaded compilers (29 MB on v4-core for solc 0.8.26; 16 MB for solc 0.8.39 in our 3 December 2026 check).
- `~/.plain/cache` stores compiled artifacts and test results by content hash (7.9 MB on v4-core), shared across every checkout on the machine.
- `~/.plain/salt` is a per-machine random salt mixed into every cache key for builds and test runs. That stops a copied cache file from masquerading as a local build or test result, which also means a different salt invalidates the build cache. plain 0.5.0 left the salt out of test-result keys, so a mismatched salt recompiled everything while still reusing test results whenever the bytecode matched; newer releases re-run every suite.

I learned about the salt the hard way. On Uniswap v4-core, copying just `cache` and `solc` into a fresh home directory still left a new clone taking 1m42s because nothing matched; dropping `salt` in next to them cut that same run to 4.9 seconds. Re-checking on 3 December 2026 with `plain 0.5.0` on a fresh `plain init` project (`solc 0.8.39`) showed the exact same split: restoring `cache`, `solc` and `salt` into a clean `HOME` ran `plain test` in `0.018 s` (1.41 ms in test execution, 0 files compiled), whereas restoring only `cache` and `solc` without `salt` forced a full recompile and took `1.372 s`.

Your checkout path doesn't need to match the machine that built the cache in releases after 0.5.0. Test results key off paths relative to the project root, so cloning into another folder (like GitLab's `builds/<runner>/<concurrency id>/...`, self-hosted runner workdirs or git worktrees) still gets cache hits. Only path-sensitive suites re-run: anything that calls `vm.projectRoot()`, passes a file cheatcode an absolute path, a `..` segment, a symlink or a path outside the repo, or hits a file-read error containing an absolute path. On plain 0.5.0, the absolute path was still hashed into every test key, so on 9 November 2026 the same fresh clone took 2.5 s at the original path versus 10.2 s in a different folder (contracts came from cache, tests re-ran). GitHub Actions reuses the same checkout path anyway, so the YAML above already hits the cache on 0.5.0.

Since a restored cache is trusted like your own build output, only restore it in workflows you control.

## One v4-core test fails under both tools

Both tools hit the same single failure on this commit: `plain` printed `597 passed, 1 failed` and `forge` 1.8.6 printed `597 tests passed, 1 failed, 0 skipped (598 total tests)`. The failing test is `test_fuzz_getTickAtSqrtPrice_getSqrtPriceAtTick_relation`, which both trip on `-887273`. That input clamps to tick 887271, whose next tick sits right at `MAX_SQRT_PRICE`, causing `TickMath.getTickAtSqrtPrice` to revert with `InvalidSqrtPrice`.

I double-checked this on 4 November 2026 across forge 1.8.6, forge 1.5.1 and plain 0.5.0 on the same checkout. With the repo's `0x4444` seed, forge 1.8.6 hit that input on the second fuzz run and forge 1.5.1 hit it after 977 runs. Trying 30 seeds at 1,000 runs, 30 at 10,000 runs and 10 at 100,000 runs caught it every time. As written, that fuzz test turns CI red on either tool because both execute the exact same `TickMath` code.

An earlier draft of this section claimed `forge` passed all 598 tests because I misread the total in its summary line; I fixed that on 4 November 2026.

## Compatibility notes before swapping CI

Like forge 1.x, `plain` rejects tests named `testFail...` and tells you to switch to `vm.expectRevert`. On [solmate](https://github.com/transmissions11/solmate) (commit `89365b8`), that accounted for all 278 failures out of 568 tests, and `forge` 1.8.6 failed the exact same 278 (see [Use plain in an existing Foundry project](/docs/foundry-projects/)). Any repo still on `testFail` needs those tests renamed before either tool will pass them.

`plain` doesn't generate gas snapshots or coverage reports yet, so keep a separate `forge` job if your CI gates on those, and check [what plain doesn't do yet](/docs/#what-plain-doesnt-do-yet) before switching over.

## Questions

**Do I need Foundry installed in CI?** No. `plain` fetches the `solc` versions your project needs and bundles `forge-std`.

**Does it use my `foundry.toml`?** Yes. It reads your `solc` version, optimizer, via-IR, remappings, fuzz and invariant settings, and the rest of the [Foundry settings](/docs/#foundry-projects) it supports as-is.

**Do fuzz tests get new inputs on every run?** Not by default, since `plain` fixes its fuzz seed so passing fuzz and invariant suites stay cached until code changes. On plain 0.5.0, pass a numeric seed such as `~/.plain/bin/plain test --seed {% raw %}${{ github.run_number }}{% endraw %}` to test fresh inputs each run like `forge` does (verified on 3 December 2026: `--seed random` returns `error: --seed N` on 0.5.0 and requires a newer release). Non-fuzz suites still come straight from cache when you change the seed.

**Can I run both?** Yes. `plain` only writes inside `.plain/`, leaving `forge`'s `out/` and `cache/` untouched so you can run `forge test` alongside it while comparing.

**Where is the formatter check?** `plain fmt --check` lists unformatted files and exits 1 for CI gates (re-verified on 3 December 2026 on plain 0.5.0). On v4-core it ran in 45 ms (`forge fmt --check` took 50 ms) and flagged 30 of 132 files.
