use super::commands::*;

fn all(words: &[Word]) -> String {
    words.iter().map(|w| w.text.as_str()).collect()
}

pub fn greeter_hello(input: GreeterHelloInput, _job: &Job<GreeterHelloEvent>) -> Result<GreeterHelloOutput, Failure> {
    let who: Person = input.who;
    Ok(GreeterHelloOutput {
        reply: format!("{}, {}!", all(&input.words), who.name),
    })
}
