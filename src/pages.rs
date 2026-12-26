/// To add a page: create a .txt file in /pages and add one line here.
/// The menu number is its position in this list.
pub const PAGES: &[(&str, &str)] = &[
    ("TEST PAGE", include_str!("../pages/test.txt")),
];
