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
        a: [i64; n],
    }
    let a = a
        .iter()
        .map(|x| if *x > 0 { *x - 1 } else { *x })
        .collect_vec();
    let mut next = vec![n + 1; n];
    let mut head = n;

    for i in 0..n {
        if a[i] >= 0 {
            next[a[i] as usize] = i;
        } else {
            head = i;
        }
    }
    let mut res = Vec::new();
    res.push(head);
    while res.len() < n {
        if let Some(idx) = res.last() {
            res.push(next[*idx]);
        }
    }

    println!("{}", res.iter().map(|x| x + 1).join(" "));
}
