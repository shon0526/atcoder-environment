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
        ab: [(usize, usize); n],
    }

    let m = ab.iter().map(|(a, b)| *b - *a).max().unwrap();
    let mut ans = m + ab.iter().map(|(a, _)| a).sum::<usize>();

    println!("{}", ans);
}
