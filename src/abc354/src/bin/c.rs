#![allow(unused_imports, dead_code)]
use ac_library::{Monoid, Segtree};
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::convert::Infallible;
use std::marker::PhantomData;

// リポジトリのURL: https://github.com/shon0526/atcoder-environment
//
fn main() {
    input! {
        n: usize,
        mut ac: [(usize, usize);  n],
    }
    let mut set = BTreeSet::new();
    let mut c = ac
        .iter()
        .enumerate()
        .map(|(i, (_, c))| (c, i))
        .collect_vec();

    let a = ac.iter().copied().map(|(a, _)| a).collect_vec();

    c.sort_unstable();

    //    println!("{:?}", ac);

    let mut v = 0;

    for (_, i) in c {
        if a[i] > v {
            v = a[i];
            set.insert(i + 1);
        }
    }

    println!("{}", set.len());
    println!("{}", set.iter().join(" "))
}
