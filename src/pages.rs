/// To add a page: create a .txt file in /pages and add one line here.
/// The menu number is its position in this list.
pub const PAGES: &[(&str, &str)] = &[
    ("TESTING", include_str!("../pages/test.txt")),
    ("ACT 1", include_str!("../pages/jjbaoh-plot-act-1.txt")),
    ("CHECK AT YOUR OWN RISK", include_str!("../pages/akira-death.txt")),
];
