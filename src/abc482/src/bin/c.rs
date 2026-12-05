#![allow(unused_imports, dead_code)]
use indexing::algorithms::lower_bound;
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use superslice::Ext;

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        h: usize,
        w: usize,
        n: usize,
        q: usize,
        rc: [(usize, usize); n],
    }

    let mut v_vec = Vec::new();
    let mut h_vec = Vec::new();

    for (r, c) in rc {
        v_vec.push(r);
        h_vec.push(c);
    }
    v_vec.sort();
    h_vec.sort();
    // println!("{:?}", v_vec);
    // println!("{:?}", v_vec);
    //
    for i in 0..q {
        input! {
            num: usize,
        }

        if num == 1 {
            input! {
                u: usize,
                d: usize,
            }
            if u > v_vec[n - 1] || d < v_vec[0] {
                println!("0");
                continue;
            }
            let no = v_vec.lower_bound(&u) as i64 - 1;
            let max_right = v_vec.upper_bound(&d) as i64 - 1;
            println!(
                "{}",
                // "num: {} no: {} max_right = {} --> {}",
                // num,
                // no,
                // max_right,
                max_right - no
            );
        } else {
            input! {
                l: usize,
                r: usize,
            }
            if l > h_vec[n - 1] || r < h_vec[0] {
                println!("0");
                continue;
            }
            let mut no = h_vec.upper_bound(&(l - 1)) as i64 - 1;

            let mut max_right = h_vec.upper_bound(&r) as i64 - 1;

            println!(
                "{}",
                // "num: {} no: {} max_right = {} --> {}",
                // num,
                // no,
                // max_right,
                max_right - no
            );
        }
    }
}
