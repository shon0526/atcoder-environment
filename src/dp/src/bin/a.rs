#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

const INF: i64 = 1_000_000_001;

fn main() {
    input! {
        n: usize,
        h: [i64;n],
    }

    let mut dp = vec![INF; n];
    dp[0] = 0;
    for i in 0..n - 1 {
        if i + 1 < n {
            dp[i + 1] = dp[i + 1].min(dp[i] + (h[i + 1] - h[i]).abs());
        }

        if i + 2 < n {
            dp[i + 2] = dp[i + 2].min(dp[i] + (h[i + 2] - h[i]).abs());
        }
    }

    println!("{}", dp[n - 1]);
}
