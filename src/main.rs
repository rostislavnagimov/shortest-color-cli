use shortest_color::shorten_css_color;
use std::env;
use std::io::{self, BufRead};
fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    if !a.is_empty() {
        for b in &a {
            println!("{}", shorten_css_color(b))
        }
        return;
    }
    let stdin = io::stdin();
    let mut any = false;
    for line in stdin.lock().lines() {
        let line = line.unwrap_or_default();
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            println!("{}", shorten_css_color(trimmed));
            any = true;
        }
    }
    if !any {
        eprintln!("Usage: shortest-color-cli <color> [color2] ...");
        eprintln!("Example: echo \"#ffffff\" | shortest-color-cli");
        std::process::exit(1);
    }
}
