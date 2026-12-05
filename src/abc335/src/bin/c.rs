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
        q: usize,
    }

    let mut trace = Vec::new();

    for i in (1..=n).rev() {
        trace.push((i as i64, 0_i64));
    }

    for _ in 0..q {
        input! {
            num: usize,
        }

        match num {
            1 => {
                input! {
                    c: char,
                }
                let mut head = trace[trace.len() - 1];
                if c == 'R' {
                    head.0 += 1;
                } else if c == 'L' {
                    head.0 -= 1;
                } else if c == 'U' {
                    head.1 += 1;
                } else {
                    head.1 -= 1;
                }
                trace.push(head);
            }
            2 => {
                input! {
                    p: usize,
                }
                let len = trace.len();
                let x = trace[len - p].0;
                let y = trace[len - p].1;
                println!("{} {}", x, y);
            }
            _ => (),
        }
    }
}
