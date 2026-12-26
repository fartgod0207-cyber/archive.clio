/// To add a page: create a .txt file in /pages and add one line here.
/// The menu number is its position in this list.
pub const PAGES: &[(&str, &str)] = &[
    ("CHECK THIS PAGE", include_str!("../pages/test.txt")),
    ("CHECK THIS PAGE INCASE IF THE FIRST ONE TOLD YOU", include_str!("../pages/1-redirect.txt")),
    ("CHECK THIS PAGE FOR RESULTS OF THE CANCELLATION INCASE IF YOU ARE GOING TO DIE", include_str!("../pages/missile-cancellation.txt")),
];
