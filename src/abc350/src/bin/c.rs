#![allow(unused_imports, dead_code)]
use bitvec::ptr::swap;
use itertools::Itertools;
use ndarray::NewAxis;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        n: usize,
        mut a: [Usize1; n],
    }

    let mut pos = vec![0; n];

    for i in 0..n {
        pos[a[i]] = i;
    }

    let mut ans = Vec::new();
    let mut k = 0;

    for i in 0..n - 1 {
        if i != a[i] {
            k += 1;
            let j = pos[i];
            pos.swap(i, a[i]);
            a.swap(i, j);
            ans.push((i + 1, j + 1));
        }
    }
    println!("{}", k);
    if k > 0 {
        for (i, j) in ans {
            println!("{} {}", i, j);
        }
    }
}
