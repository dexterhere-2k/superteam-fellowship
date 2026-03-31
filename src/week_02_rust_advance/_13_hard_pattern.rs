use crate::week_02_rust_advance::_08_associated_types;

fn parse_command(input: &str) -> String {
    let tokens: Vec<&str> = input.split_whitespace().collect();
    // Match on tokens.as_slice()
    match tokens.as_slice() {
        ["quit"] => format!("Goodbye"),
        ["echo", r @ ..] => format!("{}", r.join(" ")),
        ["add", a, b] => format!("{}", a.parse::<i32>().unwrap() + b.parse::<i32>().unwrap()),
        ["repeat", n, r @ ..] => {
            let msg = r.join(" ");
            std::iter::repeat(msg)
                .take(n.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
                .join(" ")
        }
        _ => format!("Unknown"),
    }
}
pub fn test_parse_command() {
    assert_eq!(parse_command("quit"), "Goodbye");
    assert_eq!(parse_command("echo hello"), "hello");
    assert_eq!(parse_command("add 2 3"), "5");
    assert_eq!(parse_command("repeat 3 hello"), "hello hello hello");
    assert_eq!(parse_command("unknown"), "Unknown");
}
