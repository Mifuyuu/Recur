use super::commands::*;

fn all(lines: &[Line]) -> String {
    lines.iter().map(|l| l.text.as_str()).collect()
}

pub fn app_older(input: AppOlderInput, _job: &Job<AppOlderEvent>) -> Result<AppOlderOutput, Failure> {
    let who = Person { age: input.who.age + 1.0 };
    Ok(AppOlderOutput { reply: format!("{} {}", all(&input.lines), who.age) })
}
