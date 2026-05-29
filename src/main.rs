use std::env;
use shortest_color::shorten_css_color;
fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    if !a.is_empty() {for b in &a {println!("{}", shorten_css_color(b))}return;}
}
