use cargo_snippet::snippet;

#[snippet(name = "chmin")]
macro_rules! chmin {
    ($var: expr, $val: expr) => {
        if $var > $val {
            $var = $val
        }
    };
}

#[snippet(name = "chmax")]
macro_rules! chmax {
    ($var: expr, $val: expr) => {
        if $var < $val {
            $var = $val
        }
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_chmin_right_smaller() {
        let mut x = 4;
        chmin!(x, 3);
        assert_eq!(x, 3);
    }

    #[test]
    fn test_chmin_left_smaller() {
        let mut x = 4;
        chmin!(x, 5);
        assert_eq!(x, 4);
    }

    #[test]
    fn test_chmin_equotion() {
        let mut x = 4;
        chmin!(x, 1 + 2);
        assert_eq!(x, 3);
    }

    #[test]
    fn test_chmax_right_bigger() {
        let mut x = 4;
        chmax!(x, 5);
        assert_eq!(x, 5);
    }

    #[test]
    fn test_chmax_left_bigger() {
        let mut x = 4;
        chmax!(x, 3);
        assert_eq!(x, 4);
    }

    #[test]
    fn test_chmax_equotion() {
        let mut x = 4;
        chmax!(x, 1 + 4);
        assert_eq!(x, 5);
    }
}
