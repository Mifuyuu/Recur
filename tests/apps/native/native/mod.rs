use super::commands::*;

pub fn shape_echo(input: ShapeEchoInput, _job: &Job<ShapeEchoEvent>) -> Result<ShapeEchoOutput, Failure> {
    let mut t = input.tree;
    t.r#type.push('!');
    t.leaves.push(Leaf { text: t.ชื่อ.clone(), ok: true });
    Ok(ShapeEchoOutput { trees: vec![t; input.times as usize] })
}

pub fn events_count(n: EventsCountInput, job: &Job<EventsCountEvent>) -> Result<EventsCountOutput, Failure> {
    for i in 1..=n as usize {
        job.send(i as f64)?;
    }
    Ok(format!("sent {n}"))
}

/// Does not look whether it was cancelled.
pub fn deaf(input: DeafInput, _job: &Job<DeafEvent>) -> Result<DeafOutput, Failure> {
    std::thread::sleep(std::time::Duration::from_millis(input.ms as u64));
    Ok(input.ms)
}

pub fn boom(text: BoomInput, _job: &Job<BoomEvent>) -> Result<BoomOutput, Failure> {
    match text.as_str() {
        "panic" => panic!("on purpose"),
        _ => Err(Failure::new("no_luck", format!("ไม่สำเร็จ: {text}"))),
    }
}

pub fn nothing(_: NothingInput, _job: &Job<NothingEvent>) -> Result<NothingOutput, Failure> {
    Ok(())
}
