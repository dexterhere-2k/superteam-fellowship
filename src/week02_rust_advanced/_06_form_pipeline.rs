trait Formatter {
    fn format(&self, input: &str) -> String;
}

struct Upper;
struct Snake;
struct Trim;

// Implement Formatter for Upper, Snake, Trim
impl Formatter for Upper {
    fn format(&self, input: &str) -> String {
        input.to_uppercase()
    }
}
impl Formatter for Trim {
    fn format(&self, input: &str) -> String {
        input.trim().to_owned()
    }
}
impl Formatter for Snake {
    fn format(&self, input: &str) -> String {
        input.replace(" ", "_")
    }
}
fn apply_all(input: &str, fmts: &[Box<dyn Formatter>]) -> String {
    fmts.iter()
        .fold(input.to_owned(), |d, step| step.format(&d))
}

pub fn finished() {
    let raw_text = "   hello rust developers world   ";

    let pipeline: Vec<Box<dyn Formatter>> = vec![Box::new(Trim), Box::new(Upper), Box::new(Snake)];
    println!("{}", apply_all(raw_text, &pipeline));
}
