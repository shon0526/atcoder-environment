#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment
//
macro_rules! chmin {
    ($ var : expr , $ val : expr ) => {
        if $var > $val {
            $var = $val
        }
    };
}
const INF: i64 = 1_000_000_001;
fn main() {
    input! {
        n: usize,
        k: usize,
        h: [i64; n],
    }

    let mut dp = vec![INF; n];
    dp[0] = 0;

    for i in 0..n - 1 {
        for j in 1..=k {
            if i + j < n {
                chmin!(dp[i + j], dp[i + j].min(dp[i] + (h[i + j] - h[i]).abs()));
            }
        }
    }

    println!("{}", dp[n - 1]);
}
