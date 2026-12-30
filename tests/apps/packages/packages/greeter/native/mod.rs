use super::commands::*;

pub fn greeter_hello(input: GreeterHelloInput, _job: &Job<GreeterHelloEvent>) -> Result<GreeterHelloOutput, Failure> {
    Ok(GreeterHelloOutput {
        reply: format!("Hi, {}!", input.name),
    })
}
