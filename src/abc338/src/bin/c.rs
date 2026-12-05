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
        q: [i64; n],
        a: [i64; n],
        b: [i64; n],
    }

    let mut ans = 0;

    for ac in 0..=1_000_000 {
        let mut tq = q.iter().copied().collect_vec();
        let mut is_ok = true;
        for i in 0..n {
            tq[i] -= ac * a[i];
            if tq[i] < 0 {
                is_ok = false;
            }
        }
        if !is_ok {
            break;
        }
        let mut bc = 1_000_000;

        for i in 0..n {
            if b[i] == 0 {
                continue;
            }
            bc = bc.min(tq[i] / b[i]);
        }

        ans = ans.max(ac + bc);
        //        println!("ac: {}, bc: {}", ac, bc);
    }
    println!("{}", ans);
}
