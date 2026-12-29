#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

const MI_INF: i64 = -1_000_000_000;

fn main() {
    input! {
        w: usize,
        mut s: [Chars; 2],
    }

    let mut dp = vec![vec![MI_INF; 3]; w + 1];

    dp[0][0] = 0;
    for x in 0..w {
        dp[x + 1][0] = dp[x][0].max(dp[x][1]).max(dp[x][2]);
        if s[0][x] == '.' {
            dp[x + 1][1] = dp[x][0].max(dp[x][2]) + 1;
        }
        if s[1][x] == '.' {
            dp[x + 1][2] = dp[x][0].max(dp[x][1]) + 1;
        }
    }

    println!("{}", dp[w][0].max(dp[w][1]).max(dp[w][2]));
}
