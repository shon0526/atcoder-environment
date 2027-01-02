#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

macro_rules! chmin {
    ($ var : expr , $ val : expr ) => {
        if $var > $val {
            $var = $val
        }
    };
}

const INF: usize = 1_000_000_000_000;

fn main() {
    input! {
        n: usize,
        sum_w: usize,
        wv: [(usize, usize); n],
    }

    let tol = wv.iter().map(|(_, v)| *v).sum::<usize>();
    let mut dp = vec![vec![INF; tol + 1]; n + 1];
    dp[0][0] = 0;
    for i in 0..n {
        let (w, v) = wv[i];
        for j in 0..tol {
            chmin!(dp[i + 1][j], dp[i][j]);
            if j + v <= tol {
                chmin!(dp[i + 1][j + v], dp[i][j] + w);
            }
        }
    }

    let ans = (0..=tol).filter(|j| dp[n][*j] <= sum_w).max().unwrap();
}
