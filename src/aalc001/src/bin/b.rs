#![allow(unused_imports, dead_code)]
use ac_library::{LazySegtree, MapMonoid, Min, Monoid};
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

struct MinMap;
impl MapMonoid for MinMap {
    type M = Min<usize>;
    type F = usize;

    fn identity_map() -> Self::F {
        0
    }

    fn mapping(f: &Self::F, x: &<Self::M as Monoid>::S) -> <Self::M as Monoid>::S {
        *f + x
    }

    fn composition(f: &Self::F, g: &Self::F) -> Self::F {
        *f + g
    }
}

fn main() {
    input! {
        n: usize,
        q: usize,
        a: [usize; n],
    }

    let mut lazy: LazySegtree<MinMap> = LazySegtree::from(a);

    for _ in 0..q {
        input! {
            num: usize,
        }

        if num == 1 {
            input! {
                l: Usize1,
                r: usize,
                x: usize,
            }

            lazy.apply_range(l..r, x);
        } else {
            input! {
                l: Usize1,
                r: usize,
            }
            println!("{}", lazy.prod(l..r));
        }
    }
}
