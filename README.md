# LeetCode Notes

My LeetCode solutions in **Python** and **Rust**.

## Structure

```
.
├── README.md                 # Solved problem index (this file)
├── python/
│   ├── pyproject.toml
│   └── problems/
│       └── p0001_two_sum.py  # Solution + tests in one file
├── rust/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       └── problems/
│           ├── mod.rs        # Register each problem module here
│           └── p0001_two_sum.rs
└── templates/                # Copy these when starting a new problem
    ├── python.py
    └── rust.rs
```

### Naming convention

`p<4-digit number>_<snake_case_title>` — e.g. `p0001_two_sum.py`, `p0001_two_sum.rs`.

## Running tests

```bash
# Python
cd python && uv run pytest              # all
cd python && uv run pytest problems/p0001_two_sum.py

# Rust
cd rust && cargo test                   # all
cd rust && cargo test p0001             # one problem
```

## Adding a new problem

1. Copy `templates/python.py` → `python/problems/pXXXX_title.py`
2. Copy `templates/rust.rs` → `rust/src/problems/pXXXX_title.rs`, then add `pub mod pXXXX_title;` to `rust/src/problems/mod.rs`
3. Add a row to the table below

## Solved Problems

| # | Title | Difficulty | Topics | Python | Rust | Notes |
|---|-------|------------|--------|:------:|:----:|-------|
| 0001 | [Two Sum](https://leetcode.com/problems/two-sum/) | Easy | Array, Hash Table | [✅](python/problems/p0001_two_sum.py) | [✅](rust/src/problems/p0001_two_sum.rs) | One-pass hash map, O(n) |
| 0005 | [Longest Palindromic Substring](https://leetcode.com/problems/longest-palindromic-substring/) | Medium | Two Pointers, String, Dynamic Programming | [✅](python/problems/p0005_longest_palindromic_substring.py) | [✅](rust/src/problems/p0005_longest_palindromic_substring.rs) | Expand around center, O(n^2) |
| 0049 | [Group Anagrams](https://leetcode.com/problems/group-anagrams/) | Medium | Array, Hash Table, String, Sorting | [✅](python/problems/p0049_group_anagrams.py) | [✅](rust/src/problems/p0049_group_anagrams.rs) | Hash map keyed by sorted letters, O(n * k log k) |
| 0125 | [Valid Palindrome](https://leetcode.com/problems/valid-palindrome/) | Easy | Two Pointers, String | [✅](python/problems/p0125_valid_palindrome.py) | [✅](rust/src/problems/p0125_valid_palindrome.rs) | Filter alnum + reverse compare, O(n) |
| 0344 | [Reverse String](https://leetcode.com/problems/reverse-string/) | Easy | Two Pointers, String | [✅](python/problems/p0344_reverse_string.py) | [✅](rust/src/problems/p0344_reverse_string.rs) | Two-pointer swap in-place, O(n) / O(1) |
| 0819 | [Most Common Word](https://leetcode.com/problems/most-common-word/) | Easy | Array, Hash Table, String, Counting | [✅](python/problems/p0819_most_common_word.py) | [✅](rust/src/problems/p0819_most_common_word.rs) | Split on non-letters + hash map count, O(n + m) |
| 0937 | [Reorder Data in Log Files](https://leetcode.com/problems/reorder-data-in-log-files/) | Medium | Array, String, Sorting | [✅](python/problems/p0937_reorder_data_in_log_files.py) | [✅](rust/src/problems/p0937_reorder_data_in_log_files.rs) | Partition + sort letter-logs by (content, id), O(n log n * m) |
