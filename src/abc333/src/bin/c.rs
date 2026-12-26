#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use num_integer::Roots;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        n: usize,
    }

    let mut repyunit = Vec::new();

    let mut rep = "".to_string();
    for _ in 0..12 {
        rep.push('1');
        repyunit.push(rep.clone().parse::<usize>().unwrap());
    }

    let mut cad_ans = Vec::new();
    for i in 0..12 {
        for j in 0..12 {
            for k in 0..12 {
                cad_ans.push(repyunit[i] + repyunit[j] + repyunit[k]);
            }
        }
    }
    let mut set = BTreeSet::new();

    for cad in cad_ans {
        set.insert(cad);
    }
    let ans = set.iter().collect_vec();
    println!("{}", ans[n - 1]);
}
