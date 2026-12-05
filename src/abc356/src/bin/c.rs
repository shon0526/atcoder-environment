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
        m: usize,
        k :usize,
    }

    let mut test = Vec::new();

    for _ in 0..m {
        input! {
            c: usize,
            a: [Usize1; c],
            r: char,
        }

        test.push((c, a, r))
    }

    let mut ans = 0;
    for bit in 0..(1 << n) {
        let mut cor = vec![false; n];
        let mut is_ok = true;
        for i in 0..n {
            if bit & (1 << i) != 0 {
                cor[i] = true;
            }
        }

        for (c, a, r) in &test {
            let mut cnt = 0;
            for j in 0..*c {
                if cor[a[j]] {
                    cnt += 1;
                }
            }
            if cnt >= k && *r == 'x' || cnt < k && *r == 'o' {
                is_ok = false;
            }
        }
        if is_ok {
            ans += 1;
        }
    }
    println!("{}", ans);
}
