#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        n: usize,
        a: usize,
        b: usize,
        ds: [usize; n],
    }

    let d_rem = ds.iter().map(|d| *d % (a + b)).collect_vec();
    let mut set: BTreeSet<usize> = d_rem.into_iter().collect();

    let rem_v = set.into_iter().collect_vec();

    let mut interval = 0;

    for i in 0..rem_v.len() {
        if i == rem_v.len() - 1 {
            interval = interval.max(rem_v[0] + (a + b) - rem_v[i]);
        } else {
            interval = interval.max(rem_v[i + 1] - rem_v[i]);
        }
    }

    println!("{}", if interval > b { "Yes" } else { "No" });
}
