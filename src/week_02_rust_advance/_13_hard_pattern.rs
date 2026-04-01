fn parse_command(input: &str) -> String {
    let words: Vec<&str> = input.split_whitespace().collect();

    match words.as_slice() {
        ["quit"] => "Goodbye".to_string(),

        ["echo", rest @ ..] => rest.join(" "),

        ["add", x, y] => {
            let sum: i32 = x.parse::<i32>().unwrap() + y.parse::<i32>().unwrap();
            sum.to_string()
        }

        ["repeat", n, msg] => {
            let count: usize = n.parse().unwrap();
            vec![*msg; count].join(" ")
        }

        _ => "Unknown".to_string(),
    }
}
pub fn test_parse_command() {
    assert_eq!(parse_command("quit"), "Goodbye");
    assert_eq!(parse_command("echo hello"), "hello");
    assert_eq!(parse_command("add 2 3"), "5");
    assert_eq!(parse_command("repeat 3 hello"), "hello hello hello");
    assert_eq!(parse_command("unknown"), "Unknown");
}
