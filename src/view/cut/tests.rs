use super::*;

#[test]
fn a_cut_counts_the_columns_of_wide_characters() {
    assert_eq!(cut("漢漢漢", 6), "漢漢漢");
    assert_eq!(cut("漢漢漢", 5), "漢漢…");
}

#[test]
fn a_cut_counts_each_lam_alef_pair_as_the_two_columns_drawn() {
    assert_eq!(cut("لالالا", 6), "لالالا");
    assert_eq!(cut("لالالا", 5), "لالا…");
}

#[test]
fn a_cut_falls_between_graphemes() {
    assert_eq!(cut("a❤️bc", 3), "a…");
}
