#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        s: [Chars; 5]
    }

    let n = 5;
    let cand1 = (0..n)
        .map(|i| (0..n).filter(|&j| s[i][j] == '.').count())
        .min()
        .unwrap();
    let cand2 = (0..n)
        .map(|j| (0..n).filter(|&i| s[i][j] == '.').count())
        .min()
        .unwrap();

    let cand3 = (0..n).filter(|&i| s[i][i] == '.').count();
    let cand4 = (0..n).filter(|&i| s[i][4 - i] == '.').count();

    println!("{}", [cand1, cand2, cand3, cand4].iter().min().unwrap());
}
